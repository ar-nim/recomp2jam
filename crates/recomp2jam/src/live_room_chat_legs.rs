//! Live-input legs for the Room chat/row family (#945-#948,
//! #971-#974). Boot/gateway/paint helpers come from
//! `crate::live_leg_support` (#926); every leg skips cleanly when the
//! installed archives are absent (CI has no game data, #0a3ba).

#[cfg(test)]
mod live_room_chat_leg_tests {
    use crate::live_leg_support::*;
    use o2jam_net::rooms::{MainRoomAdminMessage, MainRoomUserMessage, SendWhisperResponse};
    use o2jam_net::{
        AuthResponse, ChannelList, ChannelLoginResponse, JoinRoomResponse, Request, RoomList,
        WireMessage,
    };
    use o2jam_render::{has_ink_near, pack_xrgb, Rect};
    use o2jam_shell::screens::game::{JoinAnswerRefusal, LobbyChat, RoomJoinRefusal};
    use o2jam_shell::screens::messenger::{NativeRoomFriendHost, RoomFriendConstruction};
    use o2jam_shell::screens::paint::channel_chat_row_text;
    use o2jam_shell::{GameLoop, InputSnapshot, Keymap, Screen};
    use std::io::Write;
    use std::net::TcpStream;
    use std::sync::mpsc::{self, Receiver};
    use std::thread::JoinHandle;
    use std::time::Duration;
    use winit::keyboard::KeyCode;

    /// Gateway handles for the started-row server refusal.
    struct StartedRoomGateway {
        port: u16,
        posted_opcodes: Receiver<u16>,
        answer_written: Receiver<()>,
        server: JoinHandle<()>,
    }

    fn expect_boot_request(stream: &mut TcpStream, want: u16) {
        let frame = o2jam_net::testing::read_frame(stream);
        assert_eq!(frame.id, want, "boot request {want}");
    }

    fn send_response(stream: &mut TcpStream, message: &impl WireMessage) {
        stream.write_all(&message.encode()).unwrap();
    }

    /// The five-frame login/channel/room-list exchange every live leg
    /// boots through.
    fn answer_boot_exchange(stream: &mut TcpStream) {
        expect_boot_request(stream, Request::Authorize.id());
        send_response(
            stream,
            &AuthResponse {
                result_code: 0,
                tail: vec![],
            },
        );
        expect_boot_request(stream, Request::GetChannelList.id());
        send_response(
            stream,
            &ChannelList {
                channels: vec![channel_row()],
            },
        );
        expect_boot_request(stream, Request::ChannelLogin.id());
        send_response(
            stream,
            &ChannelLoginResponse {
                result_code: 0,
                restricted: Some(false),
            },
        );
        expect_boot_request(stream, Request::GetChannelInfo.id());
        send_response(
            stream,
            &RoomList {
                rooms: vec![room_row()],
            },
        );
    }

    /// The shared boot gateway answers 3002 with success. This one
    /// answers the started row with the pinned 3003 result -5 instead.
    fn spawn_started_room_gateway() -> StartedRoomGateway {
        let (posted, posted_opcodes) = mpsc::channel();
        let (answer_written_tx, answer_written) = mpsc::channel();
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            answer_boot_exchange(&mut stream);
            while let Some(frame) = read_frame_until_eof(&mut stream) {
                posted.send(frame.id).unwrap();
                if frame.id == Request::JoinWaiting.id() {
                    send_response(
                        &mut stream,
                        &JoinRoomResponse {
                            result_code: u32::from_le_bytes((-5i32).to_le_bytes()),
                            room: None,
                        },
                    );
                    answer_written_tx.send(()).unwrap();
                }
            }
        });
        StartedRoomGateway {
            port,
            posted_opcodes,
            answer_written,
            server,
        }
    }

    /// Paint until the 3003 verdict reaches the sheet painter.
    fn paint_until_in_progress_sheet(session: &mut crate::session::OnlineSession) {
        for _ in 0..MAX_SCREEN_PAINTS {
            if session.game_mut().join_answer_refusal() == Some(JoinAnswerRefusal::GameInProgress) {
                return;
            }
            paint(session);
        }
        panic!("the 3003 result -5 never posted the in-progress sheet");
    }

    /// Absolute native rect of one staged Room placement. Geometry is
    /// read from the same `.bnd` block the painter consumes.
    fn staged_room_rect(session: &mut crate::session::OnlineSession, id: &str) -> Rect {
        session
            .game_mut()
            .scene_placements(Screen::Room)
            .iter()
            .find(|placed| placed.id == id)
            .unwrap_or_else(|| panic!("no staged Room placement {id}"))
            .rect
    }

    fn changed_pixels(before: &[u32], after: &[u32]) -> usize {
        before
            .iter()
            .zip(after)
            .filter(|(was, now)| was != now)
            .count()
    }

    /// Constructor words at exe `0x57f5f0` / file `0x17f5f0`
    /// (`ev_63374b969942716ef0c5c63d784d42685e4ff6d235ee2f8faf6781222760778b`).
    /// Expected values are literals, not the production constants.
    fn assert_exe_friend_constructor_words(host: &NativeRoomFriendHost) {
        assert_eq!(host.vftable(), "CWebFriendCtrl::vftable");
        assert_eq!(host.trailing_flags(), [1, 0, 0]);
        assert_eq!(
            host.page_boundary_open(),
            "OPEN: no gamefine_main.asp render or wire capture (#405)"
        );
    }

    /// Builder shape at exe `0x495710` / file `0x95710`
    /// (`ev_b62e2c0bd60eb1f26551babcc1bd555d6c574f70a13eacb2eeceec6a471ac059`).
    fn assert_exe_room_builder_shape(construction: &RoomFriendConstruction) {
        assert_eq!(construction.control_code(), 0x1350_0047);
        assert_eq!(
            construction.url_prefix(),
            "http://game1.o2jam.com/gamefind_new/gamefine_main.asp?USER_INDEX_ID="
        );
        assert_eq!(construction.gift_suffixes(), ["&GiftOn=F", "&GiftOn=T"]);
        assert_eq!(construction.object_bytes(), 0x1028);
        assert_eq!(construction.rect_horizontal_margin(), 7);
        assert_eq!(construction.url_buffer_bytes(), 0x800);
    }

    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `assemble_online_session` -> `boot_live_leg_with_art` ->
    /// `enter_room_by_clicks` -> `route_raw_key` (draft keys, then Enter)
    /// -> `OnlineSession::room_chat_took_enter` ->
    /// `OnlineSession::flush_room_chat_action` -> `OnlineSession::flush_lobby_chat`
    /// -> `OnlineSession::flush_lobby_chat` C2S 2012 -> `paint_room_chat_from_top_with_caret`.
    /// Exe `FUN_0048ef00` (VA `0x48ef00`, file `0x8ef00`, ev
    /// `ev_241b9067b870761aaa3cb2be25c07bf7cf5f81e34ac11552236704c5efbbb8b5`)
    /// opens edit on `0x13300015`; Enter arm `FUN_0048f3a0` (ev
    /// `ev_bc30429fde2be57b9806a2aa35e4f04768f279997b5617ce4c8905976d3e2ef8`)
    /// dispatches `0x7dc` (2012) when chat mode word != 3, and parent
    /// `FUN_00491190` case `0x7dc` (ev
    /// `ev_1f4cc494c532794dd3478277d6e339fd6409abc0f772d3b459c3d9fef69bf21e`)
    /// writes body via `FUN_00555e30` (writes `strlen + 1` bytes including
    /// the NUL terminator, `ev_d3c9953a42312218f21de8a1c991e53f5e68da77040e61a81f0d20646a9b77b1`)
    /// then clears the edit via `FUN_00518000(0)`. So `ping` leaves as
    /// `b"ping\0"` and the draft clears. Archives absent -> skip cleanly.
    /// WRONG CODE
    #[test]
    fn live_room_typed_draft_inks_the_staged_edit_rect_and_sends_one_2012_from_boot() {
        if !archives_present() {
            println!("SKIP live_room_typed_draft_inks_the_staged_edit_rect_and_sends_one_2012_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);

        let edit_rect = staged_room_rect(&mut session, "IDC_EDIT_SROOM_CHAT");
        let rest = staged_rect_pixels(&mut session, edit_rect);
        let mut keymap = Keymap::new();
        for (code, text) in [
            (KeyCode::KeyP, "p"),
            (KeyCode::KeyI, "i"),
            (KeyCode::KeyN, "n"),
            (KeyCode::KeyG, "g"),
        ] {
            let _ = route_raw_key(&mut session, &mut keymap, code, Some(text));
        }
        assert_eq!(
            session.game_mut().lobby_chat(LobbyChat::Room).draft(),
            "ping",
            "four live key edges reach the Room draft"
        );
        let typed = staged_rect_pixels(&mut session, edit_rect);
        assert!(
            changed_pixels(&rest, &typed) > 0,
            "the draft inks the staged IDC_EDIT_SROOM_CHAT rect"
        );

        let _ = route_raw_key(&mut session, &mut keymap, KeyCode::Enter, None);
        let body = wait_for_opcode(&gateway.reports, 2012);
        assert_eq!(
            body,
            b"ping\0".to_vec(),
            "exe 0x491190 case 0x7dc sends the NUL-terminated 2012 body"
        );
        assert_eq!(
            session.game_mut().lobby_chat(LobbyChat::Room).draft(),
            "",
            "the sent draft clears"
        );
        finish(session, gateway.server);
    }

    /// #946/#971/#972/#974 Room ord 19 and 2013/2014/2019 shell half.
    /// Pixels that moved from `before` toward `ink` (RGB): the
    /// projection of the change on the background-to-ink segment
    /// reaches at least 45% of the way, with every channel within
    /// 40 of that segment. Anti-aliased glyphs over the blue well
    /// blend toward the background and stay outside a plain
    /// near-ink band around the pure ink, but they still lie on
    /// the way to it; the gray user row reaches the band, the
    /// amber admin row is read by direction instead.
    fn pixels_moving_toward(before: &[u32], after: &[u32], ink: [i32; 3]) -> usize {
        fn channels(pixel: u32) -> [i32; 3] {
            [
                ((pixel >> 16) & 0xFF) as i32,
                ((pixel >> 8) & 0xFF) as i32,
                (pixel & 0xFF) as i32,
            ]
        }
        before
            .iter()
            .zip(after)
            .filter(|(was, now)| {
                let back = channels(**was);
                let pure = channels(**now);
                let segment: [i32; 3] = [ink[0] - back[0], ink[1] - back[1], ink[2] - back[2]];
                let delta: [i32; 3] = [pure[0] - back[0], pure[1] - back[1], pure[2] - back[2]];
                let len_sq: i32 = segment.iter().map(|v| v * v).sum();
                if len_sq == 0 {
                    return false;
                }
                let dot: i32 = delta.iter().zip(segment).map(|(d, s)| d * s).sum();
                // Projection at least 45% of the segment...
                if dot * 100 < len_sq * 45 {
                    return false;
                }
                // ...and the pixel lands on the segment (per-channel
                // residual against the projected point).
                (0..3).all(|c| {
                    let projected = back[c] + dot * segment[c] / len_sq;
                    (pure[c] - projected).abs() <= 40
                })
            })
            .count()
    }

    /// seam: decoded 2013/2014 wire rows staged at shell
    /// `push_lobby_user_message` / `push_lobby_admin_message` into `room_chat`,
    /// then painted by `ScreenGame::paint_at` -> `paint_room_chat`.
    /// Live chain from boot to Room board:
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport` ->
    /// `assemble_online_session` -> `enter_room_by_clicks` ->
    /// `ScreenGame::paint_at` -> `paint_room_chat`. Exe handlers
    /// `FUN_0055bfa0` (2013) and `FUN_0055c020` (2014) (VA `0x55bfa0` /
    /// `0x55c020`, ev `ev_57df9d4ff033ab262e064545f7c74767b4bf8b3d9532a121fc385d449b0c2eb0`)
    /// both format one `[%12s] %s` string (`channel_chat_row_text` renders
    /// `[{:>12}] {text}` for non-whisper rows) and post `0x479010` with low
    /// tag `0x7dd` vs `0x7de` and high word `2`; Room queue consumer
    /// `FUN_0048f090` (ev
    /// `ev_bc0481cf2e9bbac335ffabef07cf9fb348e53861214aa47136581d31953397cd`)
    /// inks `0x7dd` with `0xdedede` (`DE,DE,DE`) and `0x7de` with COLORREF
    /// `0x71e6` (`E6,71,00` amber), then calls `FUN_0048f360` (ev
    /// `ev_2f33caac723caf3aa0c6f40a05fa98aaf41e36414e3aee06f5cf1655f9f49344`)
    /// into list `0x13800014`. Entry hints (`ev_26d64ff86e9a494d2b3d257acd2740c003b201bb754d392300c76761eceafbfd`)
    /// stay four system rows above them. Archives absent -> skip cleanly.
    /// CONFIRMED
    #[test]
    fn live_room_chat_rows_ink_two_distinct_senders_in_the_staged_list_from_boot() {
        if !archives_present() {
            println!("SKIP live_room_chat_rows_ink_two_distinct_senders_in_the_staged_list_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);

        let list_rect = staged_room_rect(&mut session, "IDC_LIST_SROOM_CHAT");
        let rest = staged_rect_pixels(&mut session, list_rect);
        session.game_mut().push_lobby_user_message(
            LobbyChat::Room,
            &MainRoomUserMessage {
                sender: "alice".to_owned(),
                content: b"hello".to_vec(),
            },
        );
        session.game_mut().push_lobby_admin_message(
            LobbyChat::Room,
            &MainRoomAdminMessage {
                sender: "op".to_owned(),
                content: b"quiet please be kind".to_vec(),
            },
        );
        // Room entry posted the four hint lines first (`FUN_0048e990`
        // clears the list, then posts the literals as opcode-0 system
        // rows, REA `ev_1f0f19b79c0efb1fd51ce28601f5d4b8bb980ef02732b8b7ba175ed33b83b704`),
        // so the wire rows sit below them: find each by sender/content
        // instead of pinning list indices.
        let rows = session.game_mut().room_chat();
        assert_eq!(
            rows.iter().filter(|row| row.system_line).count(),
            4,
            "the four entry hints stand at the top of the room list"
        );
        assert_eq!(
            rows.iter().filter(|row| !row.system_line).count(),
            2,
            "both decoded rows are staged below the hints"
        );
        let alice = rows
            .iter()
            .find(|row| row.sender == "alice" && row.text == "hello")
            .expect("the 2013 row is staged");
        assert!(!alice.admin, "the alice row is a user row");
        let op = rows
            .iter()
            .find(|row| row.sender == "op" && row.admin)
            .expect("the 2014 row is staged");
        assert_eq!(op.text, "quiet please be kind");

        let painted = staged_rect_pixels(&mut session, list_rect);
        assert!(
            changed_pixels(&rest, &painted) > 0,
            "the two rows change the staged list rect"
        );
        // Anti-aliased rows rarely reach full coverage, so presence is
        // near-ink (the hint rows' system ink is never near gray).
        assert!(
            has_ink_near(&painted, pack_xrgb(0xDE, 0xDE, 0xDE)),
            "the 2013 row carries the pinned light-gray ink"
        );
        assert!(
            pixels_moving_toward(&rest, &painted, [0xE6, 0x71, 0x00]) > 0,
            "the 2014 row carries the pinned amber ink"
        );
        finish(session, gateway.server);
    }

    /// Stage the install's real `OJNList.dat` into a booted session and
    /// return one 3Key-eligible catalog song id (`charts & 7 != 0`).
    fn stage_real_song_catalog(session: &mut crate::session::OnlineSession) -> u16 {
        let path = crate::install_root().join("O2Jam/Image/OJNList.dat");
        let bytes = std::fs::read(&path).expect("install OJNList.dat is readable");
        let entries = o2jam_file::parse_ojn_list(&bytes).expect("OJNList.dat parses");
        session.set_song_catalog(&entries);
        let songs = session.game_mut().select_songs();
        assert!(
            !songs.iter().any(|song| song.song_id == 0),
            "song id 0 is absent from the install song catalog"
        );
        assert!(
            !songs.iter().any(|song| song.song_id == 9999),
            "literal unregistered id 9999 is absent from the install catalog"
        );
        let pick = songs
            .iter()
            .find(|song| song.charts.bits() & 7 != 0)
            .expect("install catalog carries a standard-chart song");
        u16::try_from(pick.song_id).expect("catalog song id fits u16")
    }

    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `assemble_online_session` -> `boot_live_leg_with_art` ->
    /// `enter_room_by_clicks` -> `OnlineSession::ingest_snapshot` ->
    /// `ScreenGame::click_room_row` -> `OnlineSession::dispatch_room_press`
    /// -> C2S 3002 -> `Screen::Waiting` (eligible); local refusal path
    /// `ScreenGame::room_join_refusal_for` -> `ScreenGame::stage_room_join_refusal`
    /// -> `paint_information_message` (refused). Exe `FUN_00493a50`
    /// (VA `0x493a50`, file `0x93a50`, ev
    /// `ev_bc30429fde2be57b9806a2aa35e4f04768f279997b5617ce4c8905976d3e2ef8`,
    /// also `ev_92af29edd8615724d9797629142e7e4d7219fdf74459ae3b7cd4b52c6c3bf924`)
    /// looks up `(record+0x88 & 0xfffffff)` in song catalog `DAT_00779530..2c`
    /// unconditionally — no `music_id != 0` exemption — and when absent
    /// formats `0x648330` (`등록되지 않은 곡을\n사용하고 있는`, bytes ev
    /// `ev_dd59360735c7662d09d95a0d13352a6503472681ad62db26227d18c255a84688`)
    /// via `FUN_00478c90(1,0,...,0)` and returns `-1` so `0x48fd20` posts
    /// no `0xbba` (3002) join (`0x48fd20` ev
    /// `ev_a699b407092506b7b9cd0ac1ea91bba4bb3eac403971766292e1293d3ee2a3da`).
    /// With a catalog song and `key_mode` 0, `user_count != capacity` and
    /// state byte != 3 it reaches the join event. Archives absent -> skip.
    /// WRONG CODE
    #[test]
    fn live_room_row_press_joins_when_eligible_and_refuses_without_a_frame_when_not() {
        if !archives_present() {
            println!("SKIP live_room_row_press_joins_when_eligible_and_refuses_without_a_frame_when_not: missing install-root interface archive");
            return;
        }
        let eligible_gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut eligible = boot_live_leg_with_art(eligible_gateway.port, false);
        dismiss_splash(&mut eligible);
        enter_room_by_clicks(&mut eligible);
        let known_song = stage_real_song_catalog(&mut eligible);
        assert_ne!(known_song, 0);
        let mut eligible_room = room_row();
        eligible_room.music_id = known_song;
        eligible_room.key_mode = 0;
        eligible_room.min_level = 0;
        eligible_room.max_level = 0;
        eligible.game_mut().set_rooms(vec![eligible_room]);
        join_waiting_by_click(&mut eligible, &eligible_gateway.join_answer_written);
        assert_eq!(
            eligible.screen(),
            Screen::Waiting,
            "eligible catalog row joins"
        );
        finish(eligible, eligible_gateway.server);

        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        stage_real_song_catalog(&mut session);
        let mut refused_room = room_row();
        refused_room.music_id = 9999;
        refused_room.min_level = 0;
        refused_room.max_level = 0;
        let rest = paint_frame(&mut session);
        session.game_mut().set_rooms(vec![refused_room]);
        click_staged(&mut session, Screen::Room, "IDC_BUTTON_SROOM_EXBUTTON1");
        paint(&mut session);
        assert_eq!(session.screen(), Screen::Room, "refused row stays in Room");
        assert_eq!(
            session.game_mut().room_join_refusal(),
            Some(RoomJoinRefusal::UnregisteredSong),
            "the unregistered-song caption arm is staged"
        );
        assert!(
            changed_pixels(&rest, &paint_frame(&mut session)) > 0,
            "the refusal sheet changes the Room frame"
        );
        assert!(
            gateway.reports.try_iter().all(|frame| frame.id != 3002),
            "a refused row posts no join"
        );
        let (ok_x, ok_y) = information_ok_centre();
        session.ingest_snapshot(&InputSnapshot::click_at(ok_x, ok_y));
        assert_eq!(
            session.game_mut().room_join_refusal(),
            None,
            "the one-OK sheet dismisses"
        );

        // `music_id == 0` is also absent from the catalog: exe searches
        // `0` unconditionally and refuses it with the same arm.
        let mut zero_music_room = room_row();
        zero_music_room.music_id = 0;
        zero_music_room.key_mode = 0;
        zero_music_room.min_level = 0;
        zero_music_room.max_level = 0;
        session.game_mut().set_rooms(vec![zero_music_room]);
        click_staged(&mut session, Screen::Room, "IDC_BUTTON_SROOM_EXBUTTON1");
        paint(&mut session);
        assert_eq!(
            session.screen(),
            Screen::Room,
            "music 0 refusal stays in Room"
        );
        assert_eq!(
            session.game_mut().room_join_refusal(),
            Some(RoomJoinRefusal::UnregisteredSong),
            "music_id 0 is unregistered too: exe has no music_id != 0 exemption"
        );
        assert!(
            gateway.reports.try_iter().all(|frame| frame.id != 3002),
            "music_id 0 refusal posts no 3002 join"
        );
        finish(session, gateway.server);
    }

    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport` ->
    /// `assemble_online_session` -> `boot_live_leg_with_art` ->
    /// `enter_room_by_clicks` -> `OnlineSession::ingest_snapshot` ->
    /// `ScreenGame::click_room_row` -> `OnlineSession::dispatch_room_press`
    /// -> C2S 3002 -> S2C 3003 (-5) -> `OnlineSession::poll_room_join` ->
    /// `ScreenGame::stage_join_answer_refusal` -> `paint_information_message`.
    /// Row stimulus is a real-catalog song with state byte 2: exe
    /// `FUN_00493a50` (ev
    /// `ev_bc30429fde2be57b9806a2aa35e4f04768f279997b5617ce4c8905976d3e2ef8`
    /// and `ev_92af29edd8615724d9797629142e7e4d7219fdf74459ae3b7cd4b52c6c3bf924`)
    /// refuses state byte 3 (`+0x04`) locally but has no local state-2
    /// playing arm, so a found song passes and posts 3002. Server answer
    /// `-5` in `FUN_0055cad0` (ev
    /// `ev_bc0481cf2e9bbac335ffabef07cf9fb348e53861214aa47136581d31953397cd`,
    /// `ev_5336dbe5254d48f17d33ad7ed0b4fa0789916c58000848416bc3de2d0fc881f3`)
    /// posts `FUN_00478c90(1,0,0x64d988,0)` — bytes at `0x64d988` (ev
    /// `ev_b6b0db9f53b84f18d7b031cffe693e592fede5f072fd675f819cb7eac2cd5dca`)
    /// are `게임이 진행 중 입니다.` — and `0xbbb` parent notice; stays in Room.
    /// Archives absent -> skip cleanly.
    /// WRONG TEST
    #[test]
    fn live_started_room_row_press_posts_3002_and_the_minus_five_sheet_stays_in_room() {
        if !archives_present() {
            println!("SKIP live_started_room_row_press_posts_3002_and_the_minus_five_sheet_stays_in_room: missing install-root interface archive");
            return;
        }
        let gateway = spawn_started_room_gateway();
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);

        let mut started = room_row();
        started.music_id = stage_real_song_catalog(&mut session);
        started.key_mode = 0;
        started.min_level = 0;
        started.max_level = 0;
        started.state_code = o2jam_net::RoomState::Playing as u8;
        session.game_mut().set_rooms(vec![started]);
        let rest = paint_frame(&mut session);
        click_staged(&mut session, Screen::Room, "IDC_BUTTON_SROOM_EXBUTTON1");
        paint(&mut session);
        gateway
            .answer_written
            .recv_timeout(Duration::from_secs(5))
            .expect("the started row posted 3002 and got the -5 answer");
        assert!(
            gateway
                .posted_opcodes
                .try_iter()
                .any(|id| id == Request::JoinWaiting.id()),
            "the started-room press posts 3002"
        );
        paint_until_in_progress_sheet(&mut session);

        let sheet_frame = paint_frame(&mut session);
        assert_eq!(session.screen(), Screen::Room, "the refusal stays in Room");
        assert_eq!(
            session.game_mut().room_join_refusal(),
            None,
            "no invented local started-room caption"
        );
        assert_eq!(
            session.game_mut().join_answer_refusal(),
            Some(JoinAnswerRefusal::GameInProgress),
            "the server owns the in-progress caption"
        );
        assert!(
            changed_pixels(&rest, &sheet_frame) > 0,
            "the in-progress sheet changes the Room frame"
        );

        let (ok_x, ok_y) = information_ok_centre();
        session.ingest_snapshot(&InputSnapshot::click_at(ok_x, ok_y));
        assert_eq!(
            session.game_mut().join_answer_refusal(),
            None,
            "OK dismisses the server sheet"
        );
        assert_eq!(session.screen(), Screen::Room, "still Room after OK");
        finish(session, gateway.server);
    }

    /// OPEN DEVIATION: native `IDC_TEXT_SROOM_DESC` well stands in for the
    /// web friend browser HWND and Escape-to-Channel is the client's
    /// ours-by-design back route (`#735`), not an exe Room-exit pin.
    /// Exe `FUN_00495a30` (VA `0x495a30`, file `0x95a30`, ev
    /// `ev_63374b969942716ef0c5c63d784d42685e4ff6d235ee2f8faf6781222760778b`)
    /// sends `WM_CLOSE` (`0x10`) to HWND `DAT_00791e68` and immediately
    /// calls `FUN_00495710` to rebuild the `CWebFriendCtrl` URL (`0x495710`
    /// gift suffix chosen by whether the `0x24`-stride vector at
    /// `0x76fc8c..90` is empty, not a bool parameter). Shell has no web
    /// bridge, so this leg only pins its native DESC stand-in close/reopen
    /// state and URL flag latch. next evidence step: pin the exe Room
    /// teardown caller of `0x495a30` and the `0x76fc8c` gift vector's
    /// producer and run a live rig Escape/back probe before claiming
    /// web-sheet lifecycle parity (#916). Archives absent -> skip cleanly.
    #[test]
    fn live_room_exit_closes_the_user_sheet_and_refreshes_gift_on_from_boot() {
        if !archives_present() {
            println!("SKIP live_room_exit_closes_the_user_sheet_and_refreshes_gift_on_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);

        let desc_rect = staged_room_rect(&mut session, "IDC_TEXT_SROOM_DESC");
        let rest = staged_rect_pixels(&mut session, desc_rect);
        session.game_mut().open_room_user_sheet(true);
        let mounted = staged_rect_pixels(&mut session, desc_rect);
        assert!(
            changed_pixels(&rest, &mounted) > 0,
            "the mounted user sheet changes the staged DESC well"
        );
        let mut keymap = Keymap::new();
        let _ = route_raw_key(&mut session, &mut keymap, KeyCode::Escape, None);
        assert_eq!(
            session.screen(),
            Screen::Room,
            "2021 alone keeps Room until the 2022 result 0"
        );
        paint_until_screen(&mut session, Screen::Channel);
        assert_eq!(session.screen(), Screen::Channel, "Room exit returns");
        assert!(
            !session.game_mut().room_user_sheet_open(),
            "the sheet is closed on teardown"
        );
        assert!(
            session.game_mut().room_user_sheet_url_gift_on(),
            "the URL state refreshes from the gift-on word"
        );
        // Re-enter the same resident row: the sheet must not come
        // back with the next room's panel (#948).
        session.ingest_snapshot(&InputSnapshot::click_at(524, 246));
        paint_until_screen(&mut session, Screen::Room);
        assert_eq!(
            staged_rect_pixels(&mut session, desc_rect),
            rest,
            "the DESC well is bare again after re-entry"
        );
        finish(session, gateway.server);
    }

    /// OPEN DEVIATION: `IDC_TEXT_SROOM_DESC` well ink is the native stand-in
    /// for the exe's web `CWebFriendCtrl` page (`gamefine_main.asp`), and
    /// `open_room_user_sheet(bool)` takes a gift boolean the exe derives
    /// from the count of a `0x24`-stride vector at `0x76fc8c..90` (`== 0`
    /// -> `&GiftOn=F`, else `&GiftOn=T`), with no production wire trigger
    /// calling the mount. The constructor and builder literals pinned by
    /// the helpers ARE verified against the exe: `FUN_0057f5f0` (`CWebFriendCtrl::vftable`,
    /// trailing flags `1, 0, 0` at dwords `0x407..0x409`, object `0x1028`;
    /// ev `ev_63374b969942716ef0c5c63d784d42685e4ff6d235ee2f8faf6781222760778b`),
    /// base buffer size `0x800` (`0x57dd20` zeroes dword offsets `7` and
    /// `0x207`, `0x81c - 0x1c = 0x800`; ev
    /// `ev_3c7000ddeb8562d0a8192225cd896ffcf51131687ea586866d0a227060eede37`),
    /// and builder `FUN_00495710` (`0x13500047`, margins `-7`/`+7`, URL
    /// prefix and `&GiftOn=F`/`T`; VA `0x495710`, file `0x95710`, ev
    /// `ev_b62e2c0bd60eb1f26551babcc1bd555d6c574f70a13eacb2eeceec6a471ac059`
    /// and `ev_63374b969942716ef0c5c63d784d42685e4ff6d235ee2f8faf6781222760778b`).
    /// next evidence step: capture `gamefine_main.asp` with and without
    /// gift items and pin the producer of the `0x76fc8c` vector plus the
    /// page-report trigger that opens/closes the sheet in live Room
    /// before replacing the DESC well stand-in (#916). Archives absent -> skip.
    #[test]
    fn tier3_live_room_friend_sheet_carries_the_exe_trailing_flags() {
        if !archives_present() {
            println!("SKIP tier3_live_room_friend_sheet_carries_the_exe_trailing_flags: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);

        let desc_rect = staged_room_rect(&mut session, "IDC_TEXT_SROOM_DESC");
        let no_source = staged_rect_pixels(&mut session, desc_rect);
        assert_eq!(
            no_source,
            staged_rect_pixels(&mut session, desc_rect),
            "with no web source the DESC well paints no friend rows"
        );
        assert!(session.game_mut().room_user_sheet().is_empty());
        assert_eq!(session.game_mut().room_friend_host(), None);

        session.game_mut().open_room_user_sheet(true);
        let host = session
            .game_mut()
            .room_friend_host()
            .expect("the sheet mounts a native friend host");
        assert_exe_friend_constructor_words(host);
        assert_exe_room_builder_shape(host.construction());
        assert!(session.game_mut().room_user_sheet_open());
        assert!(session.game_mut().room_user_sheet_gift_on());

        let mounted = staged_rect_pixels(&mut session, desc_rect);
        assert!(
            changed_pixels(&no_source, &mounted) > 0,
            "the mounted sheet inks the staged DESC well"
        );

        session.game_mut().close_room_user_sheet();
        assert_eq!(session.game_mut().room_friend_host(), None);
        assert!(session.game_mut().room_user_sheet_url_gift_on());
        assert_eq!(
            staged_rect_pixels(&mut session, desc_rect),
            no_source,
            "closing restores the no-source well"
        );
        finish(session, gateway.server);
    }

    /// Socket gateway answering boot and then injecting queued frames.
    fn spawn_whisper_answer_gateway() -> (u16, mpsc::Sender<Vec<u8>>, JoinHandle<()>) {
        let (send, receive) = mpsc::channel::<Vec<u8>>();
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            answer_boot_exchange(&mut stream);
            while let Ok(frame) = receive.recv() {
                stream.write_all(&frame).unwrap();
            }
        });
        (port, send, server)
    }

    fn paint_until_2018(
        session: &mut crate::session::OnlineSession,
        mut ready: impl FnMut(&mut crate::session::OnlineSession) -> bool,
        label: &str,
    ) {
        for _ in 0..MAX_SCREEN_PAINTS * 4 {
            std::thread::yield_now();
            paint(session);
            if ready(session) {
                return;
            }
        }
        assert!(ready(session), "{label}");
    }

    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `assemble_online_session` -> `boot_live_leg_with_art` ->
    /// `enter_room_by_clicks` -> `OnlineSession::paint` ->
    /// `OnlineSession::poll_wire_at` -> `OnlineSession::poll_lobby_chat`
    /// -> `OnlineSession::drain_lobby_chat` -> `OnlineSession::apply_lobby_frame`
    /// -> `OnlineSession::apply_whisper_answer` -> `paint_room_chat_from_top_with_caret`.
    /// Exe `FUN_0055c190` (VA `0x55c190`, file `0x15c190`, ev
    /// `ev_4abe96c99ad41dde2de8e524bed38c46f40c9759baf43149573ce44cd987b161`,
    /// assembly `ev_4c6941976e0ed2a18f88f3ba8b175b67f7b0106b8e1c988885c176be9e24a3a5`):
    /// invalid 0 reads two strings (first recipient buffer at `EBP-0x220`
    /// unused in the format; second content buffer at `EBP-0x208` used),
    /// builds `wsprintfA("[%12s] << %s", FUN_00457600(0), content)`
    /// (`FUN_00457600(0)` name at cursor of the `0x10c`-stride vector on
    /// `0x768590` per `ev_bc30429fde2be57b9806a2aa35e4f04768f279997b5617ce4c8905976d3e2ef8`)
    /// and posts `(str, 0x7e2, u16 [0x7795f4])` -> consumer `0x48f090`
    /// (`ev_bc0481cf2e9bbac335ffabef07cf9fb348e53861214aa47136581d31953397cd`)
    /// inks `0x7e2` with `0xffc800` COLORREF (`0,200,255` XRGB). Nonzero
    /// result formats `0x64d8e0` `'%s님에게 메시지를 보내지 못했습니다.'`
    /// (ev `ev_e74e0a0a3d6af52f5fe1cc510789ee7b73583a011634f4a613b4cf9deae2bf06`)
    /// and posts `(str, 0, 0)` -> `0x48f090` `low==0, high==0` arm paints
    /// with `0x129fc9` system ink. Both branches append a visible line;
    /// the first string is not placed after `<<`. Archives absent -> skip.
    /// WRONG CODE
    #[test]
    fn live_room_2018_answer_keeps_the_delivery_verdict_from_boot() {
        if !archives_present() {
            println!("SKIP live_room_2018_answer_keeps_the_delivery_verdict_from_boot: missing install-root interface archive");
            return;
        }
        let (port, send, server) = spawn_whisper_answer_gateway();
        let mut session = boot_live_leg_with_art(port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let list_rect = staged_room_rect(&mut session, "IDC_LIST_SROOM_CHAT");

        send.send(
            SendWhisperResponse {
                invalid: false,
                recipient: "peer".to_owned(),
                content: Some("psst".to_owned()),
            }
            .encode(),
        )
        .unwrap();
        paint_until_2018(
            &mut session,
            |session| {
                session
                    .game_mut()
                    .room_chat()
                    .iter()
                    .any(|row| !row.system_line)
            },
            "delivery 2018 reached Room chat history",
        );
        let echo_line = {
            let rows = session.game_mut().room_chat();
            let wire: Vec<_> = rows.iter().filter(|row| !row.system_line).collect();
            assert_eq!(wire.len(), 1, "one delivery answer stages one line");
            channel_chat_row_text(wire[0])
        };
        assert!(
            echo_line.ends_with("] << psst") && !echo_line.contains("peer: psst"),
            "exe delivery row is '[%12s] << %s' with content after <<, got {echo_line:?}"
        );
        let delivery_pixels = staged_rect_pixels(&mut session, list_rect);
        assert!(
            has_ink_near(&delivery_pixels, pack_xrgb(0x00, 0xC8, 0xFF)),
            "0x48f090 paints tag 0x7e2 with COLORREF 0xffc800 (XRGB 0,200,255)"
        );

        let len_before_refusal = session.game_mut().room_chat().len();
        let list_before_refusal = staged_rect_pixels(&mut session, list_rect);
        send.send(
            SendWhisperResponse {
                invalid: true,
                recipient: "peer".to_owned(),
                content: None,
            }
            .encode(),
        )
        .unwrap();
        paint_until_2018(
            &mut session,
            |session| session.game_mut().room_chat().len() > len_before_refusal,
            "refusal 2018 appends one line",
        );
        let list_after_refusal = staged_rect_pixels(&mut session, list_rect);
        let refusal_line = session
            .game_mut()
            .room_chat()
            .last()
            .map(channel_chat_row_text)
            .expect("refusal row present after length check");
        assert_eq!(
            refusal_line, "peer님에게 메시지를 보내지 못했습니다.",
            "refusal 2018 posts the 0x64d8e0 formatted caption"
        );
        assert!(
            list_before_refusal
                .iter()
                .zip(&list_after_refusal)
                .any(|(a, b)| a != b),
            "refusal 2018 inks its caption in system ink rather than painting nothing"
        );
        drop(send);
        finish(session, server);
    }
}
