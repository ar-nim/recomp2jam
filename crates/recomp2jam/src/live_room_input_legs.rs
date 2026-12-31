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
    use o2jam_shell::screens::game::RoomChatTab;
    use o2jam_shell::screens::game::{LobbyChat, ScreenGame};
    use o2jam_shell::screens::lobby_controls::ROOM_CHAT_TRACK_CODE;
    use o2jam_shell::screens::paint::dialog_origin;
    use o2jam_shell::screens::sheet_controls::conference::{
        CLOSE_CODE as CONFERENCE_CLOSE_CODE, CLOSE_RECT_X_SHIFT as CONFERENCE_CLOSE_X_SHIFT,
    };

    /// `IDC_BACK_CONFERENCE`, the sheet's frame plate (writer `FUN_0045f5d0`,
    /// file `0x5f5d0`): paint only, no arm, so it lives here as the rect the
    /// mount-inks assertion samples.
    const CONFERENCE_FRAME_CODE: u32 = 0x8510_0001;
    use o2jam_shell::screens::side::{
        MyRoomNotice, RoomDialog, CREATE_ROOM_3KEY_MODE_CODE, CREATE_ROOM_CANCEL_CODE,
        CREATE_ROOM_CREATE_CODE, CREATE_ROOM_LIVE_MODE_CODE, CREATE_ROOM_NORMAL_MODE_CODE,
    };
    use o2jam_shell::staging::{
        read_install_archives, stage_conference_sheet, stage_whisper_sheet, Dialog, StageContext,
    };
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

    fn serve_room_boot(stream: &mut TcpStream, rooms: Vec<RoomListEntry>) {
        expect_boot_frame(stream, Request::Authorize.id());
        respond(
            stream,
            &AuthResponse {
                result_code: 0,
                tail: Vec::new(),
            },
        );
        expect_boot_frame(stream, Request::GetChannelList.id());
        respond(
            stream,
            &ChannelList {
                channels: vec![channel_row()],
            },
        );
        expect_boot_frame(stream, Request::ChannelLogin.id());
        respond(
            stream,
            &ChannelLoginResponse {
                result_code: 0,
                restricted: Some(false),
            },
        );
        expect_boot_frame(stream, Request::GetChannelInfo.id());
        respond(stream, &RoomList { rooms });
    }

    fn spawn_room_input_gateway(
        rooms: Vec<RoomListEntry>,
        chat_lines: Vec<MainRoomUserMessage>,
    ) -> RoomInputGateway {
        let (reported, reports) = mpsc::channel();
        let (port, server) = fake_gateway(move |mut stream| {
            serve_room_boot(&mut stream, rooms);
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

    /// Room board gateway that answers every 2012 chat send with one 2013
    /// broadcast, so a leg can make a line arrive at a moment it chose
    /// (after it scrolled) instead of during boot.
    fn spawn_room_chat_echo_gateway(
        rooms: Vec<RoomListEntry>,
        first_lines: Vec<MainRoomUserMessage>,
    ) -> RoomInputGateway {
        let (reported, reports) = mpsc::channel();
        let (port, server) = fake_gateway(move |mut stream| {
            serve_room_boot(&mut stream, rooms);
            for line in first_lines {
                respond(&mut stream, &line);
            }
            let mut echoed = 0u32;
            while let Some(frame) = read_frame_until_eof(&mut stream) {
                if frame.id == Request::SendMainRoomMessage.id() {
                    respond(
                        &mut stream,
                        &MainRoomUserMessage {
                            sender: "peer".to_owned(),
                            content: format!("late {echoed}").into_bytes(),
                        },
                    );
                    echoed += 1;
                }
                reported.send(frame).unwrap();
            }
        });
        RoomInputGateway {
            port,
            reports,
            server,
        }
    }

    /// Send one live Room chat line: key edges into the draft, then Enter.
    /// The gateway's echo is what appends the row, so the leg never stages
    /// the row itself.
    fn send_room_chat_line(session: &mut OnlineSession, keymap: &mut Keymap, text: &str) {
        for typed in text.chars() {
            let code = match typed {
                'a' => KeyCode::KeyA,
                'e' => KeyCode::KeyE,
                'l' => KeyCode::KeyL,
                't' => KeyCode::KeyT,
                other => panic!("unmapped test key {other}"),
            };
            let mut buffer = [0u8; 4];
            let _ = route_raw_key(session, keymap, code, Some(typed.encode_utf8(&mut buffer)));
        }
        let _ = route_raw_key(session, keymap, KeyCode::Enter, None);
        assert_eq!(
            session.game_mut().lobby_chat(LobbyChat::Room).draft(),
            "",
            "one Enter sends the staged Room draft"
        );
    }

    /// Paint until the Room panel holds `want` rows (the gateway writes one
    /// 2013 per send, and the poll that drains it runs inside a paint).
    fn paint_until_room_chat_rows(session: &mut OnlineSession, want: usize) {
        for _ in 0..MAX_SCREEN_PAINTS {
            if session
                .game_mut()
                .lobby_chat(LobbyChat::Room)
                .history()
                .len()
                == want
            {
                return;
            }
            paint(session);
        }
        assert_eq!(
            session
                .game_mut()
                .lobby_chat(LobbyChat::Room)
                .history()
                .len(),
            want,
            "the gateway's chat rows never reached the Room panel"
        );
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

    /// A native point on the Room board that no staged control covers:
    /// both frames of a before/after comparison park the pointer here so
    /// the diff can only come from the dialog, never from hover ink.
    const BARE_BOARD_POINT: (i32, i32) = (3, 596);

    /// Boot through the live gateway, splash, and the emblem/row click
    /// path, then press the staged CREATE chrome button so the
    /// create-room sheet is mounted with its parsed `Dialog_CreateRoom`
    /// rects. Shared by the three create-sheet legs below.
    fn boot_room_with_create_sheet_open(gateway_port: u16) -> OnlineSession {
        let mut session = boot_live_leg_with_art(gateway_port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let (x, y) = staged_code_centre(&mut session, Screen::Room, 0x1320_0007);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().room_dialog(),
            Some(RoomDialog::CreateRoom),
            "the staged CREATE rect mounts the create-room sheet"
        );
        session
    }

    /// Absolute native rect of one parked `Dialog_Whisper.bnd` control.
    /// The whisper sheet has no `staging::Dialog` row (no tab sheet hosts
    /// it), so the leg stages the same block with the same origin the
    /// live boot parks and the dialog click path hit-tests.
    fn staged_whisper_rect(code: u32) -> Rect {
        let archive = read_install_archives(&crate::install_root())
            .interface
            .expect("interface archive present behind the guard");
        let art = stage_whisper_sheet(&archive, StageContext::default())
            .art
            .expect("whisper sheet stages with installed bytes");
        let (origin_x, origin_y) = dialog_origin(&art.placements);
        let placed = art
            .placements
            .iter()
            .find(|placed| placed.code == code)
            .unwrap_or_else(|| panic!("no staged whisper rect for {code:#x}"));
        Rect {
            x: origin_x + placed.rect.x,
            y: origin_y + placed.rect.y,
            w: placed.rect.w,
            h: placed.rect.h,
        }
    }

    /// Absolute native rect of one parked `Dialog_Conference.bnd`
    /// control. The conference block has no `staging::Dialog` row (no
    /// tab sheet hosts it), so the leg stages the same block with the
    /// same origin the live boot parks and the dialog click path
    /// hit-tests. The mounted sheet moves the CLOSE control `+0x32` in
    /// x at show time (`FUN_0045f5d0`, file `0x5f5d0`); `mounted` asks
    /// for that written rect instead of the bind one.
    fn staged_conference_rect(code: u32, mounted: bool) -> Rect {
        let archive = read_install_archives(&crate::install_root())
            .interface
            .expect("interface archive present behind the guard");
        let art = stage_conference_sheet(&archive, StageContext::default())
            .art
            .expect("conference sheet stages with installed bytes");
        let (origin_x, origin_y) = dialog_origin(&art.placements);
        let placed = art
            .placements
            .iter()
            .find(|placed| placed.code == code)
            .unwrap_or_else(|| panic!("no staged conference rect for {code:#x}"));
        let shift = if mounted && code == CONFERENCE_CLOSE_CODE {
            CONFERENCE_CLOSE_X_SHIFT
        } else {
            0
        };
        Rect {
            x: origin_x + placed.rect.x + shift,
            y: origin_y + placed.rect.y,
            w: placed.rect.w,
            h: placed.rect.h,
        }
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
    /// -> `ScreenGame::press_room_create` ->
    /// `catalog_opens_create_room` (the boot staged catalog passes the
    /// song scan) -> `ScreenGame::open_create_room_dialog` -> `paint_room`.
    /// The exe arm is VA `0x48fdd7`, file `0x8fdd7`
    /// (`ev_82127e1c6a3204659978bcd65db3abcb240dc96c24b108282b7bbb7203b8965a`).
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
        assert_eq!(
            session.game_mut().myroom_notice(),
            None,
            "the boot staged a song record, so the scan refuses nothing"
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
        assert_eq!(
            session.game_mut().myroom_notice(),
            None,
            "the accepted scan posts no refusal notice"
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

    /// #916 Room ord `0x13200007`, the scan's refusing arm. Live caller
    /// chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_art` -> `OnlineSession::set_song_catalog`
    /// (empty staged song list) -> `enter_room_by_clicks` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_room_control`
    /// -> `ScreenGame::press_room_create` -> `catalog_opens_create_room`
    /// (no record) -> `ScreenGame::post_myroom_notice` -> `paint_room` ->
    /// `paint_information_message`. The exe posts the one-OK sheet with
    /// the literal at file `0x247e58` and mounts no create sheet
    /// (arm VA `0x48fdd7`, file `0x8fdd7`; notice call VA `0x48ff31`,
    /// file `0x8ff31`). Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_room_create_click_without_a_song_posts_the_exe_notice_from_boot() {
        if !archives_present() {
            println!(
                "SKIP tier3_live_room_create_click_without_a_song_posts_the_exe_notice_from_boot: missing install-root interface archive"
            );
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        // A client whose song index carries no record at all: the same
        // empty container an install without `OJNList.dat` boots.
        session.set_song_catalog(&[]);
        enter_room_by_clicks(&mut session);
        assert!(
            session.game_mut().create_room_art_staged(),
            "the sheet art is staged, so only the song scan can refuse"
        );
        let create_rect = staged_room_code_rect(&mut session, 0x1320_0007);
        let before = paint_frame(&mut session);
        let (x, y) = rect_centre(create_rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().myroom_notice(),
            Some(&MyRoomNotice::CreateRoomWithoutSong),
            "the empty song list posts the exe's no-song notice"
        );
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "the refusal mounts no create sheet"
        );
        let after = paint_frame(&mut session);
        let (ok_x, ok_y) = information_ok_centre();
        assert!(
            before.iter().zip(&after).filter(|(a, b)| a != b).count() > 0,
            "the one-OK sheet inks over the Room board"
        );
        assert!(
            session
                .game_mut()
                .myroom_notice()
                .is_some_and(|notice| notice.message().len() == 34),
            "the sheet carries the exe's 34-byte caption"
        );
        session.ingest_snapshot(&InputSnapshot::click_at(ok_x, ok_y));
        let dismissed = paint_frame(&mut session);
        assert_eq!(
            session.game_mut().myroom_notice(),
            None,
            "OK dismisses the refusal sheet"
        );
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "dismissing the refusal still mounts no sheet"
        );
        assert!(dismissed != after, "the dismissal repaints the board");
        assert!(
            observed(&gateway.reports).is_empty(),
            "the refused press queues no opcode"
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
        // Room entry posted the four hint lines first (`FUN_0048e990`,
        // REA `ev_1f0f19b79c0efb1fd51ce28601f5d4b8bb980ef02732b8b7ba175ed33b83b704`);
        // sixteen rows are stored in all, the twelve wire lines below
        // the hints.
        let wire_rows = |session: &mut OnlineSession| {
            session
                .game_mut()
                .lobby_chat(LobbyChat::Room)
                .history()
                .iter()
                .filter(|row| !row.system_line)
                .count()
        };
        for _ in 0..MAX_SCREEN_PAINTS {
            if wire_rows(&mut session) == 12 {
                break;
            }
            paint(&mut session);
        }
        assert_eq!(
            wire_rows(&mut session),
            12,
            "all twelve wire chat lines reach the Room panel"
        );
        assert_eq!(
            session
                .game_mut()
                .lobby_chat(LobbyChat::Room)
                .history()
                .len(),
            16,
            "four entry hints plus twelve wire lines are stored"
        );
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Room),
            0,
            "list starts at row zero"
        );
        let list_rect = staged_room_id_rect(&mut session, "IDC_LIST_SROOM_CHAT");
        let before = paint_frame(&mut session);
        // The Room page is `7` (`"O2_SBS_VERT 7 100"`), the track 89 px and
        // the thumb 18 px, so sixteen stored rows scale to
        // `trunc(71 / (16 - 7)) = 7` rows per press. The store's offset
        // names the first visible row and clamps to
        // `[rows - 0x66, rows - visible]`, so the list opens on the last
        // page: DOWN holds, UP steps back seven rows.
        let (down_x, down_y) = staged_code_centre(&mut session, Screen::Room, 0x1320_0018);
        session.ingest_snapshot(&InputSnapshot::click_at(down_x, down_y));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Room),
            0,
            "DOWN cannot pass the newest row"
        );
        let after_held = paint_frame(&mut session);
        assert_eq!(
            changed_pixels(&before, &after_held, list_rect),
            0,
            "a held DOWN arrow repaints nothing"
        );
        // The other half of the pair: the staged UP arrow (`0x13200017`)
        // is the same scrollbar control rect, and its parent notify arm
        // steps the cursor back. Neither arrow code appears in the exe's
        // `.text`, so the control object owns both clicks (vtable at VA
        // `0x647c00`,
        // ev `ev_d1192d96069843f655effa2f3fd344611e0206ff5d7c8ad5b953427a36df5ea2`;
        // notify arms VA `0x490690`/`0x4906f0`, file `0x90690`/`0x906f0`,
        // ev `ev_32be928180795cee81f96581631bdcc701ea38c1d12aa8c9375b9f91dea133ea`).
        let (up_x, up_y) = staged_code_centre(&mut session, Screen::Room, 0x1320_0017);
        session.ingest_snapshot(&InputSnapshot::click_at(up_x, up_y));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Room),
            7,
            "UP steps seven rows back from the newest window"
        );
        let stepped_back = paint_frame(&mut session);
        assert!(
            changed_pixels(&before, &stepped_back, list_rect) > 0,
            "the UP press must re-ink the staged chat list"
        );
        session.ingest_snapshot(&InputSnapshot::click_at(down_x, down_y));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Room),
            0,
            "DOWN returns to the newest rows"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the chat scroll sends no opcode"
        );
        finish(session, gateway.server);
    }

    /// #916 Room ord `0x13200019`/`0x1320001A`
    /// (`IDC_BUTTON_SROOM_SCROLLBAR`, the 18x18 thumb face, and
    /// `IDC_BUTTON_SROOM_SCROLLRANGE`, the 18x89 track face). Neither code
    /// appears in the exe `.text`; the chat scrollbar control owns both
    /// rects and its own press pump turns the click into a parent delta.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_room_input_session` -> `enter_room_by_clicks` -> scripted 2013
    /// rows -> `OnlineSession::poll_lobby_chat` ->
    /// `ScreenGame::push_lobby_user_message` -> `OnlineSession::ingest_snapshot`
    /// -> `ScreenGame::click_room_control` -> `RoomControlAction::
    /// ChatScrollTrack` -> `ScreenGame::press_chat_track` ->
    /// `paint_room_chat_from_top_with_caret`.
    ///
    /// Sixteen stored rows (the four entry hints over twelve wire
    /// lines), page `7`, track `89` px, thumb `18` px: the list opens
    /// on the last page (store offset `9`, thumb on its limit `9`). The
    /// track top puts the thumb on zero and the list on the oldest row;
    /// two pixels further down are two rows; a pixel above the track
    /// bottom saturates the thumb and returns the newest window.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_room_chat_scroll_track_press_maps_pixels_to_rows_from_boot() {
        if !archives_present() {
            println!(
                "SKIP tier3_live_room_chat_scroll_track_press_maps_pixels_to_rows_from_boot: missing install-root interface archive"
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
        // Wait for the twelve wire lines below the four entry hints
        // (`FUN_0048e990`, REA
        // `ev_1f0f19b79c0efb1fd51ce28601f5d4b8bb980ef02732b8b7ba175ed33b83b704`).
        for _ in 0..MAX_SCREEN_PAINTS {
            let wire = session
                .game_mut()
                .lobby_chat(LobbyChat::Room)
                .history()
                .iter()
                .filter(|row| !row.system_line)
                .count();
            if wire == 12 {
                break;
            }
            paint(&mut session);
        }
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Room),
            0,
            "the Room chat list starts on the newest rows"
        );
        let list_rect = staged_room_id_rect(&mut session, "IDC_LIST_SROOM_CHAT");
        let track = staged_room_code_rect(&mut session, ROOM_CHAT_TRACK_CODE);
        assert_eq!(
            track.h, 89,
            "the staged track is the 89 px SCROLLRANGE face"
        );
        let before = paint_frame(&mut session);
        let x = track.x + i32::try_from(track.w).unwrap() / 2;
        let bottom = track.y + i32::try_from(track.h).unwrap() - 1;

        session.ingest_snapshot(&InputSnapshot::click_at(x, track.y));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Room),
            9,
            "the track top reaches the oldest row the store keeps"
        );
        let after_top = paint_frame(&mut session);
        assert!(
            changed_pixels(&before, &after_top, list_rect) > 0,
            "the jumped viewport must re-ink the staged chat list"
        );

        session.ingest_snapshot(&InputSnapshot::click_at(x, track.y + 2));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Room),
            7,
            "two pixels down the track are two rows from the oldest"
        );

        session.ingest_snapshot(&InputSnapshot::click_at(x, bottom));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Room),
            0,
            "the track bottom saturates the thumb and returns the newest rows"
        );
        let after_bottom = paint_frame(&mut session);
        assert_eq!(
            changed_pixels(&before, &after_bottom, list_rect),
            0,
            "the follow window repaints exactly as before"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the scrollbar is local: no opcode is queued"
        );
        finish(session, gateway.server);
    }

    /// #1226 Room `IDC_LIST_SROOM_CHAT` (`0x13800014`), the append's
    /// follow branch. Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_room_input_session` -> `enter_room_by_clicks` -> scripted 2013
    /// rows -> `OnlineSession::poll_lobby_chat` ->
    /// `ScreenGame::push_lobby_user_message` -> `ScreenGame::after_lobby_row`
    /// -> `ScreenGame::follow_chat_tail` -> `paint_room_chat_from_top_with_caret`.
    ///
    /// Exe `FUN_00510730` (VA `0x510730`, file `0x110730`, ev
    /// `ev_4242c52d6b9b1499fbb8056cb44b985134251f7f4bbdbc1c66050d6f4682a977`)
    /// counts the new row and then steps the first-visible-row store offset
    /// `+0x6a48` one row while `(rows - visible) - 2 < offset` (the
    /// `SUB ECX, 0x2` at VA `0x511719`, ev
    /// `ev_3b653e56d70b994a5eed699e8a6d8dc2e24562e9c75ac36fc481a9318442ec8f`);
    /// outside the band the offset holds, so the reader keeps their place.
    ///
    /// Twelve wire rows under the four entry hints (16 stored), page
    /// `7`: the list sits on the newest window. A line that arrives
    /// then keeps the tail in view (the window slides one row). One
    /// track pixel is one row, so a press at pixel `9` of the
    /// seventeen-row list (limit `range - page` = `10`) leaves exactly
    /// one row hidden below the window, the first position outside the
    /// band: the next line freezes that first visible row and the paint
    /// is unchanged.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_room_chat_append_follows_the_tail_only_inside_the_band_from_boot() {
        if !archives_present() {
            println!(
                "SKIP tier3_live_room_chat_append_follows_the_tail_only_inside_the_band_from_boot: missing install-root interface archive"
            );
            return;
        }
        let first_lines: Vec<MainRoomUserMessage> = (0..12)
            .map(|index| MainRoomUserMessage {
                sender: format!("peer{index}"),
                content: format!("line {index}").into_bytes(),
            })
            .collect();
        let gateway = spawn_room_chat_echo_gateway(vec![room_row()], first_lines);
        let mut session = boot_room_input_session(gateway.port);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        paint_until_room_chat_rows(&mut session, 16);
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Room),
            0,
            "the Room chat list opens on the newest rows"
        );
        let list_rect = staged_room_id_rect(&mut session, "IDC_LIST_SROOM_CHAT");
        let track = staged_room_code_rect(&mut session, ROOM_CHAT_TRACK_CODE);
        assert_eq!(
            track.h, 89,
            "the staged track is the 89 px SCROLLRANGE face"
        );
        let x = track.x + i32::try_from(track.w).unwrap() / 2;
        let mut keymap = Keymap::new();

        // Inside the band: the reader sits on the newest window, so the
        // arriving line keeps the tail in view and the window slides.
        let at_tail = paint_frame(&mut session);
        send_room_chat_line(&mut session, &mut keymap, "late");
        wait_for_opcode(&gateway.reports, 2012);
        paint_until_room_chat_rows(&mut session, 17);
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Room),
            0,
            "a line that arrives at the tail keeps the newest rows in view"
        );
        let followed = paint_frame(&mut session);
        assert!(
            changed_pixels(&at_tail, &followed, list_rect) > 0,
            "the following window slides down one row"
        );

        // Outside the band: one row back is the first position the append
        // leaves alone, so the next line grows the hidden count instead.
        session.ingest_snapshot(&InputSnapshot::click_at(x, track.y + 9));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Room),
            1,
            "nine track pixels leave one row hidden below the window"
        );
        let one_back = paint_frame(&mut session);
        send_room_chat_line(&mut session, &mut keymap, "late");
        wait_for_opcode(&gateway.reports, 2012);
        paint_until_room_chat_rows(&mut session, 18);
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Room),
            2,
            "the new row lands below the frozen window"
        );
        assert_eq!(
            changed_pixels(&one_back, &paint_frame(&mut session), list_rect),
            0,
            "the frozen window keeps its first visible row"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the follow branch is local: no opcode is queued"
        );
        finish(session, gateway.server);
    }

    /// #916 Room ord `0x13201011` (`IDC_BUTTON_SROOM_CHAT_WHISPER`).
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_art` -> `enter_room_by_clicks` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_room_control`
    /// -> `ScreenGame::room_control_at` -> `RoomControlAction::ChatTab` ->
    /// `ScreenGame::select_room_chat_tab` -> `ScreenGame::open_whisper_dialog`
    /// -> `ScreenGame::paint_room` (the dialog layer).
    ///
    /// The exe arm is `FUN_0048fb40` case `0x13201011` (VA `0x48fb40`,
    /// file `0x8fb40`, ev `ev_26e63ef7…`): it lights the WHISPER code
    /// through the four-wide helper `FUN_0048c810`, zeroes the 256-byte
    /// chat draft at `+0xc0`, and posts message type `9`. The pump's
    /// type-`9` case builds `CDWhisper` (ctor `FUN_004571b0`, file
    /// `0x571b0`; writer `FUN_004572c0`, file `0x572c0`, which focuses
    /// the recipient edit and caps it) and the dispatch `FUN_00457970`
    /// (file `0x57970`) closes the sheet from the CANCEL arm without a
    /// wire frame. Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_room_whisper_tab_mounts_the_parked_sheet_from_boot() {
        if !archives_present() {
            println!(
                "SKIP tier3_live_room_whisper_tab_mounts_the_parked_sheet_from_boot: missing install-root interface archive"
            );
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        assert_eq!(
            session.game_mut().room_chat_tab(),
            RoomChatTab::All,
            "room entry lights the ALL chat tab"
        );
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "no sheet before the WHISPER press"
        );
        // A typed draft the press must zero (the exe's `+0xc0` memset).
        let mut keymap = Keymap::new();
        for (code, text) in [
            (KeyCode::KeyA, "a"),
            (KeyCode::KeyB, "b"),
            (KeyCode::KeyC, "c"),
        ] {
            let _ = route_raw_key(&mut session, &mut keymap, code, Some(text));
        }
        assert_eq!(
            session.game_mut().lobby_chat(LobbyChat::Room).draft(),
            "abc",
            "three live key edges reach the Room chat draft"
        );
        let backdrop_rect = staged_whisper_rect(0x2910_0001);
        let before = paint_frame(&mut session);

        let (x, y) = staged_code_centre(&mut session, Screen::Room, 0x1320_1011);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));

        assert_eq!(
            session.game_mut().room_chat_tab(),
            RoomChatTab::Whisper,
            "the press lights the WHISPER tab"
        );
        assert_eq!(
            session.game_mut().room_dialog(),
            Some(RoomDialog::Whisper),
            "the staged WHISPER tab mounts the parked peer picker"
        );
        assert_eq!(
            session.game_mut().whisper_sheet_recipient(),
            "",
            "the mount starts with an empty recipient edit"
        );
        assert_eq!(
            session.game_mut().lobby_chat(LobbyChat::Room).draft(),
            "",
            "the arm zeroes the 256-byte chat draft before it posts"
        );
        let sheet_open = paint_frame(&mut session);
        assert!(
            changed_pixels(&before, &sheet_open, backdrop_rect) > 0,
            "the mounted sheet must ink its own staged backdrop rect"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the mount is local: the press posts no opcode"
        );

        // CANCEL closes the sheet and leaves the board: the exe's
        // `0x29200005` arm posts the close event `100` only.
        let (cancel_x, cancel_y) = rect_centre(staged_whisper_rect(0x2920_0005));
        session.ingest_snapshot(&InputSnapshot::click_at(cancel_x, cancel_y));
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "CANCEL closes the peer picker"
        );
        let closed = paint_frame(&mut session);
        assert!(
            changed_pixels(&sheet_open, &closed, backdrop_rect) > 0,
            "the closed sheet stops inking its backdrop rect"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "CANCEL posts no wire frame either"
        );
        finish(session, gateway.server);
    }

    /// #916 Room ord `0x13201011`, second half: the sheet's OK arm.
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_art` -> `enter_room_by_clicks` ->
    /// `OnlineSession::ingest_snapshot` (WHISPER tab) ->
    /// `OnlineSession::ingest_snapshot` (OK rect) ->
    /// `ScreenGame::click_room_dialog` -> `whisper::action_for`, and the
    /// typed nickname through `route_key_event` ->
    /// `ScreenGame::push_lobby_char` -> `ScreenGame::push_room_dialog_char`
    /// -> `WhisperRecipient::push_char`.
    ///
    /// The exe arm is `FUN_00457970` case `0x29200004` (VA `0x457970`,
    /// file `0x57970`, ev `ev_2211eb8f…`): the recipient length gate
    /// (`0 < len < 0x15`) wraps the close event, so an empty or overlong
    /// nickname leaves the sheet mounted, and a valid one closes it and
    /// copies the name out. The sheet posts no wire frame on either
    /// path. Archives absent -> skip cleanly (CI has no game data).
    /// #916 Room ord `0x1320003D` -> sheet ord `0x85200003`. Live caller
    /// chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_art` -> `enter_room_by_clicks` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_room_control`
    /// -> `ScreenGame::open_conference_dialog` -> `paint_room` ->
    /// `OnlineSession::ingest_snapshot` (CLOSE rect) ->
    /// `ScreenGame::click_room_dialog` -> `conference::action_for`.
    ///
    /// The exe posts message type `0x14` from Room's `FUN_0048fd20`
    /// (file `0x8fd20`); the pump case constructs `CDConference`
    /// (`FUN_0045ee30`, file `0x5ee30`) and writer `FUN_0045f5d0` (file
    /// `0x5f5d0`) resolves the three paint ids and moves the CLOSE
    /// control `+0x32` px in x. The class' command virtual
    /// `FUN_0045f4e0` (VA `0x45f4e0`, file `0x5f4e0`, ev
    /// `ev_18a5bda1f4f02a7d4871975b6af1128f79370b0e8149cee4c874ef93121666c9`)
    /// posts the close event `(100, 0)` and nothing else. Archives
    /// absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_room_conference_press_mounts_the_sheet_and_its_close_closes_it_from_boot() {
        if !archives_present() {
            println!(
                "SKIP tier3_live_room_conference_press_mounts_the_sheet_and_its_close_closes_it_from_boot: missing install-root interface archive"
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
            "no sheet before the CONFERENCE press"
        );
        let frame_rect = staged_conference_rect(CONFERENCE_FRAME_CODE, false);
        let before = paint_frame(&mut session);

        let (x, y) = staged_code_centre(&mut session, Screen::Room, 0x1320_003D);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().room_dialog(),
            Some(RoomDialog::Conference),
            "the staged CONFERENCE rect mounts the parked sheet"
        );
        assert_eq!(
            session
                .game_mut()
                .mounted_conference_sheet_placements()
                .len(),
            3,
            "the mounted sheet carries its three writer-resolved ids"
        );
        let sheet_open = paint_frame(&mut session);
        assert!(
            changed_pixels(&before, &sheet_open, frame_rect) > 0,
            "the mounted sheet must ink its staged frame plate"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the mount is local: the press posts no opcode"
        );

        // The writer moves the CLOSE control `+0x32` px in x, so the bind
        // rect is not the hit area the sheet answers: a press at the bind
        // centre must leave the sheet mounted.
        let bind_close = staged_conference_rect(CONFERENCE_CLOSE_CODE, false);
        let (bind_x, bind_y) = rect_centre(bind_close);
        session.ingest_snapshot(&InputSnapshot::click_at(bind_x, bind_y));
        assert_eq!(
            session.game_mut().room_dialog(),
            Some(RoomDialog::Conference),
            "the bind rect of a moved CLOSE control answers nothing"
        );

        let mounted_close = staged_conference_rect(CONFERENCE_CLOSE_CODE, true);
        let (close_x, close_y) = rect_centre(mounted_close);
        session.ingest_snapshot(&InputSnapshot::click_at(close_x, close_y));
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "the written CLOSE rect closes the sheet"
        );
        assert!(
            session
                .game_mut()
                .mounted_conference_sheet_placements()
                .is_empty(),
            "the closed sheet stops painting"
        );
        let closed = paint_frame(&mut session);
        assert!(
            changed_pixels(&sheet_open, &closed, frame_rect) > 0,
            "the closed sheet stops inking its frame plate"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "CLOSE posts no wire frame"
        );
        finish(session, gateway.server);
    }

    #[test]
    fn tier3_live_room_whisper_sheet_ok_needs_a_one_to_twenty_byte_nickname_from_boot() {
        if !archives_present() {
            println!(
                "SKIP tier3_live_room_whisper_sheet_ok_needs_a_one_to_twenty_byte_nickname_from_boot: missing install-root interface archive"
            );
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let (tab_x, tab_y) = staged_code_centre(&mut session, Screen::Room, 0x1320_1011);
        session.ingest_snapshot(&InputSnapshot::click_at(tab_x, tab_y));
        assert_eq!(
            session.game_mut().room_dialog(),
            Some(RoomDialog::Whisper),
            "the WHISPER press mounts the picker"
        );

        // Empty recipient: the exe's length gate wraps the close event,
        // so OK does nothing at all.
        let (ok_x, ok_y) = rect_centre(staged_whisper_rect(0x2920_0004));
        session.ingest_snapshot(&InputSnapshot::click_at(ok_x, ok_y));
        assert_eq!(
            session.game_mut().room_dialog(),
            Some(RoomDialog::Whisper),
            "OK on an empty nickname leaves the sheet mounted"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the refused OK posts no wire frame"
        );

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
            session.game_mut().whisper_sheet_recipient(),
            "peer",
            "the open sheet's edit takes the typed nickname"
        );
        session.ingest_snapshot(&InputSnapshot::click_at(ok_x, ok_y));
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "a one-to-twenty-byte nickname closes the sheet from OK"
        );
        assert_eq!(session.game_mut().room_chat_tab(), RoomChatTab::Whisper);
        assert!(
            observed(&gateway.reports).is_empty(),
            "the picker hands the name to its parent, never to the wire"
        );
        finish(session, gateway.server);
    }

    /// #916 Room ord `0x24200002` (`IDC_BUTTON_DCROOM_CREATE`). Live
    /// caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_room_with_create_sheet_open` -> `OnlineSession::ingest_snapshot`
    /// -> `ScreenGame::click_room_dialog` -> `create_room_action_at` ->
    /// `CreateRoomForm::commit` -> `OnlineSession::flush_create_room` ->
    /// `C2S 2004`. The exe arm is `FUN_00436360` case `0x24200002` (VA
    /// `0x436360`, file `0x36360`), which assembles the `0x7d4` (2004)
    /// body from the dialog's mode words and title (batch
    /// `ev_8f75b1f8b7f973223d253cf2b6d1b247703806e483decb26401c09b119e28b44`).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_room_create_sheet_commit_posts_one_2004_from_boot() {
        if !archives_present() {
            println!(
                "SKIP tier3_live_room_create_sheet_commit_posts_one_2004_from_boot: missing install-root interface archive"
            );
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let mut session = boot_room_with_create_sheet_open(gateway.port);
        let committed_title = session.game_mut().create_room_form().title.clone();
        assert!(
            !committed_title.is_empty(),
            "the exe prefills one of its eight default titles on open"
        );

        // An untouched sheet refuses the commit: the exe's OK handler
        // posts the unset-mode notices and no 2004 (`+0x20e == 2`,
        // `+0x20d == 3`).
        let (x, y) = staged_dialog_centre(Dialog::CreateRoom, CREATE_ROOM_CREATE_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().room_dialog(),
            Some(RoomDialog::CreateRoom),
            "CREATE on the fresh-open sentinel keeps the sheet open"
        );
        paint(&mut session);
        assert!(
            observed(&gateway.reports).is_empty(),
            "an unset mode and key post no 2004"
        );

        // The two pairs the exe requires before OK.
        for code in [CREATE_ROOM_NORMAL_MODE_CODE, CREATE_ROOM_3KEY_MODE_CODE] {
            let (x, y) = staged_dialog_centre(Dialog::CreateRoom, code);
            session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        }
        assert_eq!(
            session.game_mut().create_room_form().live_battle,
            Some(false),
            "the NORMAL press writes the normal family word"
        );
        assert_eq!(
            session.game_mut().create_room_form().seven_key,
            Some(false),
            "the later 3KEY press writes the key word"
        );

        let (x, y) = staged_dialog_centre(Dialog::CreateRoom, CREATE_ROOM_CREATE_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "the CREATE press closes the sheet before the answer arrives"
        );
        paint(&mut session);

        let body = wait_for_opcode(&gateway.reports, Request::CreateRoom.id());
        let created =
            o2jam_net::message::CreateRoom::decode_body(&body).expect("the 2004 body decodes");
        assert!(
            !created.title.is_empty() && committed_title.starts_with(created.title.as_str()),
            "the 2004 carries the dialog's title up to the 22-byte field cap: {} of {committed_title}",
            created.title
        );
        assert_eq!(
            created.key_mode,
            o2jam_net::message::KeyMode::ThreeKeys,
            "the key press reaches the 2004 key byte"
        );
        assert_eq!(
            created.game_mode,
            o2jam_net::message::GameMode::Normal,
            "the mode press reaches the 2004 mode byte"
        );
        assert_eq!(
            session.screen(),
            Screen::Room,
            "no 2005 answer yet, so the board stays"
        );
        paint(&mut session);
        assert_eq!(
            observed(&gateway.reports)
                .iter()
                .filter(|(id, _)| *id == Request::CreateRoom.id())
                .count(),
            0,
            "one CREATE press posts one 2004, never a second"
        );
        finish(session, gateway.server);
    }

    /// #916 Room ord `0x24200003` (`IDC_BUTTON_DCROOM_CANCEL`). Live
    /// caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_room_with_create_sheet_open` -> `OnlineSession::ingest_snapshot`
    /// -> `ScreenGame::click_room_dialog` -> the Cancel arm ->
    /// `ScreenGame::push_lobby_char` (the chat edit the exe re-focuses).
    /// The exe arm is `FUN_00436360` case `0x24200003` (VA `0x436360`,
    /// file `0x36360`): it posts the close event `FUN_00478c90(100,0,0,0)`
    /// and then `FUN_0048ef00` (VA `0x48ef00`, file `0x8ef00`) resolves
    /// the room chat edit `0x13300015` and focuses a caret on it, so the
    /// cancelled sheet hands the keyboard back to the chat line. Neither
    /// helper posts a wire frame (batch `ev_56d1c67c1310d62cb581288d7a236d3f80f09f005705d02467fa63eaeedf5a8c`).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_room_create_sheet_cancel_dismisses_and_gives_the_chat_edit_back_from_boot() {
        if !archives_present() {
            println!(
                "SKIP tier3_live_room_create_sheet_cancel_dismisses_and_gives_the_chat_edit_back_from_boot: missing install-root interface archive"
            );
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        session.ingest_snapshot(&InputSnapshot::motion_to(
            BARE_BOARD_POINT.0,
            BARE_BOARD_POINT.1,
        ));
        let bare_board = paint_frame(&mut session);

        let (x, y) = staged_code_centre(&mut session, Screen::Room, 0x1320_0007);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().room_dialog(),
            Some(RoomDialog::CreateRoom),
            "the staged CREATE rect mounts the create-room sheet"
        );
        let sheet_open = paint_frame(&mut session);
        assert_ne!(
            bare_board, sheet_open,
            "the mounted sheet must ink the board it covers"
        );

        let (x, y) = staged_dialog_centre(Dialog::CreateRoom, CREATE_ROOM_CANCEL_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "the CANCEL press closes the sheet without a commit"
        );
        session.ingest_snapshot(&InputSnapshot::motion_to(
            BARE_BOARD_POINT.0,
            BARE_BOARD_POINT.1,
        ));
        assert_eq!(
            paint_frame(&mut session),
            bare_board,
            "CANCEL leaves no sheet ink behind: the bare board returns"
        );
        session.game_mut().push_lobby_char('z');
        assert_eq!(
            session.game_mut().lobby_chat(LobbyChat::Room).draft(),
            "z",
            "the closed sheet hands the keyboard back to the room chat edit"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "neither the close event nor the refocus posts a wire frame"
        );
        finish(session, gateway.server);
    }

    /// #916 Room ord `0x2420B004` (`IDC_BUTTON_DCROOM_NORMAL_MODE`). Live
    /// caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_room_with_create_sheet_open` -> `OnlineSession::ingest_snapshot`
    /// -> `ScreenGame::click_room_dialog` -> the NormalMode arm ->
    /// `ScreenGame::paint_create_room_toggle_selection` ->
    /// `paint_at`. The exe arm is `FUN_00435aa0` case `0x2420b004` (VA
    /// `0x435aa0`, file `0x35aa0`): in a create dialog the pressed mode
    /// word writes the family byte `+0x20e = 0` (normal), relights the
    /// two-wide mode radio group from `0x2420b004`, resets the key-word
    /// sentinel `+0x20d = 3` and plays the `(9,0)` click sound; no wire
    /// frame is posted (batch
    /// `ev_4e91ba751bb41cfcaadfa6d8247720d45e4aa5dd82deb77c4e0372c106d3960d`).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_room_create_sheet_normal_mode_toggle_selects_the_normal_face_from_boot() {
        if !archives_present() {
            println!(
                "SKIP tier3_live_room_create_sheet_normal_mode_toggle_selects_the_normal_face_from_boot: missing install-root interface archive"
            );
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let mut session = boot_room_with_create_sheet_open(gateway.port);
        assert_eq!(
            session.game_mut().create_room_form().live_battle,
            None,
            "a fresh open leaves both faces on the exe's untouched sentinel"
        );
        // Fresh create open leaves the key group gates zero, so a mode
        // press must arm them first (`docs/create-room-click-model.md`
        // §2-3). Press LIVE, then pick a key face so the NORMAL press
        // has a sentinel to reset: the exe writes `+0x20d = 3` beside
        // `+0x20e = 0`.
        let (x, y) = staged_dialog_centre(Dialog::CreateRoom, CREATE_ROOM_LIVE_MODE_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().create_room_form().live_battle,
            Some(true),
            "the LIVE press arms the key group first"
        );
        let (x, y) = staged_dialog_centre(Dialog::CreateRoom, CREATE_ROOM_3KEY_MODE_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().create_room_form().seven_key,
            Some(false),
            "the armed 3KEY press writes the key word first"
        );
        let normal_rect = staged_dialog_rect(Dialog::CreateRoom, CREATE_ROOM_NORMAL_MODE_CODE);
        let three_key_rect = staged_dialog_rect(Dialog::CreateRoom, CREATE_ROOM_3KEY_MODE_CODE);
        let before = paint_frame(&mut session);

        let (x, y) = rect_centre(normal_rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().create_room_form().live_battle,
            Some(false),
            "the NORMAL press writes the normal family word"
        );
        assert_eq!(
            session.game_mut().create_room_form().seven_key,
            None,
            "the mode press resets the key word to the exe's untouched sentinel"
        );
        let after = paint_frame(&mut session);
        assert!(
            changed_pixels(&before, &after, normal_rect) > 0,
            "the pressed toggle paints its selected face inside its own rect"
        );
        assert!(
            changed_pixels(&before, &after, three_key_rect) > 0,
            "the cleared key face returns to its enabled rest face, not a disabled dark plate"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the mode toggle is local: no opcode is queued"
        );
        finish(session, gateway.server);
    }

    /// The next frame the gateway recorded, with a bounded wait so a
    /// missing frame fails the leg instead of hanging it.
    fn next_frame(reports: &Receiver<Frame>) -> (u16, Vec<u8>) {
        let wait = std::time::Duration::from_secs(5);
        match reports.recv_timeout(wait) {
            Ok(frame) => (frame.id, frame.payload),
            Err(error) => panic!("no frame within {wait:?}: {error}"),
        }
    }

    /// #916 Room ords `0x1320100E` (`IDC_BUTTON_SROOM_CHAT_ALL`),
    /// `0x1320100F` (`_FRIEND`) and `0x13201010` (`_GUILD`). Live caller
    /// chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_art` -> `enter_room_by_clicks` ->
    /// `ScreenGame::stage_web_whisper_target` (the page's nickname
    /// report-back, the exe's message `0x1bbe` into
    /// `FUN_00490750`) -> `OnlineSession::ingest_snapshot` ->
    /// `ScreenGame::click_room_control` ->
    /// `ScreenGame::select_room_chat_tab` ->
    /// `ChatState::clear_room_whisper_target` -> `route_raw_key` ->
    /// `OnlineSession::room_chat_took_enter` -> `flush_room_chat_action`
    /// -> `C2S 2012`.
    ///
    /// The exe arm is `FUN_0048fb40` (VA `0x48fb40`, file `0x8fb40`,
    /// ev `ev_26e63ef7…`): all three codes pass `0x1320100e` to the
    /// four-wide tab helper `FUN_0048c810` (file `0x88c10`) and then
    /// zero the chat mode word `+0x78` through `FUN_00492940`
    /// (VA `0x492940`, file `0x92940`, ev `ev_5556883844…`), so FRIEND
    /// and GUILD relight ALL and never their own code. The word's one
    /// reader is `FUN_00492960` (VA `0x492960`, file `0x92960`, one
    /// caller, ev `ev_6693197b…`): the room chat edit's Enter arm
    /// `FUN_0048f3a0` (VA `0x48f3a0`, file `0x8f3a0`) sends the plain
    /// line as the whisper `0x7e1` (2017) only while the word reads
    /// `3`, and as the public `0x7dc` (2012) otherwise. The peer that
    /// writes `3` is the page report-back handler `FUN_00490750`
    /// (VA `0x490750`, file `0x90750`, ev
    /// `ev_ec347fa4c24051120fe5b32d485ac368f7945ee401f9002de14ba3bde9757b5a`).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_room_chat_mode_tabs_clear_the_staged_whisper_from_boot() {
        if !archives_present() {
            println!(
                "SKIP tier3_live_room_chat_mode_tabs_clear_the_staged_whisper_from_boot: missing install-root interface archive"
            );
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        assert_eq!(session.screen(), Screen::Room, "leg starts on Room");
        let mut keymap = Keymap::new();

        // The page's nickname report stages mode 3, so the next plain
        // line leaves as the whisper 2017 the Enter arm picks.
        assert!(
            session.game_mut().stage_web_whisper_target("WebPeer"),
            "the report-back stages one peer"
        );
        assert_eq!(session.game_mut().web_whisper_target(), Some("WebPeer"));
        for (code, text) in [(KeyCode::KeyH, "h"), (KeyCode::KeyI, "i")] {
            let _ = route_raw_key(&mut session, &mut keymap, code, Some(text));
        }
        let _ = route_raw_key(&mut session, &mut keymap, KeyCode::Enter, None);
        let (id, body) = next_frame(&gateway.reports);
        assert_eq!(
            id, 2017,
            "whisper mode sends the staged peer's 2017, never a public 2012"
        );
        let whisper =
            o2jam_net::rooms::SendWhisper::decode_body(&body).expect("the 2017 body decodes");
        assert_eq!(whisper.recipient, "WebPeer");
        assert_eq!(whisper.content, "hi");

        // Each of the three mode tabs zeroes the word, so the very next
        // line is public again.
        for code in [0x1320_100E_u32, 0x1320_100F, 0x1320_1010] {
            assert!(
                session.game_mut().stage_web_whisper_target("WebPeer"),
                "the report-back restages the peer before {code:#x}"
            );
            let (x, y) = staged_code_centre(&mut session, Screen::Room, code);
            session.ingest_snapshot(&InputSnapshot::click_at(x, y));
            assert_eq!(
                session.game_mut().web_whisper_target(),
                None,
                "{code:#x} zeroes the chat mode word the Enter arm reads"
            );
            assert_eq!(
                session.game_mut().room_chat_tab(),
                RoomChatTab::All,
                "{code:#x} relights the ALL tab, never its own code"
            );
            for (key, text) in [(KeyCode::KeyH, "h"), (KeyCode::KeyI, "i")] {
                let _ = route_raw_key(&mut session, &mut keymap, key, Some(text));
            }
            let _ = route_raw_key(&mut session, &mut keymap, KeyCode::Enter, None);
            let (id, body) = next_frame(&gateway.reports);
            assert_eq!(
                id, 2012,
                "after {code:#x} the line leaves as the public 2012, never a 2017"
            );
            assert_eq!(body, b"hi".to_vec(), "the public body is the draft");
        }
        assert!(
            observed(&gateway.reports).is_empty(),
            "the three tab presses queue nothing of their own"
        );
        paint(&mut session);
        finish(session, gateway.server);
    }
}
