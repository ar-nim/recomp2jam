//! One live-input leg per player-visible behavior family (#739).
//!
//! The scripted gateway guards in `session.rs` call `menu_key` and the
//! loading gate directly: fast and broad, but blind to the input
//! mapping that broke live BACK (#734). These legs start at the real
//! `connect` boot entry and drive the shell through pointer snapshots
//! only. They skip cleanly when the installed archives are absent —
//! CI has no game data (#0a3ba).

#[cfg(test)]
mod live_input_leg_tests {
    use crate::live_leg_support::*;
    use std::cell::RefCell;

    use std::collections::{HashMap, HashSet};
    use std::io::Write;
    use std::net::TcpStream;
    use std::rc::Rc;
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
    use std::sync::Mutex;

    use std::time::{Duration, Instant};

    use o2jam_audio::{AudioBackend, NullBackend, PcmSamples};
    use o2jam_file::data_root::install_root as data_install_root;
    use o2jam_net::frame::encode_frame;
    use o2jam_net::shop::EnterShop;
    use o2jam_net::testing::{fake_gateway, read_frame};
    use o2jam_net::{
        AuthResponse, ChannelList, ChannelLoginResponse, EmptyMessage, Frame, JoinRoom,
        JoinRoomResponse, Request, RoomList, WireMessage,
    };
    use o2jam_render::{expand_rgb555, pack_xrgb, Rect, NATIVE_HEIGHT, NATIVE_WIDTH};
    use o2jam_shell::screens::game::{ChatSendMode, PlanetModal, RoomListFilter, ScreenGame};
    use o2jam_shell::screens::messenger::{
        MessengerHost, NativeEventPage, EXE_SCENE_ROOM, PLAYING_QA_UI_EVENT,
    };
    use o2jam_shell::screens::paint::{dialog_origin, MUSIC_SHOP_NOTICE_TONE};

    use o2jam_shell::screens::side::{
        music_shop_action_at, music_shop_tiled_rect, MusicShopAction, MusicShopGenreFilter,
        MyRoomLowerTab, MyRoomNotice, MyRoomPanel, ShopPanel, SideScreen, MSHOP_CART_BUY_CODE,
        MSHOP_CASH_FILLUP_CODE, MSHOP_EXIT_CODE, MSHOP_EX_FIRST_CODE,
        MSHOP_GENRE_FILTER_FIRST_CODE, MSHOP_MSALL_LEFT_CODE, MSHOP_PAGE_CUR_ONES_CODE,
        MSHOP_SEARCH_CODE, MSHOP_TITLE_SORT_CODE, MYROOM_GOSHOP_CODE, OPTION_GAME_KEYSET,
        OPTION_KEY_3KEY_FIRST, OPTION_KEY_3KEY_MODE, OPTION_KEY_7KEY_MODE, OPTION_KEY_LANE_FIRST,
        OPTION_KEY_SOUNDSET, OPTION_KEY_TEST, OPTION_SOUND_GAMESET, QUIT_CANCEL_CODE, QUIT_OK_CODE,
        SHOP_BAGSORT_CODE, SHOP_BUYITEM_CODE, SHOP_CART_CHECKGEM_CODE, SHOP_CART_CHECKMONEY_CODE,
        SHOP_CART_ITEMNAME_CODE, SHOP_CART_PAGE_CUR_ONES_CODE, SHOP_CART_PAGE_TOT_ONES_CODE,
        SHOP_CART_PRICE_CODE, SHOP_CART_RIGHT_CODE, SHOP_CART_TOGGLE_FIRST_CODE,
        SHOP_CATEGORY_FIRST_CODE, SHOP_CHILD_ORIGIN_Y, SHOP_EXTMENU_FIRST_CODE,
        SHOP_EXTMENU_ON_CODE, SHOP_GEMMONEY_CODE, SHOP_GOMYROOM_CODE, SHOP_ITEMBUY_FIRST_CODE,
        SHOP_ITEMGEM_FIRST_CODE, SHOP_ITEMNAME_FIRST_CODE, SHOP_SCROLL_LEFT_CODE,
        SHOP_SCROLL_RIGHT_CODE, SHOP_SET_PRICE_CODE, SHOP_SUBMENU_FIRST_CODE,
    };
    use o2jam_shell::staging::{read_install_archives, stage_state, Dialog, StageContext, State};

    use o2jam_shell::{load_archive_sprite, GameLoop, InputEdge, InputSnapshot, Keymap, Screen};
    use winit::keyboard::KeyCode;

    use crate::{install_root, session::OnlineSession};
    use o2jam_shell::screens::side::PlanetOptionTab;

    /// `S2C 4011` success body from the RETRY tap
    /// (`~/scratch/result-wiring-notes/tap.log`, 15:19:12: whole frame
    /// `0c 00 ab 0f 00 00 00 00 00 00 00 00`). Both Result legs use
    /// that captured body instead of an invented start answer.
    const CAPTURED_START_ANSWER_BODY: [u8; 8] = [0; 8];

    /// Boot-leg gateway that answers START 4010 with the captured
    /// success body and deliberately never answers a Result BACK 4021
    /// (#1185). The live tap showed the same shape: the entry 4022 at
    /// song end, then no answer to the BACK click 109 s later.
    fn spawn_result_start_only_gateway(joined: o2jam_net::JoinedRoom) -> LiveLegGateway {
        let (reported, reports) = mpsc::channel();
        let (join_written_tx, join_answer_written) = mpsc::channel();
        let (port, server) = fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            stream
                .write_all(
                    &AuthResponse {
                        result_code: 0,
                        tail: vec![],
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
                if frame.id == Request::StartGame.id() {
                    stream
                        .write_all(&encode_frame(4011, &CAPTURED_START_ANSWER_BODY))
                        .unwrap();
                }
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
                    join_written_tx.send(()).unwrap();
                }
                reported.send(frame).unwrap();
            }
        });
        LiveLegGateway {
            port,
            reports,
            join_answer_written,
            server,
        }
    }

    /// Boot through the same pointer snapshots as the other live legs,
    /// then finish a chart with twenty Easy misses so the life bar
    /// empties before the first Result paint. No frame is scripted on
    /// the arms under test: only START 4010 gets its captured answer.
    fn walk_to_all_miss_result(gateway: &LiveLegGateway) -> OnlineSession {
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        session
            .game_mut()
            .with_audio(Box::new(o2jam_audio::NullBackend::new()), HashMap::new());
        session
            .game_mut()
            .set_selected_music(o2jam_net::play::SetRoomMusic {
                music_id: 757,
                difficulty: 0,
                speed: 1,
            });
        session
            .game_mut()
            .set_loading_status(o2jam_shell::screens::paint::LoadingStatus {
                progress: 1.0,
                title: "First".to_owned(),
                artist: "Band".to_owned(),
            });
        session.menu_key(o2jam_shell::MenuKey::Confirm, true);
        paint_until_screen(&mut session, Screen::Loading);
        session.menu_key(o2jam_shell::MenuKey::Confirm, true);
        assert_eq!(session.screen(), Screen::Playing, "the loaded gate opened");
        let missed_chart: Vec<(u8, u64, u32)> =
            (0..20).map(|index| (0, 1000 + index * 1000, 7)).collect();
        session.game_mut().load_chart(missed_chart);
        session.game_mut().strike_at(6, 1_000_000);
        let width = usize::try_from(NATIVE_WIDTH).unwrap();
        let height = usize::try_from(NATIVE_HEIGHT).unwrap();
        session.game_mut().paint_at(
            &mut o2jam_render::Frame {
                buf: &mut vec![0u32; width * height],
                w: width,
                h: height,
            },
            1_000_000,
        );
        assert_eq!(session.screen(), Screen::Result, "all notes missed");
        paint(&mut session);
        let _ = observed(&gateway.reports);
        session
    }

    /// #1184 tier-3 live-input leg. Live chain:
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `assemble_online_session` -> `GameLoop::ingest_snapshot`
    /// (splash, emblem, room row, join, START, RETRY) ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_result_button`
    /// -> `ScreenGame::restart_result_song` -> `Screen::Waiting` ->
    /// `OnlineSession::poll_start_at` -> captured `S2C 4011` ->
    /// `Screen::Loading` -> `Screen::Playing`. The gateway never scripts
    /// a result frame. Archives absent -> skip cleanly (CI has no data).
    #[test]
    fn live_result_retry_reaches_playing_from_boot() {
        if !archives_present() {
            println!("SKIP live_result_retry_reaches_playing_from_boot: missing install-root interface archive");
            return;
        }
        // A SOLO room: the exe's RETRY presence gate (FUN_004c2cf0, file
        // `0xc2cf0`) runs only under the battle flag (DAT_0077cd30, team
        // play), so a solo master's RETRY always sends 0xfaa. The peer is
        // ready because START needs it (FUN_004b5560). The team-play refusal
        // has its own guards (`battle_retry_with_a_ready_sibling_posts_the_
        // exe_notice`, `solo_retry_with_a_present_sibling_still_sends_the_
        // start`).
        let gateway = spawn_result_start_only_gateway(joined_room(0, true));
        let mut session = walk_to_all_miss_result(&gateway);
        let before = paint_frame(&mut session);

        let (x, y) = staged_code_centre(&mut session, Screen::Result, 0x1720_2006);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(session.screen(), Screen::Waiting, "RETRY re-enters Waiting");
        paint_until_screen(&mut session, Screen::Loading);
        session.menu_key(o2jam_shell::MenuKey::Confirm, true);
        assert_eq!(
            session.screen(),
            Screen::Playing,
            "the restart opened Playing"
        );
        assert!(
            session.game_mut().life() > 0,
            "the restarted song must not inherit the dead life bar"
        );
        let after = paint_frame(&mut session);
        assert_eq!(
            session.screen(),
            Screen::Playing,
            "the song stays in Playing"
        );
        assert_ne!(before, after, "the restart changed the painted scene");
        let starts: Vec<Vec<u8>> = (0..1)
            .map(|_| wait_for_opcode(&gateway.reports, Request::StartGame.id()))
            .collect();
        assert!(
            starts.iter().all(Vec::is_empty),
            "the RETRY 4010 body stays empty"
        );
        finish(session, gateway.server);
    }

    /// #1185 tier-3 live-input leg. Live chain:
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `assemble_online_session` -> `GameLoop::ingest_snapshot` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_result_button`
    /// (staged rect 5) -> `pending_result_back` ->
    /// `OnlineSession::flush_result_wire` -> `C2S 4021` -> next wire poll
    /// settles `Screen::Waiting`. The gateway never answers 4022, as the
    /// live tap did. Archives absent -> skip cleanly (CI has no data).
    #[test]
    fn live_result_back_settles_in_waiting_without_an_answer_from_boot() {
        if !archives_present() {
            println!("SKIP live_result_back_settles_in_waiting_without_an_answer_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_result_start_only_gateway(joined_room(0, true));
        let mut session = walk_to_all_miss_result(&gateway);
        let before = paint_frame(&mut session);

        let (x, y) = staged_code_centre(&mut session, Screen::Result, 0x1720_0005);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.screen(),
            Screen::Result,
            "BACK posts before settling"
        );
        paint(&mut session);
        paint(&mut session);
        assert_eq!(
            session.screen(),
            Screen::Waiting,
            "BACK settles without a second 4022"
        );
        let exits: Vec<Vec<u8>> = (0..1)
            .map(|_| wait_for_opcode(&gateway.reports, Request::ExitPlaying.id()))
            .collect();
        assert!(
            exits.iter().all(Vec::is_empty),
            "the clicked 4021 body stays empty"
        );
        let after = paint_frame(&mut session);
        assert_ne!(before, after, "the settled screen changed the picture");
        finish(session, gateway.server);
    }

    /// #294 T3 live-input leg: the settled Result BACK click must wait
    /// for the scripted 4022 before Waiting installs, with the staged
    /// OPI pane in place (#294 T4). The click goes through the same
    /// pointer snapshot a window queues, and the wire is recorded by
    /// the gateway rather than asserted at a seam.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot
    ///   (splash, emblem, room row, join, BACK) ->
    ///   OnlineSession::ingest_snapshot -> ScreenGame::click_result_button
    ///   -> pending_result_back -> OnlineSession::flush_result_wire ->
    ///   C2S 4021 -> scripted S2C 4022 -> Screen::Waiting.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_click_result_back_sends_4021_and_installs_waiting_from_boot() {
        if !archives_present() {
            println!("SKIP live_click_result_back_sends_4021_and_installs_waiting_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_result_back_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        // The host's chart fetch is not on this gateway; arm the
        // Loading gate the way `fetch_and_stage_chart` does so the
        // walk can reach the Result click under test.
        session
            .game_mut()
            .with_audio(Box::new(o2jam_audio::NullBackend::new()), HashMap::new());
        session
            .game_mut()
            .set_selected_music(o2jam_net::play::SetRoomMusic {
                music_id: 757,
                difficulty: 1,
                speed: 1,
            });
        session
            .game_mut()
            .set_loading_status(o2jam_shell::screens::paint::LoadingStatus {
                progress: 1.0,
                title: "First".to_owned(),
                artist: "Band".to_owned(),
            });

        session.menu_key(o2jam_shell::MenuKey::Confirm, true);
        paint_until_screen(&mut session, Screen::Loading);
        session.menu_key(o2jam_shell::MenuKey::Confirm, true);
        assert_eq!(session.screen(), Screen::Playing, "the loaded gate opened");
        session.game_mut().load_chart(vec![(0, 1000, 7)]);
        session.game_mut().strike_at(0, 1000);
        let width = usize::try_from(NATIVE_WIDTH).unwrap();
        let height = usize::try_from(NATIVE_HEIGHT).unwrap();
        session.game_mut().paint_at(
            &mut o2jam_render::Frame {
                buf: &mut vec![0u32; width * height],
                w: width,
                h: height,
            },
            1_000_000,
        );
        assert_eq!(session.screen(), Screen::Result);
        assert!(
            session
                .game_mut()
                .scene_placements(Screen::Result)
                .iter()
                .any(|placed| placed.code == 0x1750_0004),
            "the staged OPI result pane is live"
        );
        paint(&mut session);
        let _ = observed(&gateway.reports);
        let before = paint_frame(&mut session);

        let (x, y) = staged_code_centre(&mut session, Screen::Result, 0x1720_0005);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(session.screen(), Screen::Result, "BACK waits for 4022");
        paint(&mut session);
        let exit = wait_for_opcode(&gateway.reports, Request::ExitPlaying.id());
        assert!(exit.is_empty(), "the BACK 4021 body stays empty");
        paint_until_screen(&mut session, Screen::Waiting);
        let after = paint_frame(&mut session);
        assert_ne!(before, after, "the answer changed the painted scene");
        finish(session, gateway.server);
    }

    /// Messenger tier-1 leg (ticket #859): the Room board's pinned
    /// MESSENGER press mounts the same one-OK server-unavailable sheet
    /// the exe paints in wave-2 pack `w2-messenger-exe` (frame
    /// `0ac774e9…`, mean delta 11.88 from the Room board; Rust frame
    /// `29649476…` was inert). The click goes through the same pointer
    /// snapshot a window queues; no wire is invented.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot (splash Menu edge)
    ///   -> Screen::Planet -> staged emblem click -> Screen::Channel
    ///   -> staged room-row click -> Screen::Room
    ///   -> GameLoop::ingest_snapshot -> ScreenGame::click_room_row
    ///   -> ScreenGame::click_room_control -> ScreenGame::room_control_at
    ///   -> RoomControlAction::MessengerLiveness -> ScreenGame::post_myroom_notice
    ///   -> ScreenGame::paint_room -> paint_information_message.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_room_messenger_press_mounts_the_one_ok_liveness_sheet_from_boot() {
        if !archives_present() {
            println!("SKIP live_room_messenger_press_mounts_the_one_ok_liveness_sheet_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let before = paint_frame(&mut session);

        let code = MessengerHost::Room.control_code();
        let (x, y) = staged_code_centre(&mut session, Screen::Room, code);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        paint(&mut session);

        assert_eq!(session.screen(), Screen::Room, "the sheet overlays Room");
        assert_eq!(session.game_mut().side(), None, "no side screen opens");
        assert!(
            session.game_mut().room_control_noop().is_none(),
            "the pinned Room MESSENGER press must not be a labeled no-op"
        );
        assert!(
            session.game_mut().messenger_liveness_open(),
            "the Room press must mount the one-OK liveness sheet"
        );
        assert_eq!(
            session.game_mut().myroom_notice(),
            Some(&MyRoomNotice::MessengerUnavailable),
            "the sheet carries the pinned server-unavailable copy"
        );
        let after = paint_frame(&mut session);
        let changed_pixels = before
            .iter()
            .zip(&after)
            .filter(|(before, after)| before != after)
            .count();
        assert!(
            changed_pixels > 0,
            "the mounted sheet must change the Room board pixels"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a liveness sheet invents no Messenger wire: {:?}",
            observed(&gateway.reports)
        );

        let (ok_x, ok_y) = information_ok_centre();
        session.ingest_snapshot(&InputSnapshot::click_at(ok_x, ok_y));
        paint(&mut session);
        assert!(
            !session.game_mut().messenger_liveness_open(),
            "OK clears the mounted sheet"
        );
        assert_eq!(session.screen(), Screen::Room, "OK keeps the Room board");
        finish(session, gateway.server);
    }

    /// #1116 Tier 3. seam: no winit event sends the exe's `WM_APP+0x32`
    /// / `0x14` message, so the extracted `ScreenGame` arm is the whole
    /// Q&A open path. The leg still boots, walks to Playing and opens
    /// the sheet there, so a boot regression cannot hide behind the
    /// seam. Web content stays blank by owner decision (#948).
    /// CONFLICT: the pin names scene 2, the story calls that shift
    /// Playing; the exe pin wins and the contradiction stays OPEN.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_qa_sheet_opens_with_the_exe_x_and_width_deltas_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_qa_sheet_opens_with_the_exe_x_and_width_deltas_from_boot: missing install-root interface archive");
            return;
        }
        // The result-back gateway is reused for its 4011 START answer;
        // without it the Waiting confirm never reaches Loading.
        let gateway = spawn_result_back_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        session
            .game_mut()
            .with_audio(Box::new(o2jam_audio::NullBackend::new()), HashMap::new());
        session
            .game_mut()
            .set_selected_music(o2jam_net::play::SetRoomMusic {
                music_id: 757,
                difficulty: 1,
                speed: 1,
            });
        session
            .game_mut()
            .set_loading_status(o2jam_shell::screens::paint::LoadingStatus {
                progress: 1.0,
                title: "First".to_owned(),
                artist: "Band".to_owned(),
            });

        session.menu_key(o2jam_shell::MenuKey::Confirm, true);
        paint_until_screen(&mut session, Screen::Loading);
        session.menu_key(o2jam_shell::MenuKey::Confirm, true);
        assert_eq!(session.screen(), Screen::Playing, "the gate opened Playing");

        // The expected value is read from the exe pin, not from the
        // production constant. See `docs/pins/input-msg.md` for
        // `0x45f480` / file `0x5f480` and the `0x45f190` opener.
        const EXE_QA_RECT_SHIFT_PX: i32 = 50;

        let rect = session
            .game_mut()
            .stage_native_web_ui_event(PLAYING_QA_UI_EVENT, EXE_SCENE_ROOM)
            .expect("0x14 opens the in-game Q&A sheet");
        assert_eq!(
            rect.qa_rect_shift, EXE_QA_RECT_SHIFT_PX,
            "exe shifts the Q&A rect by 50 in scene 2 (0x45f480 / file 0x5f480; callee VA 0x45f190; ev_286dc423cbdb57485c95d5c32cbc843bcf47a138f12fb237887289b873c54b98)"
        );
        assert_eq!(
            (rect.qa_rect_delta.x, rect.qa_rect_delta.width),
            (EXE_QA_RECT_SHIFT_PX, EXE_QA_RECT_SHIFT_PX),
            "the exe adds 0x32 to both x and width in scene 2 (FUN_0045f190; ev_c814a4e9ecedbd8b8dceff29ae3db67f62a974862dafca5430c3864a02270411)"
        );
        assert_eq!(
            session.game_mut().native_event_page(),
            Some(NativeEventPage::InGameQa),
            "the blank 1:1 Q&A stand-in is staged"
        );
        finish(session, gateway.server);
    }

    /// Family 1 — scene BACK/exits (#734 class). The complete leg:
    /// boot -> splash -> emblem -> channel row -> room row -> Waiting,
    /// then the staged BACK click posts the pinned leave.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> connect::connect_and_login_with_transport
    ///   -> stage_channel_list_after_relay_gate -> assemble_online_session
    ///   -> GameLoop::ingest_snapshot -> OnlineSession::dispatch_pointer_edge(RoomRow)
    ///   -> poll_room_join (3002/3003) -> echo_entry(Press) -> Waiting
    ///   -> GameLoop::ingest_snapshot -> ScreenGame::click_waiting_button
    ///   -> ScreenGame::queue_waiting_exit -> OnlineSession::poll_wire
    ///   -> flush_waiting_exit -> send_waiting_leave -> ExitWaiting 3005.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_click_waiting_back_sends_the_room_leave_from_boot() {
        if !archives_present() {
            println!("SKIP live_click_waiting_back_sends_the_room_leave_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        let before = observed(&gateway.reports);
        assert_eq!(
            before.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![Request::JoinWaiting.id()],
            "the join click posted 3002 and nothing else"
        );

        click_staged(&mut session, Screen::Waiting, "IDC_BUTTON_SWAIT_BACK");
        assert_eq!(
            session.screen(),
            Screen::Room,
            "BACK left Waiting on the click"
        );
        paint(&mut session);

        let leave_body = wait_for_opcode(&gateway.reports, Request::ExitWaiting.id());
        assert_eq!(
            leave_body,
            vec![0, 0],
            "the clicked BACK sent the pinned 3005 Normal-exit body"
        );
        let extra_leaves = observed(&gateway.reports)
            .iter()
            .filter(|(id, _)| *id == Request::ExitWaiting.id())
            .count();
        assert_eq!(extra_leaves, 0, "one BACK click posts one leave");
        finish(session, gateway.server);
    }

    /// Rejoin after an exit. A resident-room heuristic must not treat
    /// the row as still joined once 3005 has cleared the seat: the
    /// second identical click is a new join and must post 3002 again.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot (first room-row click)
    ///   -> OnlineSession::dispatch_pointer_edge(RoomRow) -> begin_room_join
    ///   -> poll_room_join (3002/3003) -> echo_entry(Press) -> Waiting
    ///   -> GameLoop::ingest_snapshot (BACK click) -> ScreenGame::queue_waiting_exit
    ///   -> OnlineSession::flush_waiting_exit -> send_waiting_leave (3005)
    ///   -> GameLoop::ingest_snapshot (second room-row click)
    ///   -> dispatch_pointer_edge(RoomRow) -> begin_room_join -> 3002.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_click_rejoin_after_back_sends_a_second_join_from_boot() {
        if !archives_present() {
            println!("SKIP live_click_rejoin_after_back_sends_a_second_join_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);

        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        let first = JoinRoom::decode_body(&wait_for_opcode(
            &gateway.reports,
            Request::JoinWaiting.id(),
        ))
        .expect("first join body decodes");
        assert_eq!(first.number, 3, "the first click joined the listed row");

        click_staged(&mut session, Screen::Waiting, "IDC_BUTTON_SWAIT_BACK");
        assert_eq!(session.screen(), Screen::Room, "BACK left Waiting");
        paint(&mut session);
        wait_for_opcode(&gateway.reports, Request::ExitWaiting.id());

        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        let second = JoinRoom::decode_body(&wait_for_opcode(
            &gateway.reports,
            Request::JoinWaiting.id(),
        ))
        .expect("rejoin body decodes");
        assert_eq!(
            second.number, first.number,
            "the rejoin joined the same row"
        );
        assert_eq!(
            second.password, first.password,
            "the rejoin kept the row password"
        );
        assert_eq!(
            session.screen(),
            Screen::Waiting,
            "the rejoin entered Waiting"
        );
        finish(session, gateway.server);
    }

    /// Family 2 — dialog OK/dismiss. The relay-down sheet owns the
    /// board until its staged OK plate is clicked; the same pointer
    /// path then reaches the channel row it was holding.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> connect::connect_and_login_with_transport
    ///   -> stage_channel_list_after_relay_gate (holds the 1003 rows)
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot (emblem click)
    ///   -> ScreenGame::click_planet -> enter_screen(Channel)
    ///   -> ScreenGame::open_relay_down_dialog -> GameLoop::ingest_snapshot (OK click)
    ///   -> ScreenGame::click_dispatch -> click_planet_modal
    ///   -> ScreenGame::dismiss_relay_down_dialog -> set_channels (rows released).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_click_dialog_ok_releases_the_held_channel_rows() {
        if !archives_present() {
            println!("SKIP live_click_dialog_ok_releases_the_held_channel_rows: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, true);
        dismiss_splash(&mut session);

        session.ingest_snapshot(&InputSnapshot::click_at(136, 88));
        assert_eq!(session.screen(), Screen::Channel);
        assert_eq!(
            session.game_mut().planet_modal(),
            Some(o2jam_shell::screens::game::PlanetModal::RelayDown)
        );
        assert!(
            session.game_mut().channel_rows().is_empty(),
            "the sheet holds the rows"
        );

        let ok = information_ok_centre();
        session.ingest_snapshot(&InputSnapshot::click_at(ok.0, ok.1));
        assert_eq!(
            session.game_mut().planet_modal(),
            None,
            "the clicked OK dismissed the sheet"
        );
        assert_eq!(
            session.game_mut().channel_rows(),
            [channel_row()],
            "OK released the wire rows"
        );

        session.ingest_snapshot(&InputSnapshot::click_at(524, 246));
        paint_until_screen(&mut session, Screen::Room);
        finish(session, gateway.server);
    }

    /// Family 3 — Waiting lifecycle. The join is itself a room-row
    /// click; READY/START and BACK then ride the staged button rects.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot (room-row click)
    ///   -> OnlineSession::dispatch_pointer_edge(RoomRow) -> set_pending_room_join
    ///   -> begin_room_join -> poll_room_join (3002/3003)
    ///   -> echo_entry(Press) -> Waiting -> GameLoop::ingest_snapshot (READY/START click)
    ///   -> OnlineSession::dispatch_pointer_edge(WaitingConfirm) -> confirm_waiting
    ///   -> Ready 4008 / StartGame 4010 -> GameLoop::ingest_snapshot (BACK click)
    ///   -> ScreenGame::click_waiting_button -> queue_waiting_exit -> poll_wire
    ///   -> flush_waiting_exit -> ExitWaiting 3005.
    /// Archives absent -> skip cleanly (CI has no game data).
    fn waiting_lifecycle_by_clicks(
        test_name: &str,
        member_id: u8,
        peer_ready: bool,
        confirm_id: &str,
        expect_id: u16,
    ) {
        if !archives_present() {
            println!("SKIP {test_name}: missing install-root interface archive");
            return;
        }
        let joined = joined_room(member_id, peer_ready);
        let gateway = spawn_live_leg_gateway(joined);
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        let before = observed(&gateway.reports);
        assert_eq!(
            before.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![Request::JoinWaiting.id()],
            "the lifecycle leg joined through the room-row click"
        );

        click_staged(&mut session, Screen::Waiting, confirm_id);
        paint(&mut session);
        wait_for_opcode(&gateway.reports, expect_id);
        assert_eq!(
            session.screen(),
            Screen::Waiting,
            "confirm stays in Waiting"
        );

        click_staged(&mut session, Screen::Waiting, "IDC_BUTTON_SWAIT_BACK");
        paint(&mut session);
        wait_for_opcode(&gateway.reports, Request::ExitWaiting.id());
        let extra_leaves = observed(&gateway.reports)
            .iter()
            .filter(|(id, _)| *id == Request::ExitWaiting.id())
            .count();
        assert_eq!(extra_leaves, 0, "one BACK click posts one leave");
        assert_eq!(session.screen(), Screen::Room, "BACK returns to Room");
        finish(session, gateway.server);
    }

    #[test]
    fn live_click_guest_ready_then_back_from_boot() {
        waiting_lifecycle_by_clicks(
            stringify!(live_click_guest_ready_then_back_from_boot),
            1,
            true,
            "IDC_BUTTON_SWAIT_READY",
            Request::Ready.id(),
        );
    }

    #[test]
    fn live_click_master_start_then_back_from_boot() {
        waiting_lifecycle_by_clicks(
            stringify!(live_click_master_start_then_back_from_boot),
            0,
            true,
            "IDC_BUTTON_SWAIT_START",
            Request::StartGame.id(),
        );
    }

    /// One staged top tab and the exe aim that lands inside its
    /// `State_Room.bnd` rect. The rect ordinal is `(code & 0xFFF) - 1`
    /// (owner rule `0c6c3`); the guard checks the staged rect, never a
    /// literal painted geometry.
    struct RoomTopTab {
        code: u32,
        id: &'static str,
        aim: (i32, i32),
        side: SideScreen,
        enters_shop: bool,
    }

    /// Every Room top tab sends `EnterShop` 5006 on entry. The older
    /// story 313 packs had no tap, so their silence could not disprove
    /// the wire; wave 2's `w2-tab-exe-firststep` tap pins it (see #855).
    fn room_top_tabs() -> [RoomTopTab; 4] {
        [
            RoomTopTab {
                code: 0x1320_0037,
                id: "IDC_BUTTON_SROOM_MUSICSHOP",
                aim: (350, 16),
                side: SideScreen::MusicShop,
                enters_shop: true,
            },
            RoomTopTab {
                code: 0x1320_0008,
                id: "IDC_BUTTON_SROOM_ITEMSHOP",
                aim: (422, 17),
                side: SideScreen::Shop,
                enters_shop: true,
            },
            RoomTopTab {
                code: 0x1320_0009,
                id: "IDC_BUTTON_SROOM_MYROOM",
                aim: (517, 16),
                side: SideScreen::MyRoom,
                enters_shop: true,
            },
            RoomTopTab {
                code: 0x1320_0032,
                id: "IDC_BUTTON_SROOM_FIRSTSTEP",
                aim: (689, 16),
                side: SideScreen::Tutorial,
                enters_shop: true,
            },
        ]
    }

    /// An entry frame can reach the recorder a beat after the paint;
    /// wait for it, but fail with the tab id instead of hanging when a
    /// dispatch omits the wire.
    fn wait_for_enter_shop(reports: &Receiver<Frame>, tab_id: &str) {
        loop {
            match reports.recv_timeout(Duration::from_secs(3)) {
                Ok(frame) if frame.id == EnterShop::COMMAND => {
                    assert!(
                        frame.payload.is_empty(),
                        "{tab_id} must queue an empty C2S 5006"
                    );
                    return;
                }
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => {
                    panic!("{tab_id} must queue empty C2S 5006 within 3s")
                }
                Err(RecvTimeoutError::Disconnected) => {
                    panic!("gateway closed before {tab_id} sent 5006")
                }
            }
        }
    }

    /// Check that the exe aim lands inside the staged `.bnd` rect the
    /// pairing rule assigns to this control code.
    fn assert_tab_aim_is_staged(session: &mut OnlineSession, tab: &RoomTopTab) {
        let placement = session
            .game_mut()
            .scene_placements(Screen::Room)
            .iter()
            .find(|placed| placed.code == tab.code)
            .unwrap_or_else(|| panic!("no staged placement for {:#x}", tab.code));
        assert_eq!(placement.id, tab.id, "code pairs with its bnd control id");
        let rect = placement.rect;
        let right = rect.x + i32::try_from(rect.w).expect("rect width fits i32");
        let bottom = rect.y + i32::try_from(rect.h).expect("rect height fits i32");
        assert!(
            tab.aim.0 >= rect.x && tab.aim.0 < right && tab.aim.1 >= rect.y && tab.aim.1 < bottom,
            "exe aim {:?} misses staged rect {rect:?} of {}",
            tab.aim,
            tab.id
        );
    }

    /// Journey 5/7 side-entry leg (#853). Every aim is pressed from a
    /// freshly returned Room board, so one open side screen cannot
    /// mask the next tab. The shop-family entries must also queue the
    /// empty C2S 5006 that the exe wire tap logs on Music Shop and
    /// MyRoom entry (`~/scratch/journey-matrix/musicshop/exe/wire/
    /// room-stage.log`); Rust sent none before this fix.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot (splash Menu edge)
    ///   -> staged emblem click -> Screen::Channel -> staged row click -> Screen::Room
    ///   -> GameLoop::ingest_snapshot -> ScreenGame::click_room_row
    ///   -> ScreenGame::click_room_control -> ScreenGame::room_control_at
    ///   -> RoomControlAction::EnterShopSide -> ScreenGame::visit_side
    ///   -> PendingOutbox::pending_enter_shop -> OnlineSession::poll_wire
    ///   -> flush_enter_shop -> C2S 5006.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_room_top_tabs_pair_by_bnd_ordinal_and_queue_enter_shop() {
        if !archives_present() {
            println!("SKIP live_room_top_tabs_pair_by_bnd_ordinal_and_queue_enter_shop: missing install-root interface archive");
            return;
        }
        for tab in room_top_tabs() {
            // One fresh boot per aim: the side-sweep rig pressed all
            // four aims in one live session without leaving the first
            // side, which made the later three look inert. A fresh
            // board also keeps each tap inside the gateway's quiet
            // window (its read timeout is five seconds).
            let gateway = spawn_live_leg_gateway(joined_room(0, true));
            let mut session = boot_live_leg(gateway.port, false);
            dismiss_splash(&mut session);
            enter_room_by_clicks(&mut session);

            assert_tab_aim_is_staged(&mut session, &tab);
            session.ingest_snapshot(&InputSnapshot::click_at(tab.aim.0, tab.aim.1));
            paint(&mut session);
            assert_eq!(
                session.game_mut().side(),
                Some(tab.side),
                "{} must open its staged side screen",
                tab.id
            );
            if tab.enters_shop {
                wait_for_enter_shop(&gateway.reports, tab.id);
            }
            finish(session, gateway.server);
        }
    }

    /// Tier 3: the Room MusicShop press stages the exe's four-key web
    /// request from the player's current cart selection. Exe arm: state
    /// entry `FUN_004c6d70` (VA `0x4c6d70`, file `0xc6d70`) calls the form
    /// builder at VA `0x4c6dc4`/file `0xcdc4` before staging the board;
    /// the navigation site `FUN_004d2ff0` (VA `0x4d2ff0`, file `0xd2ff0`)
    /// passes the `gamemusic.asp` literal to `FUN_0057dac0`. Evidence:
    /// `ev_d97a8d35…`, `ev_1306505e…`, `ev_9e6e6b56…`.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online ->
    ///   connect::connect_and_login_with_transport -> assemble_online_session
    ///   -> OnlineSession::ingest_snapshot -> ScreenGame::click_dispatch ->
    ///   ScreenGame::click_room_control ->
    ///   RoomControlAction::EnterShopSide(SideScreen::MusicShop) ->
    ///   ScreenGame::enter_room_side_with_enter_shop ->
    ///   ScreenGame::stage_music_shop_web_request ->
    ///   MusicShopWebRequest::from_query.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_music_shop_room_press_builds_the_exe_web_request_from_the_selection() {
        if !archives_present() {
            println!(
                "SKIP live_music_shop_room_press_builds_the_exe_web_request_from_the_selection: missing install-root interface archive"
            );
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);

        let tabs = room_top_tabs();
        let music_tab = &tabs[0];
        click_staged(&mut session, Screen::Room, music_tab.id);
        paint(&mut session);
        assert_eq!(session.game_mut().side(), Some(SideScreen::MusicShop));
        wait_for_enter_shop(&gateway.reports, music_tab.id);
        while gateway.reports.try_recv().is_ok() {}

        let first = session
            .game_mut()
            .music_shop_web_request()
            .as_ref()
            .cloned()
            .expect("the room press staged a web request");
        assert_eq!(
            first.url, "http://game1.o2jam.com/gamemusic/gamemusic.asp",
            "exe literal at VA 0x64a9e8"
        );
        assert_eq!(first.form_body, "mids=&nid=&hid=&wid=", "no selection yet");
        let navigation = session
            .game_mut()
            .web_form_navigation()
            .as_ref()
            .cloned()
            .expect("the room press staged a form navigation");
        assert_eq!(navigation.method, "POST");
        assert_eq!(
            navigation.header,
            "Content-Type: application/x-www-form-urlencoded\r\n"
        );
        assert_eq!(navigation.target, first.url);
        assert_eq!(navigation.body, first.form_body);

        // Pick one catalog row through the live pointer path, leave the
        // side through its staged EXIT rect, then press the same Room tab.
        click_staged_side_code(&mut session, MSHOP_EX_FIRST_CODE);
        paint(&mut session);
        let selected = *session
            .game_mut()
            .music_shop_cart()
            .first()
            .expect("the live MS_EX press selected a song");
        click_staged_side_code(&mut session, MSHOP_EXIT_CODE);
        paint(&mut session);
        assert_eq!(session.game_mut().side(), None, "EXIT returns to Room");
        click_staged(&mut session, Screen::Room, music_tab.id);
        paint(&mut session);
        wait_for_enter_shop(&gateway.reports, music_tab.id);

        let request = session
            .game_mut()
            .music_shop_web_request()
            .as_ref()
            .cloned()
            .expect("the second room press rebuilt the web request");
        assert_eq!(request.url, first.url);
        assert_eq!(
            request.content_type, "application/x-www-form-urlencoded",
            "exe content type at VA 0x57de00"
        );
        assert_eq!(
            request.form_body,
            format!("mids={selected}&nid=&hid=&wid="),
            "the current selection is the only pinned id source"
        );
        finish(session, gateway.server);
    }

    /// Wave-4 boots pass `--join-room`, so the session carries a pending
    /// join intent into the Room board. A top-tab press is a local press
    /// (unlike the row press that joined), and must still reach the staged
    /// ITEMSHOP routing while that intent is unconfirmed. Regression for
    /// #864.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> assemble_online_session
    ///   -> set_pending_room_join -> window::deliver_snapshot
    ///   -> OnlineSession::ingest_snapshot -> dispatch_pointer_edge
    ///   -> dispatch_pointer_down -> dispatch_local_press
    ///   -> ScreenGame::click_dispatch -> click_room_row -> click_room_control
    ///   -> enter_room_side_with_enter_shop -> PendingOutbox::pending_enter_shop
    ///   -> C2S 5006.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_room_itemshop_routes_with_a_pending_join_intent() {
        if !archives_present() {
            println!("SKIP live_room_itemshop_routes_with_a_pending_join_intent: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        // The wave-4 driver boots with `--join-room 0`.
        session.set_pending_room_join(0, "");
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        assert_eq!(
            session.screen(),
            Screen::Room,
            "channel press reaches the Room board"
        );

        let tabs = room_top_tabs();
        let itemshop = &tabs[1];
        assert_tab_aim_is_staged(&mut session, itemshop);
        session.ingest_snapshot(&InputSnapshot::click_at(itemshop.aim.0, itemshop.aim.1));
        paint(&mut session);
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "an unconfirmed pending join must not swallow the ITEMSHOP press"
        );
        wait_for_enter_shop(&gateway.reports, itemshop.id);
        finish(session, gateway.server);
    }

    /// Painted frame from the same live path the window drives.
    fn painted_frame(session: &mut OnlineSession) -> Vec<u32> {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits a buffer index");
        let height = usize::try_from(NATIVE_HEIGHT).expect("native height fits a buffer index");
        let mut buf = vec![0u32; width * height];
        session.paint(&mut o2jam_render::Frame {
            buf: &mut buf,
            w: width,
            h: height,
        });
        buf
    }

    /// Board samples from the staged `STATE_SHOP` art. A full frame
    /// from a bare game with only that art in its side slots keeps the
    /// check on the mounted block, never on a literal colour.
    fn staged_shop_samples() -> Vec<u32> {
        let archive = read_install_archives(&install_root())
            .interface
            .expect("interface archive present behind the guard");
        let art = stage_state(&archive, State::Shop, StageContext::default())
            .art
            .expect("STATE_SHOP stages with installed bytes");
        let mut game = ScreenGame::new();
        // The baseline stages the same catalog the live boot stages:
        // the #861 new-arrivals goods change the card pixels, and the
        // guard must keep pinning the mounted scene, not a stale
        // face-catalog frame.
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
        SHOP_SAMPLE_POINTS
            .iter()
            .map(|&(x, y)| buf[y * width + x])
            .collect()
    }

    /// Staged board points away from captions and the avatar pane.
    const SHOP_SAMPLE_POINTS: [(usize, usize); 6] = [
        (400, 100),
        (100, 100),
        (300, 450),
        (600, 450),
        (50, 400),
        (700, 80),
    ];

    fn assert_mounts_item_shop(session: &mut OnlineSession, samples: &[u32], entry: &str) {
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "{entry} must mount the Item Shop side state"
        );
        let frame = painted_frame(session);
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits a buffer index");
        for (index, &(x, y)) in SHOP_SAMPLE_POINTS.iter().enumerate() {
            assert_eq!(
                frame[y * width + x],
                samples[index],
                "{entry} paints the staged STATE_SHOP board at ({x},{y})"
            );
        }
    }

    /// Ticket #856 (wave-2 leg 2). The exe's Room ITEMSHOP handler
    /// (`FUN_0048fd20` case `0x13200008`, file `0x8fd20`) and its
    /// MyRoom GOSHOP handler (`FUN_004a3ee0` case `0x15200003`, file
    /// `0xa3ee0`) both call `ChangeState(3)` before the 5006 send in
    /// the Room case: one runtime state pick, one staged Item Shop
    /// block. The guard drives both entries from boot and checks the
    /// same staged board pixels on each.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot
    ///   -> ScreenGame::click_room_control -> visit_side(Shop)
    ///   -> mount_staged_side_art -> paint_side (Room ITEMSHOP at
    ///      the staged `(422,17)` rect), then
    ///   -> ScreenGame::click_myroom_side -> MyRoomAction::OpenShop
    ///   -> leave_side -> visit_side(Shop) -> mount_staged_side_art
    ///      (MyRoom GOSHOP at the staged `0x15200003` rect).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_itemshop_entry_mounts_the_exe_shop_state_from_room_and_myroom() {
        if !archives_present() {
            println!("SKIP live_itemshop_entry_mounts_the_exe_shop_state_from_room_and_myroom: missing install-root interface archive");
            return;
        }
        let samples = staged_shop_samples();
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);

        let tabs = room_top_tabs();
        let room_tab = &tabs[1];
        assert_tab_aim_is_staged(&mut session, room_tab);
        session.ingest_snapshot(&InputSnapshot::click_at(room_tab.aim.0, room_tab.aim.1));
        assert_mounts_item_shop(&mut session, &samples, "Room ITEMSHOP (422,17)");
        wait_for_enter_shop(&gateway.reports, room_tab.id);

        let mut back = InputSnapshot::new();
        back.push_edge(InputEdge::Menu {
            key: o2jam_shell::MenuKey::Back,
            down: true,
        });
        session.ingest_snapshot(&back);
        assert_eq!(session.game_mut().side(), None, "BACK leaves the shop side");

        session.ingest_snapshot(&InputSnapshot::click_at(517, 16));
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::MyRoom),
            "Room MYROOM tab opens the avatar room"
        );
        // The aim comes from the staged GOSHOP rect, never a literal.
        let archive = read_install_archives(&install_root())
            .interface
            .expect("interface archive present behind the guard");
        let art = stage_state(&archive, State::MyRoom, StageContext::default())
            .art
            .expect("STATE_MYROOM stages with installed bytes");
        let goshop = art
            .placements
            .iter()
            .find(|placed| placed.code == MYROOM_GOSHOP_CODE)
            .expect("STATE_MYROOM stages the GOSHOP control");
        let aim = (
            goshop.rect.x + i32::try_from(goshop.rect.w).expect("rect width fits i32") / 2,
            goshop.rect.y + i32::try_from(goshop.rect.h).expect("rect height fits i32") / 2,
        );
        session.ingest_snapshot(&InputSnapshot::click_at(aim.0, aim.1));
        assert_mounts_item_shop(&mut session, &samples, "MyRoom GOSHOP");

        finish(session, gateway.server);
    }

    /// Room QUICKJOIN (`0x13200006`) from the real boot path. The
    /// recording gateway must see exactly one 3002 whose room number is
    /// the eligible staged row; the 3003 answer then repaints Waiting.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> connect::connect_and_login_with_transport
    ///   -> stage_online_identity -> assemble_online_session ->
    ///   GameLoop::ingest_snapshot -> OnlineSession::ingest_snapshot ->
    ///   ScreenGame::click_room_row -> ScreenGame::click_room_control ->
    ///   RoomControlAction::QuickJoin -> ScreenGame::queue_quickjoin ->
    ///   GameOutbox.pending_join -> OnlineSession::poll_attempts ->
    ///   OnlineSession::flush_join -> C2S 3002 -> recording gateway ->
    ///   S2C 3003 -> ScreenGame::set_joined_room -> Screen::Waiting.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_room_quickjoin_click_posts_3002_from_boot() {
        if !archives_present() {
            println!("SKIP live_room_quickjoin_click_posts_3002_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        // This gateway boot fetches no character; stage the same 2001
        // identity record that a channel login installs, so the exe's
        // level window reads a real player level.
        session
            .game_mut()
            .set_myroom_character(o2jam_net::CharacterInfo {
                nickname: "Tester".to_owned(),
                level: 10,
                ..o2jam_net::CharacterInfo::default()
            });
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        // Room entry itself answers one 3002; drain it so the leg
        // measures only the QUICKJOIN press.
        while gateway.reports.try_recv().is_ok() {}
        let before = paint_frame(&mut session);

        let (x, y) = staged_code_centre(&mut session, Screen::Room, 0x1320_0006);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        paint(&mut session);
        let posted = gateway
            .reports
            .recv_timeout(Duration::from_secs(3))
            .expect("QUICKJOIN must post one 3002 on the gateway");
        assert_eq!(posted.id, Request::JoinWaiting.id());
        let join = JoinRoom::decode_body(&posted.payload).expect("3002 body decodes");
        assert_eq!(join.number, 3, "the staged eligible row's number");
        assert_eq!(join.music_state, 0);
        assert!(join.password.is_empty());
        assert!(
            matches!(gateway.reports.try_recv(), Err(mpsc::TryRecvError::Empty)),
            "one press queues one 3002, never a second frame"
        );
        gateway
            .join_answer_written
            .recv_timeout(Duration::from_secs(5))
            .expect("the gateway answered the 3003");
        paint_until_screen(&mut session, Screen::Waiting);
        let after = paint_frame(&mut session);
        assert_ne!(before, after, "the answered join repaints Waiting");

        finish(session, gateway.server);
    }

    /// Press one staged mode tab by its parsed `.bnd` control id, from
    /// a real boot and through pointer snapshots only. The tab centre
    /// is the painter's rect, never a literal coordinate.
    fn click_staged_room_filter(session: &mut OnlineSession, id: &str) {
        click_staged(session, Screen::Room, id);
    }

    /// Paint one frame and keep the pixels inside the staged [W]/[A]
    /// rects: the area where the exe moves the active-tab frame. The
    /// rects come from the parsed `.bnd` placements, never a literal.
    fn paint_wa_region(session: &mut OnlineSession) -> Vec<u32> {
        let rects: Vec<Rect> = [
            "IDC_BUTTON_SROOM_SHOW_ALLMODE",
            "IDC_BUTTON_SROOM_SHOW_NORMALMODE",
        ]
        .iter()
        .map(|id| {
            session
                .game_mut()
                .scene_placements(Screen::Room)
                .iter()
                .find(|placed| placed.id == *id)
                .unwrap_or_else(|| panic!("no staged placement {id}"))
                .rect
        })
        .collect();
        let frame = paint_frame(session);
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let mut pixels = Vec::new();
        for rect in &rects {
            let top = usize::try_from(rect.y).expect("rect top fits usize");
            let left = usize::try_from(rect.x).expect("rect left fits usize");
            let rows = usize::try_from(rect.h).expect("rect height fits usize");
            let columns = usize::try_from(rect.w).expect("rect width fits usize");
            for y in top..top + rows {
                for x in left..left + columns {
                    pixels.push(
                        *frame
                            .get(y * width + x)
                            .unwrap_or_else(|| panic!("tab pixel ({x},{y}) is in frame")),
                    );
                }
            }
        }
        pixels
    }

    /// Number of changed native pixels in one staged tab region.
    fn changed_pixels(before: &[u32], after: &[u32]) -> usize {
        before
            .iter()
            .zip(after)
            .filter(|(before, after)| before != after)
            .count()
    }

    /// #290 T1: the Room [W]/[A] chrome must flip the local room-family
    /// selection and the visible active-tab frame in both directions.
    /// Exe pin: `FUN_0048fb40` at `0x48fb40` writes mode 0/1/2 at state
    /// `+0x60`, marks the pressed tab through `FUN_0048c810`, resets
    /// `+0x70` to zero, and calls the row repainter `FUN_00492300`; it
    /// sends no wire frame (`ev_ff527707048e48accf48b6f291ad97a0abc6324dfb7b5a8f0df25f3318518c71`,
    /// `ev_e9f783fce3671c057d37820439860dbf27036d606c2c75100eee35d4c61e0b23`,
    /// `ev_e56494975137c66dc51178cefd71cc920ca8b8b38cc2fe7ee179fb6a5c19a76d`).
    /// `docs/hover.md` pins the active tab at body frame 1.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot (splash Menu edge)
    ///   -> staged emblem click -> Screen::Channel -> staged row click -> Screen::Room
    ///   -> GameLoop::ingest_snapshot -> ScreenGame::click_dispatch
    ///   -> ScreenGame::click_room_row -> ScreenGame::click_room_control
    ///   -> ScreenGame::room_control_at -> RoomControlAction::RoomFilter
    ///   -> ScreenGame::refresh_visible_rooms -> ScreenGame::paint_room
    ///   -> paint_room_scene_with_selection (active tab frame 1).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_room_wa_tabs_toggle_the_selection_from_boot() {
        if !archives_present() {
            println!("SKIP live_room_wa_tabs_toggle_the_selection_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        assert_eq!(session.game_mut().room_filter(), RoomListFilter::All);
        // Room entry answers 3002; drain it so the tab taps are measured
        // against a quiet outbox (the exe arm sends no 2002).
        while gateway.reports.try_recv().is_ok() {}
        let all_pixels = paint_wa_region(&mut session);

        click_staged_room_filter(&mut session, "IDC_BUTTON_SROOM_SHOW_NORMALMODE");
        assert_eq!(
            session.game_mut().room_filter(),
            RoomListFilter::Normal,
            "[A] must select the Normal family"
        );
        let normal_pixels = paint_wa_region(&mut session);
        let moved = changed_pixels(&all_pixels, &normal_pixels);
        assert!(
            moved > 0,
            "[A] must move the active frame off [W] onto [A]; moved {moved} px"
        );

        click_staged_room_filter(&mut session, "IDC_BUTTON_SROOM_SHOW_ALLMODE");
        assert_eq!(
            session.game_mut().room_filter(),
            RoomListFilter::All,
            "[W] must select all families"
        );
        let back_to_all = paint_wa_region(&mut session);
        assert_eq!(
            changed_pixels(&all_pixels, &back_to_all),
            0,
            "[W] restores the initial frame"
        );

        click_staged_room_filter(&mut session, "IDC_BUTTON_SROOM_SHOW_NORMALMODE");
        assert_eq!(
            session.game_mut().room_filter(),
            RoomListFilter::Normal,
            "[A] must toggle back after [W]"
        );
        let normal_again = paint_wa_region(&mut session);
        assert_eq!(
            changed_pixels(&normal_pixels, &normal_again),
            0,
            "[A] toggles deterministically"
        );
        assert!(
            matches!(
                gateway.reports.try_recv(),
                Err(std::sync::mpsc::TryRecvError::Empty)
            ),
            "the local toggle must send no wire frame"
        );

        finish(session, gateway.server);
    }

    /// Press one staged shop control by its ControlList code. The aim
    /// comes from the mounted `.bnd` rect; the caller supplies the
    /// exe child-origin offset only for art-less hit rects.
    /// Every goods id the live item-list scroll can reach, in staged
    /// order: the entry window first, then one window per RIGHT arrow
    /// press until the row offset stops advancing (the staged range
    /// holds it). Windows overlap, so a repeated id keeps its first
    /// place. The walk leaves the board at the last window; callers
    /// press LEFT back to the first.
    fn walk_shop_goods(session: &mut OnlineSession) -> Vec<u32> {
        fn collect(session: &mut OnlineSession, ids: &mut Vec<u32>, seen: &mut HashSet<u32>) {
            for good in session.game_mut().shop_visible_goods() {
                if seen.insert(good.item_id) {
                    ids.push(good.item_id);
                }
            }
        }
        let mut ids = Vec::new();
        let mut seen = HashSet::new();
        collect(session, &mut ids, &mut seen);
        loop {
            let before = session.game_mut().shop_scroll().row_offset;
            click_staged_shop_control(session, SHOP_SCROLL_RIGHT_CODE, 0);
            collect(session, &mut ids, &mut seen);
            if session.game_mut().shop_scroll().row_offset == before {
                return ids;
            }
        }
    }

    fn click_staged_shop_control(session: &mut OnlineSession, code: u32, hit_y_offset: i32) {
        let rect = session
            .game_mut()
            .staged_side_control_rect(code)
            .unwrap_or_else(|| panic!("STATE_SHOP does not stage {code:#X}"));
        let aim = rect_centre(Rect {
            y: rect.y.saturating_add(hit_y_offset),
            ..rect
        });
        session.ingest_snapshot(&InputSnapshot::click_at(aim.0, aim.1));
    }

    /// Pixels inside the staged category tabs and the eight ITEMNAME
    /// cells: the exe scroll and category arms repaint both faces.
    fn shop_browse_pixels(session: &mut OnlineSession) -> Vec<u32> {
        let codes: Vec<u32> = (0..5)
            .map(|slot| SHOP_CATEGORY_FIRST_CODE + slot)
            .chain((0..8).map(|slot| 0x1440_002C + slot))
            .collect();
        let rects: Vec<Rect> = codes
            .iter()
            .map(|code| {
                session
                    .game_mut()
                    .staged_side_control_rect(*code)
                    .unwrap_or_else(|| panic!("STATE_SHOP does not stage {code:#X}"))
            })
            .collect();
        let frame = painted_frame(session);
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits a frame index");
        let mut pixels = Vec::new();
        for rect in rects {
            let left = usize::try_from(rect.x).expect("rect left fits a frame index");
            let top = usize::try_from(rect.y).expect("rect top fits a frame index");
            let columns = usize::try_from(rect.w).expect("rect width fits a frame index");
            let rows = usize::try_from(rect.h).expect("rect height fits a frame index");
            for y in top..top + rows {
                for x in left..left + columns {
                    pixels.push(frame[y * width + x]);
                }
            }
        }
        pixels
    }

    /// Staged ITEMNAME rects for the eight goods rows. Geometry comes
    /// from the mounted `.bnd`, never from a literal in the guard.
    fn staged_shop_row_rects(session: &mut OnlineSession, first_code: u32) -> Vec<Rect> {
        (0..8)
            .map(|slot| {
                session
                    .game_mut()
                    .staged_side_control_rect(first_code + slot)
                    .unwrap_or_else(|| panic!("STATE_SHOP does not stage {:#X}", first_code + slot))
            })
            .collect()
    }

    /// #1180 tier-3 paging guard, re-pinned by #1219 to the exe's own
    /// arrow step: the arrow must move the goods by the derived step and
    /// repaint the eight goods rows, not just scroll state. Exe pin:
    /// notify `0x13`/`0x14` on `0x14022047` moves the goods vector offset
    /// (`FUN_0049c640`/`FUN_0049c840`, file `0x9c640`/`0x9c840`) and
    /// `FUN_0049ee90` (file `0x9ee90`) inks the eight ITEMNAME cells from
    /// that offset.
    ///
    /// The step is the composite's own arithmetic: `FUN_0050f030` (VA
    /// `0x50f030`) stages `+0xc8 = (track - thumb) / (+0xbc - +0xc0)`
    /// from the two staged face widths, `FUN_0050ebf0` (VA `0x50ebf0`)
    /// multiplies the arrow's `±1` by that double and `FUN_0050ec20`
    /// (VA `0x50ec20`) divides the same amount by it again, so one press
    /// moves exactly one value unit while the double is non-zero.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> stage_online_identity -> ScreenGame::stage_exe_item_shop_catalog
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot
    ///   -> ScreenGame::visit_side -> ScreenGame::stage_shop_scroll_spans
    ///   -> GameLoop::ingest_snapshot -> ScreenGame::click_side_screen
    ///   -> ScreenGame::click_shop -> ShopState::apply_action(ItemNext/
    ///   ItemPrev) -> GoodsScroll::step -> ShopState::visible_goods ->
    ///   ScreenGame::paint_side -> paint_shop_board -> paint_shop_rows.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_shop_pager_repaints_the_eight_goods_rows_from_boot() {
        // Runtime data-root override (CI hidden arm) must skip this
        // tier-3 leg before it tries to stage `.bnd` rects.
        let root = data_install_root();
        if read_install_archives(&root).interface.is_none() {
            println!("SKIP live_shop_pager_repaints_the_eight_goods_rows_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let itemshop = &room_top_tabs()[1];
        assert_tab_aim_is_staged(&mut session, itemshop);
        session.ingest_snapshot(&InputSnapshot::click_at(itemshop.aim.0, itemshop.aim.1));
        assert_eq!(session.game_mut().side(), Some(SideScreen::Shop));
        drop(painted_frame(&mut session));
        wait_for_enter_shop(&gateway.reports, itemshop.id);
        while gateway.reports.try_recv().is_ok() {}

        let name_rects = staged_shop_row_rects(&mut session, SHOP_ITEMNAME_FIRST_CODE);
        let gem_rects = staged_shop_row_rects(&mut session, SHOP_ITEMGEM_FIRST_CODE);
        let entry_frame = painted_frame(&mut session);
        let entry_goods = session.game_mut().shop_visible_goods();
        let entry_offset = session.game_mut().shop_scroll().row_offset;

        // The staged faces and the goods count are the inputs the exe's
        // step double derives from; the literals below are the exe's own
        // constants (authored span 4, range lead 1, two rows per value
        // unit), restated here so a port that drifts from the derivation
        // disagrees with this line.
        let scroll = session.game_mut().shop_scroll();
        let travel = scroll.track_span - scroll.thumb_span;
        let range = i32::try_from(scroll.rows).expect("rows fit") / 2 + 1 - 4;
        assert!(
            travel > 0 && scroll.thumb_span > 0,
            "the board carries the staged face widths: track {}, thumb {}",
            scroll.track_span,
            scroll.thumb_span
        );
        let step_double = f64::from(travel) / f64::from(range);
        let units = i32::from(step_double != 0.0);
        let expected_step = 2 * units.min(range);
        assert!(
            expected_step > 0,
            "the staged range {range} units admits one arrow unit ({travel} px travel)"
        );

        click_staged_shop_control(&mut session, SHOP_SCROLL_RIGHT_CODE, 0);
        assert_eq!(
            session.game_mut().shop_scroll().row_offset,
            entry_offset + expected_step,
            "the RIGHT arrow moves the derived step ({expected_step} rows)"
        );
        assert_ne!(session.game_mut().shop_visible_goods(), entry_goods);
        let next_frame = painted_frame(&mut session);
        assert!(
            name_rects
                .iter()
                .any(|rect| changed_pixels_in_rect(&entry_frame, &next_frame, *rect) > 0),
            "turning the page repaints at least one staged name cell"
        );

        click_staged_shop_control(&mut session, SHOP_SCROLL_LEFT_CODE, 0);
        assert_eq!(session.game_mut().shop_scroll().row_offset, entry_offset);
        assert_eq!(session.game_mut().shop_visible_goods(), entry_goods);
        let restored = painted_frame(&mut session);
        assert_eq!(
            changed_pixels(&entry_frame, &restored),
            0,
            "LEFT restores the same painted rows"
        );

        // An empty catalog leaves the staged board art in the gem
        // cells. Comparing with that frame proves the eight row cells
        // were inked by the catalog, not merely by the featured cards.
        session
            .game_mut()
            .stage_exe_item_shop_catalog(&o2jam_file::AvatarItemTable { rows: Vec::new() });
        let empty_frame = painted_frame(&mut session);
        assert!(
            gem_rects
                .iter()
                .any(|rect| changed_pixels_in_rect(&empty_frame, &restored, *rect) > 0),
            "catalog rows must ink cells that an empty catalog leaves blank"
        );
        assert!(
            matches!(
                gateway.reports.try_recv(),
                Err(std::sync::mpsc::TryRecvError::Empty)
            ),
            "the pager is local: no wire frame"
        );
        finish(session, gateway.server);
    }

    /// #1181 tier-3 tab guard. Exe `FUN_00498bc0` (file `0x498bc0`)
    /// writes the pressed tab into state `+0x58`, resets `+0x59`, and
    /// calls `FUN_0049ead0` to rebuild the eight goods from the tab's
    /// `DAT_00648530` (file `0x248530`) category word. It sends no
    /// wire frame; the FASHION frame `d4074ce7…` was read as
    /// highlight-only before the rebuild arm was traced. The tab
    /// column mapping is EXE, not ASSUMED; the join from the parsed
    /// `item_type` low byte to that word is the shipped table layout.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> stage_online_identity -> ScreenGame::stage_exe_item_shop_catalog
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot
    ///   -> ScreenGame::click_side_screen -> ScreenGame::click_shop
    ///   -> ShopState::apply_action(SelectCategory) -> ShopState::select_category
    ///   -> ScreenGame::paint_side -> paint_shop_board / paint_side_scene_selected.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_shop_category_tabs_filter_rows_and_move_highlight_from_boot() {
        let root = data_install_root();
        if read_install_archives(&root).interface.is_none() {
            println!("SKIP live_shop_category_tabs_filter_rows_and_move_highlight_from_boot: missing install-root interface archive");
            return;
        }
        let Some(source) = o2jam_shell::read_installed_avatar(&root) else {
            println!("SKIP live_shop_category_tabs_filter_rows_and_move_highlight_from_boot: missing avatar table");
            return;
        };
        let tab_categories = [0x1du32, 0x13, 0x0b, 0x06, 0x10];
        let category_ids: Vec<HashSet<u32>> = tab_categories
            .iter()
            .map(|category| {
                source
                    .table()
                    .rows
                    .iter()
                    .filter(|row| row.item_type & 0xff == *category)
                    .map(|row| row.item_id)
                    .collect()
            })
            .collect();

        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let itemshop = &room_top_tabs()[1];
        assert_tab_aim_is_staged(&mut session, itemshop);
        session.ingest_snapshot(&InputSnapshot::click_at(itemshop.aim.0, itemshop.aim.1));
        assert_eq!(session.game_mut().side(), Some(SideScreen::Shop));
        drop(painted_frame(&mut session));
        wait_for_enter_shop(&gateway.reports, itemshop.id);
        while gateway.reports.try_recv().is_ok() {}

        // Collect the full staged catalog through the same live scroll
        // the player uses; the first visible window alone cannot predict
        // a later tab's filtered rows.
        let entry_goods = walk_shop_goods(&mut session);
        while session.game_mut().shop_scroll().row_offset != 0 {
            click_staged_shop_control(&mut session, SHOP_SCROLL_LEFT_CODE, 0);
        }
        assert_eq!(session.game_mut().shop_scroll().row_offset, 0);
        let mut previous_frame = painted_frame(&mut session);
        for (slot, ids) in category_ids.iter().enumerate() {
            let code = SHOP_CATEGORY_FIRST_CODE + u32::try_from(slot).expect("tab fits u32");
            let rect = session
                .game_mut()
                .staged_side_control_rect(code)
                .unwrap_or_else(|| panic!("STATE_SHOP does not stage tab {code:#x}"));
            let centre = rect_centre(rect);
            session.ingest_snapshot(&InputSnapshot::click_at(centre.0, centre.1));
            assert_eq!(session.game_mut().shop_category(), Some(slot));
            assert_eq!(
                session.game_mut().shop_scroll().row_offset,
                0,
                "a tab press resets the row offset"
            );

            let frame = painted_frame(&mut session);
            if slot > 0 {
                assert!(
                    changed_pixels_in_rect(&previous_frame, &frame, rect) > 0,
                    "tab {slot} must move the highlight"
                );
            }
            let expected: Vec<u32> = entry_goods
                .iter()
                .copied()
                .filter(|item_id| ids.contains(item_id))
                .take(8)
                .collect();
            let actual: Vec<u32> = session
                .game_mut()
                .shop_visible_goods()
                .iter()
                .map(|good| good.item_id)
                .collect();
            assert_eq!(actual, expected, "tab {slot} shows its own goods");
            if expected.is_empty() {
                assert_eq!(session.game_mut().shop_list_pages(), 1, "empty tab is 1/1");
            }
            previous_frame = frame;
        }
        assert!(
            matches!(
                gateway.reports.try_recv(),
                Err(std::sync::mpsc::TryRecvError::Empty)
            ),
            "tab presses must send no wire frame"
        );
        finish(session, gateway.server);
    }

    /// Boot -> Room -> Item Shop -> staged browse presses. The exe
    /// pins are `IDC_SCROLL_SSHOP_ITEM` notify `0x14022047`
    /// (`ev_5eb3c20e…`, `ev_7509bf98…`), category/submenu/theme tabs in
    /// `FUN_00498bc0` (`ev_1240440e…`, `ev_d7cb6a21…`), and the
    /// ITEMBUY row arm (`ev_650b7cf9…`). None sends a 5000-family
    /// frame; the old inert guard certified the opposite.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online ->
    ///   connect::connect_and_login_with_transport ->
    ///   assemble_online_session -> GameLoop::ingest_snapshot ->
    ///   ScreenGame::click_room_control -> visit_side(Shop) ->
    ///   GameLoop::ingest_snapshot -> ScreenGame::click_side_screen ->
    ///   ScreenGame::click_shop -> shop_action_at ->
    ///   ShopState::apply_action -> ScreenGame::paint_side ->
    ///   paint_shop_board / paint_side_scene_selected.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot() {
        if !archives_present() {
            println!("SKIP live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let itemshop = &room_top_tabs()[1];
        assert_tab_aim_is_staged(&mut session, itemshop);
        session.ingest_snapshot(&InputSnapshot::click_at(itemshop.aim.0, itemshop.aim.1));
        assert_eq!(session.game_mut().side(), Some(SideScreen::Shop));
        drop(painted_frame(&mut session));
        wait_for_enter_shop(&gateway.reports, itemshop.id);
        while gateway.reports.try_recv().is_ok() {}

        let entry_goods = session.game_mut().shop_visible_goods();
        let entry_pixels = shop_browse_pixels(&mut session);

        click_staged_shop_control(&mut session, SHOP_SCROLL_RIGHT_CODE, 0);
        assert!(
            session.game_mut().shop_scroll().row_offset > 0,
            "scroll RIGHT turns the grid"
        );
        assert_ne!(
            session.game_mut().shop_visible_goods(),
            entry_goods,
            "the eight visible goods follow the scroll offset"
        );
        assert!(
            changed_pixels(&entry_pixels, &shop_browse_pixels(&mut session)) > 0,
            "scroll must repaint the name cells"
        );

        click_staged_shop_control(&mut session, SHOP_CATEGORY_FIRST_CODE + 1, 0);
        assert_eq!(
            session.game_mut().shop_category(),
            Some(1),
            "FASHION answers"
        );
        assert_eq!(
            session.game_mut().shop_scroll().row_offset,
            0,
            "category rebuilds from the first row"
        );
        assert!(
            changed_pixels(&entry_pixels, &shop_browse_pixels(&mut session)) > 0,
            "category must move the tab highlight"
        );

        click_staged_shop_control(&mut session, SHOP_SUBMENU_FIRST_CODE + 2, 0);
        assert_eq!(
            session.game_mut().shop_selected_submenu(),
            Some(SHOP_SUBMENU_FIRST_CODE + 2),
            "SUBMENU3 writes state+0x59"
        );

        let first_buy = session.game_mut().shop_visible_goods()[0].item_id;
        click_staged_shop_control(&mut session, SHOP_ITEMBUY_FIRST_CODE, SHOP_CHILD_ORIGIN_Y);
        assert_eq!(
            session.game_mut().shop_cart(),
            vec![first_buy],
            "ITEMBUY1 checks the visible row into the cart"
        );

        session.game_mut().stage_shop_extmenu_ready(true);
        click_staged_shop_control(&mut session, SHOP_EXTMENU_ON_CODE, 0);
        click_staged_shop_control(&mut session, SHOP_EXTMENU_FIRST_CODE + 2, 0);
        assert_eq!(
            session.game_mut().shop_theme(),
            Some(2),
            "the ext-menu theme tab writes state+0x5C"
        );

        // One more live paint flushes the outbox the same way the
        // window does; silence then means the arms queued nothing.
        drop(painted_frame(&mut session));
        assert_eq!(session.game_mut().take_exit_shop(), None);
        assert_eq!(session.game_mut().take_shop_buy(), None);
        assert!(
            matches!(
                gateway.reports.try_recv(),
                Err(std::sync::mpsc::TryRecvError::Empty)
            ),
            "browse chrome must send no 5000-family frame"
        );
        finish(session, gateway.server);
    }

    /// Boot -> Room -> Item Shop -> staged GO MYROOM press. The exe
    /// case `0x14200003` requests state 4, which installs CStateMyroom
    /// (`ev_541e0dc4…`, `ev_bf900e2a…`, `ev_fcb252ad…`); its neighbor
    /// BACK alone sends 5007 (`ev_58236c4d…`).
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online ->
    ///   connect::connect_and_login_with_transport ->
    ///   assemble_online_session -> GameLoop::ingest_snapshot ->
    ///   ScreenGame::click_room_control -> visit_side(Shop) ->
    ///   GameLoop::ingest_snapshot -> ScreenGame::click_side_screen ->
    ///   ScreenGame::click_shop(GoMyRoom) -> ScreenGame::switch_side ->
    ///   ScreenGame::visit_side(MyRoom) -> mount_staged_side_art.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_shop_go_myroom_enters_myroom_without_an_exit_send() {
        if !archives_present() {
            println!("SKIP live_shop_go_myroom_enters_myroom_without_an_exit_send: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let itemshop = &room_top_tabs()[1];
        assert_tab_aim_is_staged(&mut session, itemshop);
        session.ingest_snapshot(&InputSnapshot::click_at(itemshop.aim.0, itemshop.aim.1));
        drop(painted_frame(&mut session));
        wait_for_enter_shop(&gateway.reports, itemshop.id);
        while gateway.reports.try_recv().is_ok() {}

        click_staged_shop_control(&mut session, SHOP_GOMYROOM_CODE, 0);

        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::MyRoom),
            "state 4 installs MyRoom"
        );
        assert!(
            session
                .game_mut()
                .staged_side_control_rect(MYROOM_GOSHOP_CODE)
                .is_some(),
            "the MyRoom panel is staged from State_MyRoom.bnd"
        );
        drop(painted_frame(&mut session));
        assert_eq!(session.game_mut().take_exit_shop(), None);
        assert!(
            matches!(
                gateway.reports.try_recv(),
                Err(std::sync::mpsc::TryRecvError::Empty)
            ),
            "GO MYROOM must not queue a wire frame"
        );
        finish(session, gateway.server);
    }

    /// #314 Tier 3: one raw key walk from a real boot, the staged
    /// Options entry, and a staged rebind cell. The mapped DIK must
    /// write and advance the arm; an unmapped typed key must be eaten
    /// by the dialog with no chat draft, no state change, and no wire.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online
    ///   -> connect::connect_and_login_with_transport -> assemble_online_session
    ///   -> OnlineSession::stage_live_art -> GameLoop::ingest_snapshot
    ///   -> staged Room/Planet Options entry -> ScreenGame::click_options_dialog
    ///   -> OptionsDialog::click -> o2jam_shell::route_key_event
    ///   -> GameLoop::capture_raw_key -> ScreenGame::capture_raw_key
    ///   -> OptionsDialog::rebind_armed_lane.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane() {
        assert_options_key_capture_from(
            stringify!(
                live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane
            ),
            OptionsEntry::Room,
        );
    }

    /// Planet twin of the Room leg: the exe has one dialog and one
    /// ctor for both entries (#314 static pin), so any difference here
    /// is our focus leak, not an entry-path rule.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online
    ///   -> connect::connect_and_login_with_transport -> assemble_online_session
    ///   -> OnlineSession::stage_live_art -> GameLoop::ingest_snapshot
    ///   -> staged Planet gear -> ScreenGame::click_planet_modal
    ///   -> ScreenGame::click_options_dialog -> OptionsDialog::click
    ///   -> o2jam_shell::route_key_event -> GameLoop::capture_raw_key
    ///   -> ScreenGame::capture_raw_key -> OptionsDialog::rebind_armed_lane.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane() {
        assert_options_key_capture_from(
            stringify!(
                live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane
            ),
            OptionsEntry::Planet,
        );
    }

    /// All seven 7K cells answer their mapped DIK through the live
    /// route. The DIKs are from the exe's 37-byte order table.
    fn rebind_all_seven_key_lanes(
        session: &mut OnlineSession,
        keymap: &mut Keymap,
        entry: OptionsEntry,
    ) {
        for (lane, key, text) in [
            (1u32, KeyCode::KeyW, "w"),
            (2, KeyCode::KeyE, "e"),
            (3, KeyCode::KeyR, "r"),
            (4, KeyCode::KeyT, "t"),
            (5, KeyCode::KeyY, "y"),
            (6, KeyCode::KeyU, "u"),
        ] {
            rebind_staged_lane(session, keymap, OPTION_KEY_LANE_FIRST + lane, key, text);
            assert_eq!(
                session.game_mut().options().lane_keys()[usize::try_from(lane).expect("lane fits")],
                Some(key),
                "7K lane {lane} must answer its staged cell from {entry:?}"
            );
        }
    }

    /// The kept 3K cells write their own table; index 1 is hidden by
    /// the exe's skipped staged rect and never armed.
    fn rebind_all_three_key_lanes(session: &mut OnlineSession, keymap: &mut Keymap) {
        let (x, y) = staged_dialog_centre(
            Dialog::PlanetOption,
            o2jam_shell::screens::side::OPTION_KEY_3KEY_MODE,
        );
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert!(session.game_mut().options().three_key(), "3KEY selector");
        for (lane, key, text) in [
            (0u32, KeyCode::KeyZ, "z"),
            (2, KeyCode::KeyX, "x"),
            (3, KeyCode::KeyC, "c"),
        ] {
            rebind_staged_lane(
                session,
                keymap,
                o2jam_shell::screens::side::OPTION_KEY_3KEY_FIRST + lane,
                key,
                text,
            );
            assert_eq!(
                session.game_mut().options().three_key_dik()
                    [usize::try_from(lane).expect("lane fits")],
                o2jam_shell::options::dik_of_keycode(key).expect("mapped DIK"),
                "3K lane {lane} must keep its own bind table"
            );
        }
    }

    fn assert_options_key_capture_from(test_name: &str, entry: OptionsEntry) {
        if !archives_present() {
            println!("SKIP {test_name}: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        open_options_key_sheet(&mut session, entry);

        let (x, y) = staged_dialog_centre(Dialog::PlanetOption, OPTION_KEY_7KEY_MODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert!(
            !session.game_mut().options().three_key(),
            "the staged 7KEY selector must arm the seven-key family"
        );
        let (x, y) = staged_dialog_centre(Dialog::PlanetOption, OPTION_KEY_LANE_FIRST);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().option_rebind_armed(),
            Some(0),
            "KEY1 must arm lane 0 from {entry:?}"
        );
        let mut keymap = Keymap::new();
        rebind_staged_lane(
            &mut session,
            &mut keymap,
            OPTION_KEY_LANE_FIRST,
            KeyCode::KeyA,
            "a",
        );
        assert_eq!(
            session.game_mut().option_rebind_armed(),
            Some(1),
            "the exe advances the armed lane after a mapped press"
        );
        assert_eq!(
            session.game_mut().options().lane_keys()[0],
            Some(KeyCode::KeyA),
            "the mapped DIK must land in the armed lane's bind"
        );

        rebind_all_seven_key_lanes(&mut session, &mut keymap, entry);
        rebind_all_three_key_lanes(&mut session, &mut keymap);
        let (x, y) = staged_dialog_centre(Dialog::PlanetOption, OPTION_KEY_7KEY_MODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        rebind_staged_lane(
            &mut session,
            &mut keymap,
            OPTION_KEY_LANE_FIRST,
            KeyCode::KeyA,
            "a",
        );

        let (x, y) = staged_dialog_centre(Dialog::PlanetOption, OPTION_KEY_7KEY_MODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        rebind_staged_lane(
            &mut session,
            &mut keymap,
            OPTION_KEY_LANE_FIRST,
            KeyCode::KeyA,
            "a",
        );

        // Drain any lobby poll frame before the measured key; the exe
        // pin is that the key itself sends nothing.
        while gateway.reports.try_recv().is_ok() {}
        let before = key_sheet_state(&mut session);
        let unmapped = route_raw_key(&mut session, &mut keymap, KeyCode::Digit1, Some("1"));
        assert!(
            unmapped.captured && unmapped.text.is_none() && unmapped.edges.is_empty(),
            "an unmapped key must be eaten by the dialog, not typed or routed: {unmapped:?}"
        );
        assert_eq!(
            key_sheet_state(&mut session),
            before,
            "the unmapped key must leave no chat row, bind, tab, or state change"
        );
        let chat_frames = observed(&gateway.reports)
            .iter()
            .filter(|(id, payload)| {
                *id == Request::SendMainRoomMessage.id()
                    || *id == Request::SendWhisper.id()
                    || *id == Request::Announce.id()
                    || payload == b"1"
            })
            .count();
        assert_eq!(
            chat_frames, 0,
            "an eaten key must not appear as chat on the wire"
        );
        finish(session, gateway.server);
    }

    /// #314 Tier 3 + #1326: pointer off/on/off over a rebind cell and
    /// the 7KEY mode button from both entries. The exe has no hover
    /// face on the Key sheet's state controls (static pin P3: no
    /// key-sheet painter reads hover state), so hovering a rebind cell
    /// must leave the whole frame identical to rest — no wrong-family
    /// selector or glyph (#1326: this guard's old "distinct on frame"
    /// assertion was satisfied by the 3K selector painted over a 7K
    /// cell). The 7KEY push button keeps its labelled hover body.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online
    ///   -> connect::connect_and_login_with_transport -> assemble_online_session
    ///   -> OnlineSession::stage_live_art -> GameLoop::ingest_snapshot
    ///   -> staged Room/Planet Options entry -> ScreenGame::click_options_dialog
    ///   -> pointer snapshot -> ScreenGame::paint_at -> paint_dialog_frame_states
    ///   -> paint_dialog_frame_record.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn options_key_hover_preserves_rest_ink_with_distinct_off_on_off_frames() {
        if !archives_present() {
            println!("SKIP options_key_hover_preserves_rest_ink_with_distinct_off_on_off_frames: missing install-root interface archive");
            return;
        }
        for entry in [OptionsEntry::Room, OptionsEntry::Planet] {
            let gateway = spawn_live_leg_gateway(joined_room(0, true));
            let mut session = boot_live_leg_with_art(gateway.port, false);
            dismiss_splash(&mut session);
            open_options_key_sheet(&mut session, entry);
            let (x, y) = staged_dialog_centre(Dialog::PlanetOption, OPTION_KEY_7KEY_MODE);
            session.ingest_snapshot(&InputSnapshot::click_at(x, y));

            // Rebind cell: the bound DIK caption must survive the hover
            // layer. The 7K family's first lane uses the ordinary
            // caption origin, so its rest glyph matches the staged
            // atlas exactly (no labeled stand-in in this assertion).
            let cell = staged_dialog_rect(Dialog::PlanetOption, OPTION_KEY_LANE_FIRST);
            let centre = rect_centre(cell);
            let dik = session.game_mut().options().lane_dik_for_mode(false)[0];
            let caption = bound_caption_pixels(cell, dik);
            session.ingest_snapshot(&InputSnapshot::motion_to(10, 10));
            let cell_off = paint_frame(&mut session);
            session.ingest_snapshot(&InputSnapshot::motion_to(centre.0, centre.1));
            let cell_on = paint_frame(&mut session);
            session.ingest_snapshot(&InputSnapshot::motion_to(10, 10));
            let cell_off_again = paint_frame(&mut session);
            let rest_mismatch = caption_mismatches(&cell_off, &caption);
            assert_eq!(
                rest_mismatch, 0,
                "the rest frame must paint the bound caption"
            );
            assert_eq!(
                caption_mismatches(&cell_on, &caption),
                rest_mismatch,
                "hover must keep the bound key face, not blank or replace its glyph"
            );
            assert_eq!(
                caption_mismatches(&cell_off_again, &caption),
                rest_mismatch,
                "unhover restores the same bound glyph"
            );
            let cell_off_ink = ink_pixels(&staged_rect_pixels_from(&cell_off, cell));
            let cell_on_ink = ink_pixels(&staged_rect_pixels_from(&cell_on, cell));
            assert!(
                cell_off_ink > 0 && cell_on_ink > 0,
                "both frames keep key-area ink"
            );
            let hover_changed = changed_pixels(&cell_off, &cell_on);
            assert_eq!(
                hover_changed, 0,
                "hovering a rebind cell must not repaint it (#1326; pin P3: no hover face on the Key sheet's state controls)"
            );

            // The 7KEY mode button: the labelled push-button stand-in
            // paints its hover body, and must never reduce the button
            // to a blank plate.
            let tab = staged_dialog_rect(Dialog::PlanetOption, OPTION_KEY_7KEY_MODE);
            let centre = rect_centre(tab);
            session.ingest_snapshot(&InputSnapshot::motion_to(10, 10));
            let tab_off = staged_rect_pixels(&mut session, tab);
            session.ingest_snapshot(&InputSnapshot::motion_to(centre.0, centre.1));
            let tab_on = staged_rect_pixels(&mut session, tab);
            session.ingest_snapshot(&InputSnapshot::motion_to(10, 10));
            let tab_off_again = staged_rect_pixels(&mut session, tab);
            assert!(
                changed_pixels(&tab_off, &tab_on) > 0,
                "the 7KEY button keeps its hover body"
            );
            assert!(ink_pixels(&tab_on) > 0, "the 7KEY hover keeps its ink");
            assert_eq!(
                changed_pixels(&tab_off, &tab_off_again),
                0,
                "unhover restores the button rest face"
            );
            finish(session, gateway.server);
        }
    }
    /// #314 Tier 3: every staged Key-tab click keeps the exe dispatch
    /// from both entries. The pins (P4, click arm `0x4383d0`) give the
    /// mode selectors, rebind cells, key-test gate, SAVE/EXIT, and the
    /// Sound/Game footer tabs to the dialog; no per-caller rule exists.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online
    ///   -> connect::connect_and_login_with_transport -> assemble_online_session
    ///   -> OnlineSession::stage_live_art -> GameLoop::ingest_snapshot
    ///   -> staged Room/Planet Options entry -> ScreenGame::click_dispatch
    ///   -> ScreenGame::click_planet_modal -> ScreenGame::click_options_dialog
    ///   -> OptionsDialog::click -> OptionsDialog::click_key_tab / switch_tab.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn options_key_tab_and_cell_clicks_keep_exe_dispatch_from_both_entries() {
        if !archives_present() {
            println!("SKIP options_key_tab_and_cell_clicks_keep_exe_dispatch_from_both_entries: missing install-root interface archive");
            return;
        }
        // Staged Key-tab footer codes from exe click arm 0x4383d0.
        const KEY_SAVE: u32 = 0x2520_0016;
        const KEY_EXIT: u32 = 0x2520_0017;
        for entry in [OptionsEntry::Room, OptionsEntry::Planet] {
            let gateway = spawn_live_leg_gateway(joined_room(0, true));
            let mut session = boot_live_leg_with_art(gateway.port, false);
            dismiss_splash(&mut session);
            open_options_key_sheet(&mut session, entry);
            while gateway.reports.try_recv().is_ok() {}

            let click_key = |session: &mut OnlineSession, code: u32| {
                let (x, y) = staged_dialog_centre(Dialog::PlanetOption, code);
                session.ingest_snapshot(&InputSnapshot::click_at(x, y));
            };
            let click_tab = |session: &mut OnlineSession, dialog: Dialog, code: u32| {
                let (x, y) = staged_dialog_centre(dialog, code);
                session.ingest_snapshot(&InputSnapshot::click_at(x, y));
            };

            click_key(&mut session, OPTION_KEY_7KEY_MODE);
            assert!(
                !session.game_mut().options().three_key(),
                "7KEY from {entry:?}"
            );
            click_key(&mut session, OPTION_KEY_LANE_FIRST);
            assert_eq!(session.game_mut().option_rebind_armed(), Some(0));
            click_key(&mut session, OPTION_KEY_3KEY_MODE);
            assert!(
                session.game_mut().options().three_key(),
                "3KEY from {entry:?}"
            );
            click_key(
                &mut session,
                o2jam_shell::screens::side::OPTION_KEY_3KEY_FIRST,
            );
            assert_eq!(session.game_mut().option_rebind_armed(), Some(0));
            click_key(&mut session, OPTION_KEY_LANE_FIRST);
            assert_eq!(
                session.game_mut().option_rebind_armed(),
                Some(0),
                "hidden 7K cells leave the armed 3K lane alone"
            );

            click_key(&mut session, OPTION_KEY_TEST);
            assert!(
                session.game_mut().options().key_test(),
                "KEYTEST toggles on"
            );
            click_key(&mut session, OPTION_KEY_3KEY_FIRST + 2);
            assert_eq!(
                session.game_mut().option_rebind_armed(),
                Some(0),
                "key-test refuses rebind cells and keeps the prior arm"
            );
            click_tab(&mut session, Dialog::PlanetOption, OPTION_KEY_SOUNDSET);
            assert_eq!(
                session.game_mut().planet_option_tab(),
                PlanetOptionTab::Key,
                "key-test refuses sheet tabs from {entry:?}"
            );
            click_key(&mut session, OPTION_KEY_TEST);
            assert!(
                !session.game_mut().options().key_test(),
                "KEYTEST toggles off"
            );

            click_tab(&mut session, Dialog::PlanetOption, OPTION_KEY_SOUNDSET);
            assert_eq!(
                session.game_mut().planet_option_tab(),
                PlanetOptionTab::Sound
            );
            click_tab(
                &mut session,
                Dialog::PlanetOptionSound,
                OPTION_SOUND_GAMESET,
            );
            assert_eq!(
                session.game_mut().planet_option_tab(),
                PlanetOptionTab::Game
            );
            click_tab(&mut session, Dialog::PlanetOptionGame, OPTION_GAME_KEYSET);
            assert_eq!(session.game_mut().planet_option_tab(), PlanetOptionTab::Key);

            click_key(&mut session, KEY_SAVE);
            assert_eq!(
                session.game_mut().planet_modal(),
                Some(PlanetModal::Options),
                "SAVE commits in the open dialog"
            );
            click_key(&mut session, KEY_EXIT);
            assert_eq!(
                session.game_mut().planet_modal(),
                None,
                "EXIT closes the dialog from {entry:?}"
            );
            let chat_frames = observed(&gateway.reports)
                .iter()
                .filter(|(id, _)| {
                    *id == Request::SendMainRoomMessage.id()
                        || *id == Request::SendWhisper.id()
                        || *id == Request::Announce.id()
                })
                .count();
            assert_eq!(chat_frames, 0, "options clicks must not send chat");
            finish(session, gateway.server);
        }
    }

    /// Exe control codes for the two #180 legs. These are the pinned
    /// dispatcher cases, kept literal here so the guard fails if a
    /// production constant is renamed without a behavior change.
    const MYROOM_STATUS_BADGE_CODE: u32 = 0x1520_3034;
    const MYROOM_MY_BAG_TAB_CODE: u32 = 0x1560_0045;
    const MYROOM_PRESENT_BOX_TAB_CODE: u32 = 0x1560_0046;

    /// Pinned exe geometry from `docs/myroom.md` (#369): the baked
    /// STATUS badge and the STATUS plate it swaps in.
    const STATUS_BADGE_RECT: Rect = Rect {
        x: 147,
        y: 307,
        w: 60,
        h: 23,
    };
    const STATUS_PLATE_RECT: Rect = Rect {
        x: 392,
        y: 22,
        w: 384,
        h: 357,
    };

    /// Click the Room MYROOM tab through the same pointer snapshot a
    /// window queues; the aim comes from the staged `.bnd` control.
    fn enter_myroom_by_click(session: &mut OnlineSession) {
        click_staged(session, Screen::Room, "IDC_BUTTON_SROOM_MYROOM");
        // The windowed frame entry flushes the entry's 5006.
        paint(session);
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::MyRoom),
            "the staged MYROOM tab must mount the avatar room"
        );
    }

    /// Click a staged side control by its dispatcher code. The centre
    /// comes from the mounted `.bnd` rect, never from a test literal.
    fn click_staged_side_code(session: &mut OnlineSession, code: u32) -> (i32, i32) {
        let rect = session
            .game_mut()
            .staged_side_control_rect(code)
            .unwrap_or_else(|| panic!("no staged MyRoom control for {code:#x}"));
        let centre = rect_centre(rect);
        session.ingest_snapshot(&InputSnapshot::click_at(centre.0, centre.1));
        centre
    }

    /// Changed pixels inside one staged rectangle, so a guard proves
    /// the repaint landed where the player sees the behavior.
    /// Pixels of one exact tone inside a rect. A pinned notice fills its
    /// host control's rect with that tone, so a zero count proves the
    /// press painted no notice over the plate.
    fn tone_pixels_in_rect(frame: &[u32], rect: Rect, tone: u32) -> usize {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let left = usize::try_from(rect.x).expect("rect left fits usize");
        let top = usize::try_from(rect.y).expect("rect top fits usize");
        let columns = usize::try_from(rect.w).expect("rect width fits usize");
        let rows = usize::try_from(rect.h).expect("rect height fits usize");
        (top..top + rows)
            .flat_map(|y| (left..left + columns).map(move |x| y * width + x))
            .filter(|index| (frame[*index] & 0x00ff_ffff) == (tone & 0x00ff_ffff))
            .count()
    }

    fn changed_pixels_in_rect(before: &[u32], after: &[u32], rect: Rect) -> usize {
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

    /// Paint at explicit times so a static face cannot pass on one
    /// lucky frame (owner self-verify rule, `docs/rig-runbook.md`).
    fn paint_at_frame(session: &mut OnlineSession, now_ms: u64) -> Vec<u32> {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let height = usize::try_from(NATIVE_HEIGHT).expect("native height fits usize");
        let mut buf = vec![0u32; width * height];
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

    /// Counts every backend emission: neither MyRoom arm owns a cue.
    struct CueCountBackend {
        inner: NullBackend,
        calls: Rc<RefCell<u64>>,
    }

    impl AudioBackend for CueCountBackend {
        fn play_pcm(&mut self, pcm: &PcmSamples) -> Result<(), o2jam_audio::AudioError> {
            *self.calls.borrow_mut() += 1;
            self.inner.play_pcm(pcm)
        }

        fn play_key(&mut self, pcm: &PcmSamples, gain: f32) -> Result<(), o2jam_audio::AudioError> {
            *self.calls.borrow_mut() += 1;
            self.inner.play_key(pcm, gain)
        }

        fn set_scene_bgm(
            &mut self,
            pcm: Option<&PcmSamples>,
            repeat: bool,
        ) -> Result<(), o2jam_audio::AudioError> {
            *self.calls.borrow_mut() += 1;
            self.inner.set_scene_bgm(pcm, repeat)
        }

        fn samples_played(&self) -> u64 {
            self.inner.samples_played()
        }
    }

    /// Attach a cue counter after side entry and settle one frame so
    /// the backend swap itself is not counted as a click effect.
    fn attach_cue_counter(session: &mut OnlineSession) -> Rc<RefCell<u64>> {
        let calls = Rc::new(RefCell::new(0));
        session.game_mut().with_audio(
            Box::new(CueCountBackend {
                inner: NullBackend::new(),
                calls: Rc::clone(&calls),
            }),
            std::collections::HashMap::new(),
        );
        paint(session);
        calls
    }

    /// The two #180 legs share one fake gateway shape. Serializing
    /// them keeps a second MyRoom gateway from racing the clock-based
    /// Waiting/Result legs when cargo runs the whole suite in parallel.
    static MYROOM_LIVE_LEG_LOCK: Mutex<()> = Mutex::new(());

    /// #180 T5: the baked STATUS badge click flips the upper-right
    /// face and sends nothing. Statics pin the first-click direction
    /// and the local face write (`FUN_004a3ee0`, file `0xa3ee0`,
    /// `ev_a91d2baf…96d6030`; face helpers `ev_6c8005bd…34ddbb36e10`,
    /// `ev_938054dc…6a4a8301ae4ee6c58e3`,
    /// `ev_edb8ac9c…9087870322800e94a317b0e5e8`). The face-flag writer
    /// and the alternation rule stay OPEN: next step is a two-click
    /// qualified capture plus a watch on writes to the control's `+0x60`.
    /// The live-4 pack cited in `docs/myroom.md` supplies the observed
    /// Inventory -> STATUS -> Inventory round trip.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot (splash Menu edge)
    ///   -> staged emblem click -> Screen::Channel -> staged row click -> Screen::Room
    ///   -> click_staged(Screen::Room, IDC_BUTTON_SROOM_MYROOM) -> visit_side(MyRoom)
    ///   -> GameLoop::ingest_snapshot -> ScreenGame::click_myroom_side(0x15203034)
    ///   -> MyRoomAction::ToggleStatusBadge -> ScreenGame::show_myroom_panel
    ///   -> ScreenGame::paint_at -> paint_side -> staged status plate.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_click_on_the_baked_status_badge_opens_the_status_plate_from_boot() {
        let _leg_guard = MYROOM_LIVE_LEG_LOCK.lock().expect("MyRoom leg lock");
        if !archives_present() {
            println!("SKIP live_click_on_the_baked_status_badge_opens_the_status_plate_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        enter_myroom_by_click(&mut session);
        wait_for_enter_shop(&gateway.reports, "IDC_BUTTON_SROOM_MYROOM");
        let cue_calls = attach_cue_counter(&mut session);
        let cue_baseline = *cue_calls.borrow();

        assert_eq!(
            session.game_mut().myroom().panel(),
            MyRoomPanel::Inventory,
            "live entry opens the exe's Inventory face"
        );
        let badge_rect = session
            .game_mut()
            .staged_side_control_rect(MYROOM_STATUS_BADGE_CODE)
            .expect("STATE_MYROOM stages the INVENTORY control");
        assert_eq!(badge_rect, STATUS_BADGE_RECT, "bnd rect matches the pin");
        let plate_rect = session
            .game_mut()
            .staged_side_control_rect(0x1550_0036)
            .expect("STATE_MYROOM stages the USERINFO plate");
        assert_eq!(plate_rect, STATUS_PLATE_RECT, "bnd rect matches the pin");

        let before = paint_frame(&mut session);
        let aim = click_staged_side_code(&mut session, MYROOM_STATUS_BADGE_CODE);
        assert_eq!(aim, (177, 318), "the logged exe click lands on the badge");
        assert_eq!(
            session.game_mut().myroom().panel(),
            MyRoomPanel::Status,
            "the badge press must flip the face"
        );
        assert!(
            !session.game_mut().has_pending_equip_send(),
            "the badge is not the equip-apply control"
        );
        let after = paint_frame(&mut session);
        assert!(
            changed_pixels_in_rect(&before, &after, STATUS_PLATE_RECT) > 0,
            "the status plate must ink the pinned rect"
        );
        assert!(
            changed_pixels_in_rect(&before, &after, STATUS_BADGE_RECT) > 0,
            "the INVENTORY body must replace the baked badge"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the face flip sends no wire frame: {:?}",
            observed(&gateway.reports)
        );
        assert_eq!(
            *cue_calls.borrow(),
            cue_baseline,
            "the face flip queues no backend cue"
        );
        for now_ms in [0, 20_000, 50_000] {
            let sampled = paint_at_frame(&mut session, now_ms);
            assert!(
                changed_pixels_in_rect(&before, &sampled, STATUS_PLATE_RECT) > 0,
                "the status plate still inks its rect at {now_ms} ms"
            );
            assert!(
                changed_pixels_in_rect(&before, &sampled, STATUS_BADGE_RECT) > 0,
                "the INVENTORY body still inks its rect at {now_ms} ms"
            );
        }

        click_staged_side_code(&mut session, MYROOM_STATUS_BADGE_CODE);
        assert_eq!(
            session.game_mut().myroom().panel(),
            MyRoomPanel::Inventory,
            "the second badge press restores the baked STATUS label"
        );
        let round_trip = paint_frame(&mut session);
        assert_eq!(
            changed_pixels_in_rect(&before, &round_trip, STATUS_PLATE_RECT),
            0,
            "the round trip restores the entry plate pixels"
        );
        finish(session, gateway.server);
    }

    /// #180 T6: PRESENT BOX and MY BAG are a reversible local tab.
    /// The exe dispatcher writes tab word `0x779924` (MY BAG 0, PRESENT
    /// BOX 1) with no wire send (`FUN_004a3ee0`, file `0xa3ee0`,
    /// `ev_a91d2baf…96d6030`); `FUN_004a8ba0` (file `0xa8ba0`,
    /// `ev_0da46dd8…d45cd4daf7`) applies that word to the staged rows.
    /// The old `8515a7e5…` reading was backwards (#915 story 9).
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot (splash Menu edge)
    ///   -> staged emblem click -> Screen::Channel -> staged row click -> Screen::Room
    ///   -> click_staged(Screen::Room, IDC_BUTTON_SROOM_MYROOM) -> visit_side(MyRoom)
    ///   -> GameLoop::ingest_snapshot -> ScreenGame::click_myroom_side(0x15600046)
    ///     -> ShowGiftTab -> paint_side -> gift rows
    ///   -> GameLoop::ingest_snapshot -> ScreenGame::click_myroom_side(0x15600045)
    ///     -> ShowBagTab -> paint_side -> bag rows and badge frame 1.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot() {
        let _leg_guard = MYROOM_LIVE_LEG_LOCK.lock().expect("MyRoom leg lock");
        if !archives_present() {
            println!("SKIP my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        enter_myroom_by_click(&mut session);
        wait_for_enter_shop(&gateway.reports, "IDC_BUTTON_SROOM_MYROOM");
        let cue_calls = attach_cue_counter(&mut session);
        let cue_baseline = *cue_calls.borrow();

        assert_eq!(
            session.game_mut().myroom().lower_tab(),
            MyRoomLowerTab::Bag,
            "live entry opens MY BAG"
        );
        let bag_cell = session
            .game_mut()
            .staged_side_control_rect(0x1560_0023)
            .expect("STATE_MYROOM stages MYBAGITEM1");
        let gift_cell = session
            .game_mut()
            .staged_side_control_rect(0x1501_c04a)
            .expect("STATE_MYROOM stages GIFTBOX_EX1");
        let on_bag = paint_frame(&mut session);

        click_staged_side_code(&mut session, MYROOM_PRESENT_BOX_TAB_CODE);
        assert_eq!(
            session.game_mut().myroom().lower_tab(),
            MyRoomLowerTab::Gifts
        );
        let on_gift = paint_frame(&mut session);
        assert!(
            changed_pixels_in_rect(&on_bag, &on_gift, bag_cell) > 0,
            "the bag grid must disappear under PRESENT BOX"
        );
        assert!(
            changed_pixels_in_rect(&on_bag, &on_gift, gift_cell) > 0,
            "the gift rows must appear under PRESENT BOX"
        );

        click_staged_side_code(&mut session, MYROOM_MY_BAG_TAB_CODE);
        assert_eq!(
            session.game_mut().myroom().lower_tab(),
            MyRoomLowerTab::Bag,
            "MY BAG must close the present box"
        );
        let back_on_bag = paint_frame(&mut session);
        assert_eq!(
            changed_pixels_in_rect(&on_bag, &back_on_bag, bag_cell),
            0,
            "the bag grid returns to the boot pixels"
        );
        assert_eq!(
            changed_pixels_in_rect(&on_bag, &back_on_bag, gift_cell),
            0,
            "the gift rows are hidden again"
        );

        click_staged_side_code(&mut session, MYROOM_PRESENT_BOX_TAB_CODE);
        assert_eq!(
            session.game_mut().myroom().lower_tab(),
            MyRoomLowerTab::Gifts
        );
        let gift_again = paint_frame(&mut session);
        assert_eq!(
            changed_pixels_in_rect(&on_gift, &gift_again, gift_cell),
            0,
            "the second PRESENT BOX press restores the gift face"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "both tabs stay local: {:?}",
            observed(&gateway.reports)
        );
        assert_eq!(
            *cue_calls.borrow(),
            cue_baseline,
            "neither tab queues a backend cue"
        );
        for now_ms in [0, 20_000, 50_000] {
            let sampled = paint_at_frame(&mut session, now_ms);
            assert!(
                changed_pixels_in_rect(&on_bag, &sampled, bag_cell) > 0,
                "the gift face still hides the bag cell at {now_ms} ms"
            );
            assert!(
                changed_pixels_in_rect(&on_bag, &sampled, gift_cell) > 0,
                "the gift face still inks the gift cell at {now_ms} ms"
            );
        }
        finish(session, gateway.server);
    }

    /// Packed core colors of the archive's green `₩` and gold `G`
    /// glyphs (RGB555 words `0x3706` and `0x7F20`, pinned by the
    /// `live_stage_inks_the_shop_price_row_with_archive_sprite_glyphs`
    /// count guard). Only these two distinctive colors are counted; a
    /// broad atlas-color set also matches the cart art.
    fn shop_price_prefix_colors() -> HashSet<u32> {
        [0x3706u16, 0x7F20]
            .iter()
            .map(|word| {
                let (red, green, blue) = o2jam_file::rgb555_to_rgb888(*word);
                pack_xrgb(red, green, blue)
            })
            .collect()
    }

    /// Count pixels whose color can only come from the price sprite
    /// atlases inside one staged price cell.
    fn price_ink_pixels(frame: &[u32], rect: Rect, colors: &HashSet<u32>) -> usize {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let left = usize::try_from(rect.x).expect("rect left fits usize");
        let top = usize::try_from(rect.y).expect("rect top fits usize");
        let columns = usize::try_from(rect.w).expect("rect width fits usize");
        let rows = usize::try_from(rect.h).expect("rect height fits usize");
        (top..top + rows)
            .flat_map(|y| (left..left + columns).map(move |x| y * width + x))
            .filter(|index| colors.contains(&frame[*index]))
            .count()
    }

    /// Boot -> Room -> Item Shop -> ITEMBUY row pick, then three
    /// explicit paint clocks on the cart face. This is the live
    /// confirmation leg for #937 and #939: the entry frame first
    /// proves the price atlases really ink the cloned cells, then the
    /// cart frame must leave them dark and keep the alarm popup body
    /// off (white `...` at the pinned `(630,560)` probe).
    ///
    /// Exe pins: `FUN_0x4a21a0` writes card prices only for face words
    /// `+0x168 == 0` and `+0x144 != 0` (`ev_bec61aed…`, file `0xa21a0`);
    /// shop entry calls `FUN_0x42f5a0(3)` on `0x145000b9 + index`
    /// (`ev_1b078fdd…`), frame 0 selects surface `-1`
    /// (`ev_68329752…`).
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online ->
    ///   connect::connect_and_login_with_transport ->
    ///   assemble_online_session -> OnlineSession::stage_live_art ->
    ///   stage_interface_scenes -> stage_state(State::Shop) ->
    ///   stage_shop_baked_chrome (BA body detached) ->
    ///   GameLoop::ingest_snapshot -> ScreenGame::click_room_control ->
    ///   visit_side(Shop) -> ScreenGame::click_shop ->
    ///   ShopState::apply_action -> ShopPanel::ShoppingBag ->
    ///   ScreenGame::paint_at -> ScreenGame::paint_side ->
    ///   paint_shop_board -> ShopPriceFace::for_panel ->
    ///   paint_shop_featured_captions (price rows skipped).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_cart_face_keeps_set_item_prices_dark_and_the_alarm_popup_bodyless_from_boot() {
        if !archives_present() {
            println!("SKIP live_cart_face_keeps_set_item_prices_dark_and_the_alarm_popup_bodyless_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        if let Some(source) = o2jam_shell::read_installed_avatar(&install_root()) {
            session.game_mut().set_decoded_avatar_source(&source);
            session
                .game_mut()
                .stage_exe_item_shop_catalog(source.table());
        }
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let itemshop = &room_top_tabs()[1];
        assert_tab_aim_is_staged(&mut session, itemshop);
        session.ingest_snapshot(&InputSnapshot::click_at(itemshop.aim.0, itemshop.aim.1));
        assert_eq!(session.game_mut().side(), Some(SideScreen::Shop));
        // The 5006 entry frame is certified by the sibling shop legs;
        // this one pins paint, so no timed gateway wait (its socket has
        // a 5 s read timeout that trips under a loaded suite).
        drop(painted_frame(&mut session));
        assert!(
            session.game_mut().shop_entry_catalog(),
            "the live state-3 landing mounted the featured cards"
        );

        let colors = shop_price_prefix_colors();
        let price_rects = session
            .game_mut()
            .staged_side_control_rects(SHOP_SET_PRICE_CODE);
        assert!(
            price_rects.len() >= 3,
            "the v6 pair pins at least three uncovered price cells"
        );
        let entry_frame = paint_at_frame(&mut session, 0);
        let entry_ink: usize = price_rects
            .iter()
            .map(|rect| price_ink_pixels(&entry_frame, *rect, &colors))
            .sum();
        assert!(
            entry_ink > 0,
            "the entry face must really ink the sprite price rows"
        );

        click_staged_shop_control(&mut session, SHOP_ITEMBUY_FIRST_CODE, SHOP_CHILD_ORIGIN_Y);
        assert_eq!(
            session.game_mut().shop_panel(),
            ShopPanel::ShoppingBag,
            "ITEMBUY1 opens the cart face"
        );
        // A second checked row keeps the cart face armed while the
        // browse scroll below repaints the live surface.
        click_staged_shop_control(
            &mut session,
            SHOP_ITEMBUY_FIRST_CODE + 1,
            SHOP_CHILD_ORIGIN_Y,
        );
        assert_eq!(session.game_mut().shop_cart().len(), 2);

        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits a frame index");
        let mut previous = paint_at_frame(&mut session, 0);
        let mut previous_browse = shop_browse_pixels(&mut session);
        for (step, now_ms) in [20_000, 50_000].iter().enumerate() {
            let scroll_code = if step % 2 == 0 {
                SHOP_SCROLL_RIGHT_CODE
            } else {
                SHOP_SCROLL_LEFT_CODE
            };
            click_staged_shop_control(&mut session, scroll_code, 0);
            assert_eq!(session.game_mut().shop_panel(), ShopPanel::ShoppingBag);
            let browse = shop_browse_pixels(&mut session);
            assert!(
                changed_pixels(&previous_browse, &browse) > 0,
                "the live browse face repaints at {now_ms} ms"
            );
            previous_browse = browse;
            let frame = paint_at_frame(&mut session, *now_ms);
            assert!(
                changed_pixels(&previous, &frame) > 0,
                "the cart face repaints at {now_ms} ms"
            );
            for rect in &price_rects {
                assert_eq!(
                    price_ink_pixels(&frame, *rect, &colors),
                    0,
                    "cart face leaves staged price cell {rect:?} dark at {now_ms} ms"
                );
            }
            assert_ne!(
                frame[560 * width + 630],
                pack_xrgb(255, 255, 255),
                "the alarm popup body stays off at (630,560) and {now_ms} ms"
            );
            previous = frame;
        }
        finish(session, gateway.server);
    }

    /// Boot gateway with two differently addressed 3012 chat rows in the
    /// 3003 answer. The rows arrive on the socket, not through a seam.
    fn spawn_chat_tabs_gateway(joined: o2jam_net::JoinedRoom) -> LiveLegGateway {
        let (reported, reports) = mpsc::channel();
        let (join_written_tx, join_answer_written) = mpsc::channel();
        let (port, server) = fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            stream
                .write_all(
                    &AuthResponse {
                        result_code: 0,
                        tail: vec![],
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
                                result_code: 0,
                                room: Some(joined.clone()),
                            }
                            .encode(),
                        )
                        .unwrap();
                    for (sender, text, seat) in [("host", "host row", 0), ("peer", "peer row", 1)] {
                        let row = o2jam_net::rooms::WaitingUserMessage {
                            sender: sender.to_owned(),
                            content: text.as_bytes().to_vec(),
                            member_id: seat,
                        };
                        stream.write_all(&row.encode()).unwrap();
                    }
                    join_written_tx.send(()).unwrap();
                }
                reported.send(frame).unwrap();
            }
        });
        LiveLegGateway {
            port,
            reports,
            join_answer_written,
            server,
        }
    }

    /// One staged Waiting placement's native rect, read from the same
    /// `.bnd` window live boot mounted.
    fn staged_waiting_rect(session: &mut OnlineSession, id: &str) -> Rect {
        session
            .game_mut()
            .scene_placements(Screen::Waiting)
            .iter()
            .find(|placed| placed.id == id)
            .unwrap_or_else(|| panic!("Waiting does not stage {id}"))
            .rect
    }

    /// Pixels where the four tab faces and the received rows manifest.
    fn paint_chat_tab_regions(session: &mut OnlineSession) -> (Vec<u32>, Vec<u32>) {
        let frame = paint_frame(session);
        let tabs: Vec<u32> = [
            "IDC_BUTTON_SWAIT_CHAT_ALL",
            "IDC_BUTTON_SWAIT_CHAT_FRIEND",
            "IDC_BUTTON_SWAIT_CHAT_GUILD",
            "IDC_BUTTON_SWAIT_CHAT_WHISPER",
        ]
        .iter()
        .flat_map(|id| {
            let rect = staged_waiting_rect(session, id);
            staged_rect_pixels_from(&frame, rect)
        })
        .collect();
        let rows =
            staged_rect_pixels_from(&frame, staged_waiting_rect(session, "IDC_LIST_SWAIT_CHAT"));
        (tabs, rows)
    }

    /// Type one live raw-key sequence through the same route a window
    /// uses; every text event arrives before its queued edge.
    fn type_live_keys(session: &mut OnlineSession, keymap: &mut Keymap, keys: &[(KeyCode, &str)]) {
        for (code, text) in keys {
            let _ = route_raw_key(session, keymap, *code, Some(text));
        }
    }

    /// #916 Waiting ords 13-16: a tab click picks the next send
    /// destination, not a received-row filter. Exe pin `FUN_004b7c60`
    /// (file `0xb760`, dossier `ev_556285166f4768fb4190c8b3f6f2089b830a2022a93119727e7a61f31358ac6a`)
    /// lights one tab through `FUN_0048c810` and leaves the incoming
    /// list `0x1680002b` alone (`FUN_004bb6c0`). `FUN_004b8d00` reads
    /// mode 3 to pick the whisper target (file `0xb8f4b`).
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot (splash, emblem,
    ///   room row, staged Waiting tab rects) -> ScreenGame::click_waiting_button
    ///   -> ChatState::select_waiting_send_mode -> paint_waiting_chat_tabs
    ///   (one lit face) and paint_waiting_chat (both wire rows stay in the
    ///   staged LIST rect); then route_key_event -> ScreenGame::text_input
    ///   -> push_chat_char -> ChatState::type_whisper_prompt_char ->
    ///   ScreenGame::confirm_whisper_prompt -> GameLoop::ingest_snapshot ->
    ///   OnlineSession::confirm_waiting -> flush_chat_action ->
    ///   flush_chat_for_mode -> flush_chat_whisper -> C2S 2017.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_waiting_chat_tabs_keep_addressed_rows_and_send_with_the_selected_mode_from_boot() {
        use o2jam_net::rooms::SendWhisper;

        if !archives_present() {
            println!("SKIP live_waiting_chat_tabs_keep_addressed_rows_and_send_with_the_selected_mode_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_chat_tabs_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);

        for _ in 0..MAX_SCREEN_PAINTS {
            if session.game_mut().waiting_chat().len() == 2 {
                break;
            }
            paint(&mut session);
        }
        assert_eq!(
            session.game_mut().waiting_chat().len(),
            2,
            "both 3012 rows must arrive before any tab is pressed"
        );
        let (all_tabs, all_rows) = paint_chat_tab_regions(&mut session);
        while gateway.reports.try_recv().is_ok() {}
        let cue_calls = attach_cue_counter(&mut session);
        let cue_baseline = *cue_calls.borrow();

        for (code, expected, label) in [
            (0x1620_100F, ChatSendMode::Friend, "FRIEND"),
            (0x1620_1010, ChatSendMode::Guild, "GUILD"),
            (0x1620_1011, ChatSendMode::Whisper, "WHISPER"),
        ] {
            let (x, y) = staged_code_centre(&mut session, Screen::Waiting, code);
            session.ingest_snapshot(&InputSnapshot::click_at(x, y));
            assert_eq!(
                session.game_mut().waiting_send_mode(),
                expected,
                "{label} click"
            );
            assert_eq!(
                session.game_mut().waiting_chat().len(),
                2,
                "{label} must not clear the received rows"
            );
            let (tabs, rows) = paint_chat_tab_regions(&mut session);
            assert_eq!(
                changed_pixels(&all_rows, &rows),
                0,
                "{label} must keep both rows"
            );
            assert!(
                changed_pixels(&all_tabs, &tabs) > 0,
                "{label} must light its own tab"
            );
        }
        assert!(
            session.game_mut().whisper_prompt_open(),
            "WHISPER posts the local nickname prompt"
        );
        assert!(
            matches!(
                gateway.reports.try_recv(),
                Err(std::sync::mpsc::TryRecvError::Empty)
            ),
            "tab clicks must send no wire frame"
        );
        assert_eq!(*cue_calls.borrow(), cue_baseline, "tabs queue no audio cue");

        // The prompt owns typing until its staged OK; then a plain
        // draft goes out as 2017 to the typed nickname.
        let mut keymap = Keymap::new();
        type_live_keys(
            &mut session,
            &mut keymap,
            &[
                (KeyCode::KeyP, "p"),
                (KeyCode::KeyE, "e"),
                (KeyCode::KeyE, "e"),
                (KeyCode::KeyR, "r"),
            ],
        );
        assert_eq!(session.game_mut().whisper_prompt_target(), "peer");
        let _ = route_raw_key(&mut session, &mut keymap, KeyCode::Enter, None);
        assert_eq!(session.game_mut().whisper_recipient(), Some("peer"));
        type_live_keys(
            &mut session,
            &mut keymap,
            &[
                (KeyCode::KeyP, "p"),
                (KeyCode::KeyI, "i"),
                (KeyCode::KeyN, "n"),
                (KeyCode::KeyG, "g"),
            ],
        );
        let _ = route_raw_key(&mut session, &mut keymap, KeyCode::Enter, None);
        let whisper_body = wait_for_opcode(&gateway.reports, Request::SendWhisper.id());
        let whisper = SendWhisper::decode_body(&whisper_body).unwrap();
        assert_eq!(
            whisper.recipient, "peer",
            "mode 3 must address the prompt target"
        );
        assert_eq!(whisper.content, "ping");

        // ALL returns to the room send; the received rows survive both
        // sends and every tab face stays fixed across painted time.
        let (x, y) = staged_code_centre(&mut session, Screen::Waiting, 0x1620_100E);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(session.game_mut().waiting_send_mode(), ChatSendMode::Room);
        type_live_keys(
            &mut session,
            &mut keymap,
            &[
                (KeyCode::KeyR, "r"),
                (KeyCode::KeyO, "o"),
                (KeyCode::KeyO, "o"),
                (KeyCode::KeyM, "m"),
            ],
        );
        let _ = route_raw_key(&mut session, &mut keymap, KeyCode::Enter, None);
        let room_body = wait_for_opcode(&gateway.reports, 3011);
        assert_eq!(room_body, b"room".to_vec());
        assert_eq!(session.game_mut().waiting_chat().len(), 2);

        let list_rect = staged_waiting_rect(&mut session, "IDC_LIST_SWAIT_CHAT");
        for now_ms in [0, 20_000, 50_000] {
            let sampled = paint_at_frame(&mut session, now_ms);
            let rows = staged_rect_pixels_from(&sampled, list_rect);
            assert_eq!(
                changed_pixels(&all_rows, &rows),
                0,
                "both received rows stay painted at {now_ms} ms"
            );
        }
        finish(session, gateway.server);
    }

    /// Absolute native rects of the MESSAGE sheet's two buttons, read
    /// from the same staged `Dialog_Question1.bnd` placements the
    /// painter and click router consume.
    fn message_button_rects(session: &mut OnlineSession) -> [Rect; 2] {
        let art = session
            .game_mut()
            .question1_dialog_art()
            .expect("live boot stages the MESSAGE sheet");
        let origin = dialog_origin(&art.placements);
        [QUIT_OK_CODE, QUIT_CANCEL_CODE].map(|code| {
            let placed = art
                .placements
                .iter()
                .find(|placed| placed.code == code)
                .unwrap_or_else(|| panic!("MESSAGE sheet does not stage {code:#X}"));
            Rect {
                x: origin.0 + placed.rect.x,
                y: origin.1 + placed.rect.y,
                w: placed.rect.w,
                h: placed.rect.h,
            }
        })
    }

    /// The plate baked into `Dialog_Question1.ojs`, painted on its
    /// own so the expected rest pixels never come from the button
    /// bodies the fix withholds.
    fn baked_message_button_pixels(session: &mut OnlineSession, rect: Rect) -> Vec<u32> {
        let art = session
            .game_mut()
            .question1_dialog_art()
            .expect("live boot stages the MESSAGE sheet");
        let backdrop = art
            .placements
            .iter()
            .find(|placed| {
                placed
                    .sprite
                    .as_deref()
                    .is_some_and(|sprite| sprite.starts_with("Dialog_"))
            })
            .expect("MESSAGE sheet stages its backdrop");
        let sprite = backdrop.sprite.as_deref().expect("backdrop names a sprite");
        let figure = art
            .figures
            .get(sprite)
            .unwrap_or_else(|| panic!("MESSAGE backdrop figure {sprite} decodes"));
        let mut baked = vec![
            0u32;
            usize::try_from(NATIVE_WIDTH).expect("width fits usize")
                * usize::try_from(NATIVE_HEIGHT).expect("height fits usize")
        ];
        figure.paint_scaled_anchors(
            &mut o2jam_render::Frame {
                buf: &mut baked,
                w: usize::try_from(NATIVE_WIDTH).expect("width fits usize"),
                h: usize::try_from(NATIVE_HEIGHT).expect("height fits usize"),
            },
            0,
            0,
            usize::try_from(NATIVE_WIDTH).expect("width fits usize"),
            usize::try_from(NATIVE_HEIGHT).expect("height fits usize"),
        );
        staged_rect_pixels_from(&baked, rect)
    }

    /// Button faces whose pixels differ from the baked plate by more
    /// than one percent of the staged rect. Blue body art covers the
    /// whole rect, so the current defect is far above this allowance.
    fn assert_baked_message_face(painted: &[u32], baked: &[u32], label: &str) {
        let mismatches = painted
            .iter()
            .zip(baked)
            .filter(|(painted, baked)| painted != baked)
            .count();
        let allowance = painted.len().div_ceil(100);
        assert!(
            mismatches <= allowance,
            "{label} keeps the baked gray rest face: {mismatches} mismatches, allowance {allowance}"
        );
    }

    /// #938 T12. The exe's `FUN_0x4346f0` sheet setup (`ev_adfd8d48…`)
    /// places `Dialog_Question1` and routes OK/CANCEL; `FUN_0x42ff30`
    /// (`ev_f880d925…`) only offsets x/y. No rest-frame write exists,
    /// so the baked gray plate in `Dialog_Question1.ojs` is the rest
    /// face. Both `Question1_OK.ojs` and `Question1_Cancel.ojs` hold
    /// two blue records; neither holds a gray frame. Live chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> stage_live_scenes (before the socket connects) ->
    ///   assemble_online_session ->
    ///   GameLoop::ingest_snapshot (splash, emblem, room row, ITEMSHOP,
    ///   ITEMBUY1, BUYITEM) -> ScreenGame::click_shop ->
    ///   ShopAction::CartBuy -> shop_charge_confirm_open -> paint_side ->
    ///   paint_shop_charge_confirm -> paint_dialog_scene ->
    ///   paint_dialog_frame_states.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn the_message_sheet_rest_face_keeps_the_baked_gray_buttons() {
        if !archives_present() {
            println!("SKIP the_message_sheet_rest_face_keeps_the_baked_gray_buttons: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let itemshop = &room_top_tabs()[1];
        assert_tab_aim_is_staged(&mut session, itemshop);
        session.ingest_snapshot(&InputSnapshot::click_at(itemshop.aim.0, itemshop.aim.1));
        assert_eq!(session.game_mut().side(), Some(SideScreen::Shop));
        paint(&mut session);
        wait_for_enter_shop(&gateway.reports, itemshop.id);
        while gateway.reports.try_recv().is_ok() {}
        let cue_calls = attach_cue_counter(&mut session);
        let cue_baseline = *cue_calls.borrow();

        click_staged_shop_control(&mut session, SHOP_ITEMBUY_FIRST_CODE, SHOP_CHILD_ORIGIN_Y);
        assert!(
            !session.game_mut().shop_cart().is_empty(),
            "the staged ITEMBUY row must check a good into the cart"
        );
        click_staged_shop_control(&mut session, SHOP_BUYITEM_CODE, 0);
        assert!(
            session.game_mut().shop_charge_confirm_open(),
            "BUYITEM must post the native MESSAGE sheet"
        );

        let buttons = message_button_rects(&mut session);
        let baked: Vec<Vec<u32>> = buttons
            .iter()
            .map(|rect| baked_message_button_pixels(&mut session, *rect))
            .collect();
        let rest = paint_frame(&mut session);
        for ((label, rect), plate) in ["OK", "CANCEL"].into_iter().zip(buttons).zip(&baked) {
            assert_baked_message_face(&staged_rect_pixels_from(&rest, rect), plate, label);
        }

        let ok_centre = rect_centre(buttons[0]);
        session.ingest_snapshot(&InputSnapshot::motion_to(ok_centre.0, ok_centre.1));
        let hovered = paint_frame(&mut session);
        assert!(
            changed_pixels_in_rect(&rest, &hovered, buttons[0]) > 0,
            "hover still repaints the OK body through paint_dialog_frame_states"
        );
        assert_eq!(
            changed_pixels_in_rect(&rest, &hovered, buttons[1]),
            0,
            "hovering OK leaves the CANCEL rest plate alone"
        );
        session.ingest_snapshot(&InputSnapshot::motion_to(10, 10));
        let rest_again = paint_frame(&mut session);
        assert_eq!(
            changed_pixels_in_rect(&rest, &rest_again, buttons[0]),
            0,
            "leaving the button restores the rest plate"
        );
        for now_ms in [0, 20_000, 50_000] {
            let sampled = paint_at_frame(&mut session, now_ms);
            for ((label, rect), plate) in ["OK", "CANCEL"].into_iter().zip(buttons).zip(&baked) {
                assert_baked_message_face(
                    &staged_rect_pixels_from(&sampled, rect),
                    plate,
                    &format!("{label} at {now_ms} ms"),
                );
            }
        }
        assert_eq!(
            *cue_calls.borrow(),
            cue_baseline,
            "the local MESSAGE sheet queues no audio cue"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the BUYITEM sheet sends no buy wire"
        );
        finish(session, gateway.server);
    }

    /// Wallet leg wire ids. The 5028/5029 pair is the observed BACK
    /// refresh; 5000/5001 is the repo's reply probe for the purchase
    /// wallet prefix. No opcode is invented for a player action.
    const WALLET_REFRESH_REQUEST: u16 = 5028;
    const WALLET_REFRESH_ANSWER: u16 = 5029;
    const SHOP_PURCHASE_PROBE: u16 = 5000;
    const SHOP_PURCHASE_ANSWER: u16 = 5001;

    /// Wall-clock bound for one scripted wallet answer. Long enough for
    /// a loaded gateway thread, short enough that a missing reply fails
    /// the leg instead of hanging it (#1155).
    const WALLET_ANSWER_TIMEOUT: Duration = Duration::from_secs(10);

    /// Boot answers shared by every live leg: authorization, channel
    /// list, channel login, room list. Kept separate from the wallet
    /// script so each helper has one reason to change.
    fn answer_wallet_leg_boot(stream: &mut TcpStream) {
        assert_eq!(read_frame(stream).id, Request::Authorize.id());
        stream
            .write_all(
                &AuthResponse {
                    result_code: 0,
                    tail: vec![],
                }
                .encode(),
            )
            .unwrap();
        assert_eq!(read_frame(stream).id, Request::GetChannelList.id());
        stream
            .write_all(
                &ChannelList {
                    channels: vec![channel_row()],
                }
                .encode(),
            )
            .unwrap();
        assert_eq!(read_frame(stream).id, Request::ChannelLogin.id());
        stream
            .write_all(
                &ChannelLoginResponse {
                    result_code: 0,
                    restricted: Some(false),
                }
                .encode(),
            )
            .unwrap();
        assert_eq!(read_frame(stream).id, Request::GetChannelInfo.id());
        stream
            .write_all(
                &RoomList {
                    rooms: vec![room_row()],
                }
                .encode(),
            )
            .unwrap();
    }

    /// Scripted replies after boot: one 3003, two 5029 wallet snapshots
    /// after their 5028 requests, and one 5001 with distinct prefix
    /// words for the field-index probe. Every wallet write signals the
    /// shared channel so the leg never races the gateway thread (#1155).
    struct WalletReplyScript {
        joined: o2jam_net::JoinedRoom,
        refreshes: std::vec::IntoIter<(i32, i32)>,
        purchase_prefix: [i32; 4],
        purchase_answered: bool,
        join_answer: mpsc::Sender<()>,
        wallet_answer_signal: mpsc::Sender<()>,
    }

    impl WalletReplyScript {
        fn answer(&mut self, stream: &mut TcpStream, frame: &Frame) {
            match frame.id {
                id if id == Request::JoinWaiting.id() => {
                    stream
                        .write_all(
                            &JoinRoomResponse {
                                result_code: 0,
                                room: Some(self.joined.clone()),
                            }
                            .encode(),
                        )
                        .unwrap();
                    self.join_answer.send(()).unwrap();
                }
                WALLET_REFRESH_REQUEST => {
                    let (gem, cash_point) = self
                        .refreshes
                        .next()
                        .expect("scripted gateway has another 5029");
                    let mut body = Vec::with_capacity(8);
                    body.extend_from_slice(&gem.to_le_bytes());
                    body.extend_from_slice(&cash_point.to_le_bytes());
                    stream
                        .write_all(&encode_frame(WALLET_REFRESH_ANSWER, &body))
                        .unwrap();
                    self.wallet_answer_signal.send(()).unwrap();
                }
                SHOP_PURCHASE_PROBE if !self.purchase_answered => {
                    stream
                        .write_all(&encode_frame(
                            SHOP_PURCHASE_ANSWER,
                            &scripted_purchase_reply_body(self.purchase_prefix),
                        ))
                        .unwrap();
                    self.wallet_answer_signal.send(()).unwrap();
                    self.purchase_answered = true;
                }
                _ => {}
            }
        }
    }

    /// Gateway with the same boot answers as the other live legs plus
    /// the wallet script. Returns the channel that reports each wallet
    /// write. Appended here instead of changing the shared boot gateway:
    /// sibling lanes own that function this wave.
    fn spawn_wallet_leg_gateway(
        joined: o2jam_net::JoinedRoom,
        refreshes: Vec<(i32, i32)>,
        purchase_prefix: [i32; 4],
    ) -> (LiveLegGateway, Receiver<()>) {
        let (reported, reports) = mpsc::channel();
        let (join_written_tx, join_answer_written) = mpsc::channel();
        let (wallet_written_tx, wallet_answer_written) = mpsc::channel();
        let (port, server) = fake_gateway(move |mut stream| {
            answer_wallet_leg_boot(&mut stream);
            let mut script = WalletReplyScript {
                joined,
                refreshes: refreshes.into_iter(),
                purchase_prefix,
                purchase_answered: false,
                join_answer: join_written_tx,
                wallet_answer_signal: wallet_written_tx,
            };
            while let Some(frame) = read_frame_until_eof(&mut stream) {
                script.answer(&mut stream, &frame);
                reported.send(frame).unwrap();
            }
        });
        (
            LiveLegGateway {
                port,
                reports,
                join_answer_written,
                server,
            },
            wallet_answer_written,
        )
    }

    /// 152-byte purchase reply with distinct prefix words so a staged
    /// cell can identify its source word. The zero tail is the observed
    /// empty-bag shape (`docs/shop.md`), not a new wire format.
    fn scripted_purchase_reply_body(prefix: [i32; 4]) -> Vec<u8> {
        let mut body = vec![0u8; o2jam_net::shop::SYNC_ITEM_PURCHASE_LIVE_REPLY_LEN];
        for (slot, word) in prefix.iter().enumerate() {
            let start = slot * std::mem::size_of::<i32>();
            body[start..start + std::mem::size_of::<i32>()].copy_from_slice(&word.to_le_bytes());
        }
        body
    }

    /// Wait for the gateway's write signal, then repaint until its words
    /// fold into the shared wallet. The signal bounds the thread race;
    /// one wall-clock deadline bounds both stages so a missing answer
    /// fails the leg instead of hanging it (#1155).
    fn paint_until_wallet(
        session: &mut OnlineSession,
        answer_written: &Receiver<()>,
        expected: impl Fn(&o2jam_shell::screens::side::WalletState) -> bool,
        label: &str,
    ) {
        let deadline = Instant::now() + WALLET_ANSWER_TIMEOUT;
        // A queued 5000 probe is sent by a paint. Prime the wire before
        // waiting; otherwise the gateway has no request to answer.
        drop(paint_frame(session));
        wait_for_wallet_reply(answer_written, label, deadline);
        loop {
            drop(paint_frame(session));
            if expected(&session.game_mut().wallet()) {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "wallet {label} never folded within {}s",
                WALLET_ANSWER_TIMEOUT.as_secs()
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Block until the gateway reports one written answer, using only
    /// the time left in the caller's deadline.
    fn wait_for_wallet_reply(signal: &Receiver<()>, label: &str, deadline: Instant) {
        let remaining = deadline.saturating_duration_since(Instant::now());
        match signal.recv_timeout(remaining) {
            Ok(()) => {}
            Err(RecvTimeoutError::Timeout) => panic!(
                "gateway never wrote {label} within {}s",
                WALLET_ANSWER_TIMEOUT.as_secs()
            ),
            Err(RecvTimeoutError::Disconnected) => panic!("gateway closed before {label}"),
        }
    }

    /// Enter the Item Shop through the staged Room tab; all geometry
    /// and input come from the same pointer snapshot the window queues.
    fn enter_item_shop_from_room(session: &mut OnlineSession, aim: (i32, i32)) {
        session.ingest_snapshot(&InputSnapshot::click_at(aim.0, aim.1));
        paint(session);
        assert_eq!(session.game_mut().side(), Some(SideScreen::Shop));
    }

    /// The staged BACK plate leaves the side and queues 5007/5028, the
    /// pair that makes the gateway answer with a wallet snapshot.
    fn leave_item_shop_by_back(session: &mut OnlineSession) {
        let back_code = [
            o2jam_shell::screens::side::SHOP_BACK_CODE,
            o2jam_shell::screens::side::SHOP_STATIC_BACK_CODE,
        ]
        .into_iter()
        .find(|code| session.game_mut().staged_side_control_rect(*code).is_some())
        .expect("STATE_SHOP stages a BACK control");
        click_staged_shop_control(session, back_code, 0);
        paint(session);
        assert_eq!(session.game_mut().side(), None);
    }

    /// Flat native pixels inside one staged wallet cell.
    fn wallet_cell_crop(frame: &[u32], rect: Rect) -> Vec<u32> {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits a frame index");
        let left = usize::try_from(rect.x).expect("cell left fits a frame index");
        let top = usize::try_from(rect.y).expect("cell top fits a frame index");
        let columns = usize::try_from(rect.w).expect("cell width fits a frame index");
        let rows = usize::try_from(rect.h).expect("cell height fits a frame index");
        (top..top + rows)
            .flat_map(|y| (left..left + columns).map(move |x| frame[y * width + x]))
            .collect()
    }

    /// One horizontal band of a wallet crop: the baked letter sits in
    /// the first 40 columns; the digit writer lives after column 45.
    fn wallet_band(crop: &[u32], rect: Rect, from: usize, to: usize) -> Vec<u32> {
        let columns = usize::try_from(rect.w).expect("cell width fits a band index");
        let rows = usize::try_from(rect.h).expect("cell height fits a band index");
        assert!(
            to <= columns && from < to,
            "band {from}..{to} fits the cell"
        );
        (0..rows)
            .flat_map(|row| {
                crop[row * columns + from..row * columns + to]
                    .iter()
                    .copied()
            })
            .collect()
    }

    /// #936 T10: the two shop wallet cells must show only digits from
    /// the folded wire words over the baked G/W letters. Exe pin
    /// (`FUN_0x4a0660`, file `0xa0660`, `ev_13a2300e…`, and
    /// `FUN_0x4a21a0` -> `FUN_0x4a1d30`, files `0xa21a0`/`0xa1d30`,
    /// `ev_45b073c8…`, `ev_3cec7935…`): the staged `0x14400028`/`29`
    /// cells supply anchors for a digit-per-sprite writer; no caption
    /// string exists. The exact 5001 prefix word index stays OPEN with
    /// a gateway-tap-plus-memory-read next step in `findings-wallet.md`.
    ///
    /// Tier 3 live chain:
    ///   main.rs::run_play -> setup_online ->
    ///   connect::connect_and_login_with_transport -> assemble_online_session
    ///   -> GameLoop::ingest_snapshot (splash, emblem, room row, shop tab)
    ///   -> ScreenGame::visit_side(Shop) -> staged GEMMONEY/MGASH rects
    ///   -> GameLoop::ingest_snapshot -> ScreenGame::click_shop(BACK)
    ///   -> OnlineSession::flush_exit_shop -> C2S 5007/5028
    ///   -> scripted S2C 5029 -> OnlineSession::poll_wallet_answer
    ///   -> ScreenGame::apply_shop_cash_point -> WalletState::apply_cash_point
    ///   -> ScreenGame::paint_at -> paint_shop_wallet -> wallet cells.
    /// Tier 2 leg in the same test:
    ///   ScreenGame::queue_shop_buy_for_reply_probe -> C2S 5000 ->
    ///   scripted S2C 5001 -> OnlineSession::drain_shop_buy ->
    ///   ScreenGame::apply_shop_purchase_reply -> prefix fold -> W cell.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn the_wallet_cell_ink_follows_the_pinned_word() {
        if !archives_present() {
            println!("SKIP the_wallet_cell_ink_follows_the_pinned_word: missing install-root interface archive");
            return;
        }
        // Distinct words: word 1 only the gem, word 3 the W cell,
        // word 4 the cash-point slot that 5029 later overwrites.
        let (gateway, wallet_answer_written) = spawn_wallet_leg_gateway(
            joined_room(0, true),
            vec![(15_527, 0), (626, 0)],
            [1_111, 2_222, 3_333, 4_444],
        );
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let shop_aim = room_top_tabs()[1].aim;
        enter_item_shop_from_room(&mut session, shop_aim);
        let gem_rect = session
            .game_mut()
            .staged_side_control_rect(o2jam_shell::screens::side::SHOP_GEMMONEY_CODE)
            .expect("STATE_SHOP stages the GEMMONEY cell");
        let cash_rect = session
            .game_mut()
            .staged_side_control_rect(o2jam_shell::screens::side::SHOP_MGASH_CODE)
            .expect("STATE_SHOP stages the MGASH cell");

        let entry_frame = paint_at_frame(&mut session, 0);
        let entry_gem = wallet_cell_crop(&entry_frame, gem_rect);
        let entry_cash = wallet_cell_crop(&entry_frame, cash_rect);

        leave_item_shop_by_back(&mut session);
        paint_until_wallet(
            &mut session,
            &wallet_answer_written,
            |wallet| wallet.gem == Some(15_527) && wallet.cash_point == Some(0),
            "first 5029",
        );
        enter_item_shop_from_room(&mut session, shop_aim);
        let first_frame = paint_at_frame(&mut session, 0);
        let first_gem = wallet_cell_crop(&first_frame, gem_rect);
        assert_eq!(
            wallet_band(&entry_gem, gem_rect, 0, 40),
            wallet_band(&first_gem, gem_rect, 0, 40),
            "the G cell has no GEM caption over its baked letter"
        );
        assert!(
            changed_pixels(
                &wallet_band(&entry_gem, gem_rect, 45, 95),
                &wallet_band(&first_gem, gem_rect, 45, 95)
            ) > 0,
            "G digits follow the first 5029 word"
        );

        // Tier 2 scripted-gateway attempt at the 5001 field index:
        // answer one 5000 with distinct prefix words and read which
        // staged cell changes. Word 4 stays 4444 after the 5029 below;
        // if the W cell followed it, its crop would move.
        session.game_mut().queue_shop_buy_for_reply_probe();
        paint_until_wallet(
            &mut session,
            &wallet_answer_written,
            |wallet| {
                wallet.gem == Some(1_111)
                    && wallet.o2_cash == Some(3_333)
                    && wallet.cash_point == Some(4_444)
            },
            "5001 prefix",
        );
        let purchase_frame = paint_at_frame(&mut session, 0);
        let purchase_gem = wallet_cell_crop(&purchase_frame, gem_rect);
        let purchase_cash = wallet_cell_crop(&purchase_frame, cash_rect);
        assert_eq!(
            wallet_band(&entry_cash, cash_rect, 0, 40),
            wallet_band(&purchase_cash, cash_rect, 0, 40),
            "the W cell has no O2 CASH caption over its baked letter"
        );
        assert!(
            changed_pixels(
                &wallet_band(&entry_cash, cash_rect, 45, 95),
                &wallet_band(&purchase_cash, cash_rect, 45, 95)
            ) > 0,
            "W digits appear from the scripted 5001 prefix"
        );
        let later_frame = paint_at_frame(&mut session, 20_000);
        assert_eq!(
            wallet_cell_crop(&later_frame, cash_rect),
            purchase_cash,
            "the W digits stay pinned across paint_at frames"
        );

        leave_item_shop_by_back(&mut session);
        paint_until_wallet(
            &mut session,
            &wallet_answer_written,
            |wallet| wallet.gem == Some(626) && wallet.cash_point == Some(0),
            "second 5029",
        );
        enter_item_shop_from_room(&mut session, shop_aim);
        let second_frame = paint_at_frame(&mut session, 0);
        let second_gem = wallet_cell_crop(&second_frame, gem_rect);
        let second_cash = wallet_cell_crop(&second_frame, cash_rect);
        assert_eq!(
            wallet_band(&entry_gem, gem_rect, 0, 40),
            wallet_band(&second_gem, gem_rect, 0, 40),
            "no caption returns after the second 5029"
        );
        assert!(
            changed_pixels(
                &wallet_band(&purchase_gem, gem_rect, 45, 95),
                &wallet_band(&second_gem, gem_rect, 45, 95)
            ) > 0,
            "G digits change with the second 5029 word"
        );
        assert_eq!(
            second_cash, purchase_cash,
            "the W cell follows the 5001 word, not the 5029 cash-point word"
        );

        finish(session, gateway.server);
    }

    /// Two colours sampled from the quiesced 7.55 BACK crop in
    /// `~/scratch/paired-shots-v6/states/music-select/exe.png` at native
    /// `(711,569)-(794,593)`: the plate at crop `(8,2)` and the dark
    /// letter ink at `(16,10)`. These are colour facts, not copied art.
    /// Wine's capture differs from our RGB555 expansion by at most three
    /// per channel; four leaves room for the compositor.
    const EXE_BACK_PLATE_SAMPLE: ((usize, usize), (u8, u8, u8)) = ((8, 2), (206, 202, 206));
    const EXE_BACK_INK_SAMPLE: ((usize, usize), (u8, u8, u8)) = ((16, 10), (41, 65, 140));
    const EXE_BACK_TOLERANCE: u8 = 4;

    /// One XRGB8888 sample as channels, for a Wine-tolerant comparison.
    fn xrgb_channels(pixel: u32) -> (u8, u8, u8) {
        ((pixel >> 16) as u8, (pixel >> 8) as u8, pixel as u8)
    }

    /// Crop pixels of the real staged `State_Waiting.ojs` record 0 at a
    /// staged rect. No fixture: every word comes from the installed
    /// Interface archive that live boot already staged.
    fn staged_backdrop_record_zero_crop(rect: Rect) -> Vec<u32> {
        let archive = read_install_archives(&install_root())
            .interface
            .expect("interface archive present behind the guard");
        let figure = load_archive_sprite(&archive, "State_Waiting.ojs")
            .expect("the Waiting sheet decodes from installed bytes");
        let layer = figure
            .layer(0)
            .expect("the sheet has its plain-canvas record");
        let origin_x = i64::from(rect.x) - i64::from(layer.dx);
        let origin_y = i64::from(rect.y) - i64::from(layer.dy);
        (0..rect.h)
            .flat_map(|row| (0..rect.w).map(move |column| (row, column)))
            .map(|(row, column)| {
                let source_x = usize::try_from(origin_x + i64::from(column))
                    .expect("BACK crop lies inside the staged sheet");
                let source_y = usize::try_from(origin_y + i64::from(row))
                    .expect("BACK crop lies inside the staged sheet");
                let word = layer.image.words[source_y * layer.image.w + source_x];
                let (red, green, blue) = expand_rgb555(word);
                pack_xrgb(red, green, blue)
            })
            .collect()
    }

    /// Pixels outside a per-channel tolerance, with their first
    /// difference, so a red guard names where the plate diverged.
    fn crop_mismatches(
        actual: &[u32],
        expected: &[u32],
        tolerance: u8,
    ) -> Vec<(usize, (u8, u8, u8))> {
        actual
            .iter()
            .zip(expected)
            .enumerate()
            .filter_map(|(index, (painted, wanted))| {
                let painted = xrgb_channels(*painted);
                let wanted = xrgb_channels(*wanted);
                let far = painted
                    .0
                    .abs_diff(wanted.0)
                    .max(painted.1.abs_diff(wanted.1))
                    .max(painted.2.abs_diff(wanted.2));
                (far > tolerance).then_some((index, painted))
            })
            .collect()
    }

    /// The hot `Wait_Back.ojs` body keeps both bright records: record 1
    /// is the press animation the rest-face fix must not consume.
    fn assert_waiting_hot_back_records_intact() {
        let archive = read_install_archives(&install_root())
            .interface
            .expect("interface archive present behind the guard");
        let hot = load_archive_sprite(&archive, "Wait_Back.ojs")
            .expect("the hot BACK body decodes from installed bytes");
        assert_eq!(hot.len(), 2, "the pressed record stays staged");
        assert_ne!(
            hot.layer(0).expect("rest record").image.words,
            hot.layer(1).expect("pressed record").image.words,
            "the pressed face remains a distinct frame"
        );
    }

    /// #934 T8 live-paint leg: the BACK plate at rest must show the
    /// quiesced 7.55 face, not the bright hot body. The real staged
    /// sheet's record 0 reproduces the exe crop; the hot body's record 0
    /// is bright blue and must not overpaint it while idle.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> connect::connect_and_login_with_transport
    ///   -> stage_channel_list_after_relay_gate -> assemble_online_session
    ///   -> session.stage_live_art -> GameLoop::ingest_snapshot (emblem + row clicks)
    ///   -> OnlineSession::poll_room_join (3002/3003) -> Waiting
    ///   -> OnlineSession::paint_at -> ScreenGame::paint_at
    ///   -> paint_waiting_scene_with_confirm -> paint_waiting_backdrop
    ///   -> paint_waiting_back_rest.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_waiting_back_rest_inks_the_staged_exe_plate_from_boot() {
        if !archives_present() {
            println!("SKIP live_waiting_back_rest_inks_the_staged_exe_plate_from_boot: missing install-root interface archive");
            return;
        }
        assert_waiting_hot_back_records_intact();
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        assert_eq!(session.screen(), Screen::Waiting, "boot reached Waiting");

        let rect = staged_waiting_rect(&mut session, "IDC_BUTTON_SWAIT_BACK");
        assert_eq!(
            (rect.x, rect.y, rect.w, rect.h),
            (711, 569, 83, 24),
            "the staged .bnd rect is the quiesced BACK rect"
        );
        let expected = staged_backdrop_record_zero_crop(rect);
        let columns = usize::try_from(rect.w).expect("rect width fits usize");

        for now_ms in [0, 16_667, 50_001] {
            let frame = paint_at_frame(&mut session, now_ms);
            let crop = staged_rect_pixels_from(&frame, rect);
            let mismatches = crop_mismatches(&crop, &expected, EXE_BACK_TOLERANCE);
            assert!(
                mismatches.is_empty(),
                "BACK ink at {now_ms} ms differs from staged record 0 at {} pixels, first {:?}",
                mismatches.len(),
                mismatches.first()
            );
            for ((column, row), exe_colour) in [EXE_BACK_PLATE_SAMPLE, EXE_BACK_INK_SAMPLE] {
                let painted = xrgb_channels(crop[row * columns + column]);
                let far = painted
                    .0
                    .abs_diff(exe_colour.0)
                    .max(painted.1.abs_diff(exe_colour.1))
                    .max(painted.2.abs_diff(exe_colour.2));
                assert!(
                    far <= EXE_BACK_TOLERANCE,
                    "BACK crop ({column},{row}) at {now_ms} ms is {painted:?}, exe was {exe_colour:?}"
                );
            }
        }

        // The live pointer path still reaches BACK and leaves Waiting;
        // the rest-face mapping never stole the click dispatch.
        click_staged(&mut session, Screen::Waiting, "IDC_BUTTON_SWAIT_BACK");
        assert_eq!(session.screen(), Screen::Room, "BACK click leaves Waiting");
        paint(&mut session);
        let leave = wait_for_opcode(&gateway.reports, Request::ExitWaiting.id());
        assert_eq!(leave, vec![0, 0], "BACK still posts the 3005 leave");
        finish(session, gateway.server);
    }

    /// One mounted side board must ink its staged control rect at every
    /// paint clock. Comparing against the Room frame keeps the check on
    /// the side the click mounted, not on a static fallback face.
    fn assert_staged_side_rect_repaints(
        session: &mut OnlineSession,
        room_frame: &[u32],
        rect: Rect,
    ) {
        for now_ms in [0, 20_000, 50_000] {
            let mounted = paint_at_frame(session, now_ms);
            assert!(
                changed_pixels_in_rect(room_frame, &mounted, rect) > 0,
                "the mounted side must ink staged rect {rect:?} at {now_ms} ms"
            );
        }
    }

    /// Census #916 Room ord 7. The 7.55 Room dispatcher `0x48fd20` sends
    /// ITEMSHOP `0x13200008` to state 3 (`docs/parity/lanking.md`, entry
    /// statics, `ev_ac6983f7…`); the seam guard only pressed a synthetic
    /// rect. This leg presses the staged `.bnd` rect from boot and reads
    /// the mounted board, the staged state pixels, and the 5006 entry.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot (splash Menu edge)
    ///   -> staged emblem click -> Screen::Channel -> staged row click -> Screen::Room
    ///   -> GameLoop::ingest_snapshot -> ScreenGame::click_dispatch
    ///   -> ScreenGame::click_room_row -> ScreenGame::click_room_control
    ///   -> ScreenGame::room_control_at -> RoomControlAction::EnterShopSide(Shop)
    ///   -> ScreenGame::enter_room_side_with_enter_shop -> ScreenGame::visit_side
    ///   -> ScreenGame::mount_staged_side_art -> ScreenGame::paint_at -> paint_side
    ///   -> staged STATE_SHOP board (`SHOP_SCROLL_RIGHT_CODE` rect).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_room_itemshop_click_mounts_the_shop_side_from_boot() {
        if !archives_present() {
            println!("SKIP live_room_itemshop_click_mounts_the_shop_side_from_boot: missing install-root interface archive");
            return;
        }
        let samples = staged_shop_samples();
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);

        let itemshop = &room_top_tabs()[1];
        assert_tab_aim_is_staged(&mut session, itemshop);
        let room_frame = paint_frame(&mut session);
        session.ingest_snapshot(&InputSnapshot::click_at(itemshop.aim.0, itemshop.aim.1));
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "the staged ITEMSHOP rect must mount the Shop side"
        );
        assert_mounts_item_shop(&mut session, &samples, "Room ITEMSHOP tier-3 leg");

        let scroll_rect = session
            .game_mut()
            .staged_side_control_rect(SHOP_SCROLL_RIGHT_CODE)
            .expect("STATE_SHOP stages the scroll control");
        let cue_calls = attach_cue_counter(&mut session);
        let cue_baseline = *cue_calls.borrow();
        assert_staged_side_rect_repaints(&mut session, &room_frame, scroll_rect);
        assert_eq!(
            *cue_calls.borrow(),
            cue_baseline,
            "the mounted shop board queues no repeated cue across paint clocks"
        );
        wait_for_enter_shop(&gateway.reports, itemshop.id);
        finish(session, gateway.server);
    }

    /// Census #916 Room ord 8. The same 7.55 dispatcher sends MYROOM
    /// `0x13200009` to state 4 (`docs/parity/lanking.md`, entry statics,
    /// `ev_ac6983f7…`); the seam guard only pressed a synthetic rect.
    /// This leg presses the staged `.bnd` rect from boot and reads the
    /// mounted MyRoom board and the 5006 entry.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot (splash Menu edge)
    ///   -> staged emblem click -> Screen::Channel -> staged row click -> Screen::Room
    ///   -> GameLoop::ingest_snapshot -> ScreenGame::click_dispatch
    ///   -> ScreenGame::click_room_row -> ScreenGame::click_room_control
    ///   -> ScreenGame::room_control_at -> RoomControlAction::EnterShopSide(MyRoom)
    ///   -> ScreenGame::enter_room_side_with_enter_shop -> ScreenGame::visit_side
    ///   -> ScreenGame::mount_staged_side_art -> ScreenGame::paint_at -> paint_side
    ///   -> staged STATE_MYROOM board (`MYROOM_GOSHOP_CODE` rect).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_room_myroom_click_mounts_the_myroom_side_from_boot() {
        if !archives_present() {
            println!("SKIP live_room_myroom_click_mounts_the_myroom_side_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);

        let myroom = &room_top_tabs()[2];
        assert_tab_aim_is_staged(&mut session, myroom);
        let room_frame = paint_frame(&mut session);
        session.ingest_snapshot(&InputSnapshot::click_at(myroom.aim.0, myroom.aim.1));
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::MyRoom),
            "the staged MYROOM rect must mount the MyRoom side"
        );
        assert_eq!(
            session.game_mut().myroom().panel(),
            MyRoomPanel::Inventory,
            "live MyRoom entry stages the exe's Inventory face"
        );

        let goshop_rect = session
            .game_mut()
            .staged_side_control_rect(MYROOM_GOSHOP_CODE)
            .expect("STATE_MYROOM stages the GOSHOP control");
        let cue_calls = attach_cue_counter(&mut session);
        let cue_baseline = *cue_calls.borrow();
        assert_staged_side_rect_repaints(&mut session, &room_frame, goshop_rect);
        assert_eq!(
            *cue_calls.borrow(),
            cue_baseline,
            "the mounted MyRoom board queues no repeated cue across paint clocks"
        );
        wait_for_enter_shop(&gateway.reports, myroom.id);
        finish(session, gateway.server);
    }

    /// Tier 3 shop entry shared by the three cart-band legs. The
    /// catalog and the side art come from the live install; the room
    /// tab and row picks below are pointer snapshots, never seams.
    fn boot_live_item_shop() -> (OnlineSession, LiveLegGateway) {
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        if let Some(source) = o2jam_shell::read_installed_avatar(&install_root()) {
            session.game_mut().set_decoded_avatar_source(&source);
            session
                .game_mut()
                .stage_exe_item_shop_catalog(source.table());
        }
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let itemshop = &room_top_tabs()[1];
        assert_tab_aim_is_staged(&mut session, itemshop);
        session.ingest_snapshot(&InputSnapshot::click_at(itemshop.aim.0, itemshop.aim.1));
        assert_eq!(session.game_mut().side(), Some(SideScreen::Shop));
        drop(painted_frame(&mut session));
        (session, gateway)
    }

    fn live_shop_rect(session: &mut OnlineSession, code: u32) -> Rect {
        session
            .game_mut()
            .staged_side_control_rect(code)
            .unwrap_or_else(|| panic!("STATE_SHOP does not stage {code:#X}"))
    }

    /// Count white TEXT ink inside one staged crop. The cart cells
    /// ink CP949 white on the baked art; a count lets a leg assert
    /// that a digit or suffix really appeared, not merely that some
    /// pixel changed.
    fn white_ink_in_rect(frame: &[u32], rect: Rect) -> usize {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let left = usize::try_from(rect.x).expect("rect left fits usize");
        let top = usize::try_from(rect.y).expect("rect top fits usize");
        let columns = usize::try_from(rect.w).expect("rect width fits usize");
        let rows = usize::try_from(rect.h).expect("rect height fits usize");
        (top..top + rows)
            .flat_map(|y| (left..left + columns).map(move |x| y * width + x))
            .filter(|index| {
                let pixel = frame[*index];
                let red = (pixel >> 16) & 0xff;
                let green = (pixel >> 8) & 0xff;
                let blue = pixel & 0xff;
                red >= 180 && green >= 180 && blue >= 180
            })
            .count()
    }

    /// #942 cart row cells. Boot -> Room -> Item Shop -> ITEMBUY1 row
    /// pick -> `paint_at` crops of the staged first-row price cell.
    /// The exe's `FUN_0x5299b0` maps record `+0xc`/`+2` to child 3
    /// as `%8d W` (file `0xa299b0`, `ev_33c2d34d…`); a five-row
    /// content delta stays OPEN for the re-pair wave.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online ->
    ///   connect::connect_and_login_with_transport ->
    ///   assemble_online_session -> OnlineSession::stage_live_art ->
    ///   GameLoop::ingest_snapshot (splash, room, ITEMSHOP, ITEMBUY1) ->
    ///   ScreenGame::click_shop -> ShopState::apply_action ->
    ///   ScreenGame::paint_at -> ScreenGame::paint_side ->
    ///   paint_shop_board -> paint_shop_cart -> paint_shop_cart_rows ->
    ///   CartRecord::from_good -> cart_row_cells.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_cart_row_price_inks_the_pinned_currency_suffix_from_boot() {
        if !archives_present() {
            println!("SKIP live_cart_row_price_inks_the_pinned_currency_suffix_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_live_item_shop();
        let slot = live_shop_rect(&mut session, SHOP_CART_TOGGLE_FIRST_CODE);
        let template = live_shop_rect(&mut session, SHOP_CART_PRICE_CODE);
        let price_rect = music_shop_tiled_rect(template, &slot);
        let name_template = live_shop_rect(&mut session, SHOP_CART_ITEMNAME_CODE);
        let name_rect = music_shop_tiled_rect(name_template, &slot);
        let entry = paint_at_frame(&mut session, 0);

        click_staged_shop_control(&mut session, SHOP_ITEMBUY_FIRST_CODE, SHOP_CHILD_ORIGIN_Y);
        assert_eq!(session.game_mut().shop_panel(), ShopPanel::ShoppingBag);
        let first_id = session.game_mut().shop_cart()[0];
        let one_row = paint_at_frame(&mut session, 20_000);
        assert!(
            changed_pixels_in_rect(&entry, &one_row, price_rect) > 0,
            "the row pick must ink the staged cart price cell"
        );
        assert!(
            white_ink_in_rect(&one_row, price_rect) > 0,
            "the cart price must carry white TEXT ink at 20_000 ms"
        );

        click_staged_shop_control(
            &mut session,
            SHOP_ITEMBUY_FIRST_CODE + 1,
            SHOP_CHILD_ORIGIN_Y,
        );
        let second_slot = live_shop_rect(&mut session, SHOP_CART_TOGGLE_FIRST_CODE + 1);
        let second_price_rect = music_shop_tiled_rect(template, &second_slot);
        let cart_ids = session.game_mut().shop_cart().to_vec();
        assert_eq!(cart_ids.len(), 2);
        assert_ne!(cart_ids[1], first_id, "the second row is a different good");
        // A repeated ordinary pick appends another record; the first
        // row keeps its good. The second cart row now inks the second
        // good's price (ev_de12588e… append, no toggle-off arm).
        click_staged_shop_control(&mut session, SHOP_ITEMBUY_FIRST_CODE, SHOP_CHILD_ORIGIN_Y);
        assert_eq!(
            session.game_mut().shop_cart(),
            vec![first_id, cart_ids[1], first_id]
        );
        let appended = paint_at_frame(&mut session, 50_000);
        assert!(
            changed_pixels_in_rect(&one_row, &appended, second_price_rect) > 0,
            "the appended second cart row inks at 50_000 ms"
        );
        assert!(
            white_ink_in_rect(&appended, price_rect) > 0,
            "the first row keeps its mapped price after a repeat pick"
        );
        assert!(
            white_ink_in_rect(&appended, name_rect) > 0,
            "the first row keeps its mapped name after a repeat pick"
        );
        finish(session, gateway.server);
    }

    /// #942 cart totals and pager. Boot -> Room -> Item Shop -> six
    /// row picks -> cart RIGHT -> `paint_at` crops of CHECKMONEY,
    /// CHECKGEM and the four pager digits. `FUN_0x4a21a0` inks W/G
    /// from the cart vector (`ev_4a226a16…`); `FUN_0x4a1b10` blanks
    /// tens below ten and units on an empty vector
    /// (`ev_f9176ad5…`).
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online ->
    ///   connect::connect_and_login_with_transport ->
    ///   assemble_online_session -> OnlineSession::stage_live_art ->
    ///   GameLoop::ingest_snapshot (shop entry and six ITEMBUY picks) ->
    ///   ScreenGame::click_shop -> ShopState::apply_action ->
    ///   ScreenGame::paint_at -> ScreenGame::paint_side ->
    ///   paint_shop_board -> paint_shop_cart_totals -> CartTotals::from_goods
    ///   and paint_shop_cart -> cart_pager_digits.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_cart_totals_and_pager_follow_the_local_cart_vector_from_boot() {
        if !archives_present() {
            println!("SKIP live_cart_totals_and_pager_follow_the_local_cart_vector_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_live_item_shop();
        let money = live_shop_rect(&mut session, SHOP_CART_CHECKMONEY_CODE);
        let gem = live_shop_rect(&mut session, SHOP_CART_CHECKGEM_CODE);
        let cur_ones = live_shop_rect(&mut session, SHOP_CART_PAGE_CUR_ONES_CODE);
        let tot_ones = live_shop_rect(&mut session, SHOP_CART_PAGE_TOT_ONES_CODE);
        let entry = paint_at_frame(&mut session, 0);

        for slot in 0..6 {
            click_staged_shop_control(
                &mut session,
                SHOP_ITEMBUY_FIRST_CODE + slot,
                SHOP_CHILD_ORIGIN_Y,
            );
        }
        assert_eq!(session.game_mut().shop_cart().len(), 6);
        assert_eq!(session.game_mut().shop_cart_pages(), 2);
        let two_pages = paint_at_frame(&mut session, 20_000);
        assert!(
            changed_pixels_in_rect(&entry, &two_pages, money) > 0,
            "the W total must ink the cart-vector sum"
        );
        assert!(
            changed_pixels_in_rect(&entry, &two_pages, gem) > 0,
            "the G total must ink the computed gem word"
        );
        for (label, rect) in [("cur ones", cur_ones), ("tot ones", tot_ones)] {
            assert!(
                white_ink_in_rect(&two_pages, rect) > 0,
                "the {label} digit must ink at 20_000 ms"
            );
        }
        // Tens blanking is pinned by the seam guard: the live staged
        // art under those rects is not a clean field, so bright pixels
        // there are not a zero-ink claim. The units above are ours.

        click_staged_shop_control(&mut session, SHOP_CART_RIGHT_CODE, 0);
        assert_eq!(session.game_mut().shop_cart_page(), 1);
        let page_two = paint_at_frame(&mut session, 50_000);
        assert!(
            changed_pixels_in_rect(&two_pages, &page_two, cur_ones) > 0,
            "the current-page digit must advance at 50_000 ms"
        );
        assert_eq!(
            white_ink_in_rect(&page_two, tot_ones),
            white_ink_in_rect(&two_pages, tot_ones),
            "the total-page digit stays 02 across a page turn"
        );
        finish(session, gateway.server);
    }

    /// #942 BUYITEM gate. Boot -> Room -> Item Shop -> BUYITEM on the
    /// empty cart -> row pick, with `paint_at` crops of the staged
    /// BUYITEM and BAGSORT rects. `FUN_0x4a1010` gates both from the cart-face
    /// flag (`ev_d9bda480…`); `FUN_0x499760` ends an empty-cart click
    /// after the row refresh with no notice and no send
    /// (`ev_e9af897d…`).
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online ->
    ///   connect::connect_and_login_with_transport ->
    ///   assemble_online_session -> OnlineSession::stage_live_art ->
    ///   GameLoop::ingest_snapshot (splash, room, ITEMSHOP, BUYITEM on
    ///   the empty cart, then ITEMBUY1) -> ScreenGame::click_shop ->
    ///   ShopAction::CartBuy -> ShopState::approve_checkout ->
    ///   shop_checkout_decision -> ScreenGame::paint_at ->
    ///   ScreenGame::paint_side -> shop_cart_face_controls_kept.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_cart_buy_plate_follows_the_face_flag_and_an_empty_click_is_silent() {
        if !archives_present() {
            println!("SKIP live_cart_buy_plate_follows_the_face_flag_and_an_empty_click_is_silent: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_live_item_shop();
        let buy = live_shop_rect(&mut session, SHOP_BUYITEM_CODE);
        let bagsort = live_shop_rect(&mut session, SHOP_BAGSORT_CODE);
        let entry = paint_at_frame(&mut session, 0);

        // The empty cart is now tested before any pick: repeated picks
        // append, and the cart-row arm that evicts a record lives in
        // `live_itemshop_input_legs.rs` (`0x1401b076..0x1401b07a`), so
        // this leg reads the empty cart before it fills one.
        while gateway.reports.try_recv().is_ok() {}
        click_staged_shop_control(&mut session, SHOP_BUYITEM_CODE, 0);
        assert_eq!(
            session.game_mut().shop_checkout_notice(),
            None,
            "an empty cart posts no notice"
        );
        assert!(
            !session.game_mut().shop_charge_confirm_open(),
            "an empty cart mounts no sheet"
        );
        assert_eq!(session.game_mut().take_start_payment(), None);
        assert!(
            observed(&gateway.reports).is_empty(),
            "an empty cart BUYITEM sends no wire frame"
        );
        let silent = paint_at_frame(&mut session, 20_000);
        assert_eq!(
            changed_pixels_in_rect(&entry, &silent, buy),
            0,
            "the silent click leaves the entry BUY plate alone"
        );

        click_staged_shop_control(&mut session, SHOP_ITEMBUY_FIRST_CODE, SHOP_CHILD_ORIGIN_Y);
        assert_eq!(session.game_mut().shop_cart().len(), 1);
        assert_eq!(session.game_mut().shop_panel(), ShopPanel::ShoppingBag);
        let cart_face = paint_at_frame(&mut session, 50_000);
        assert!(
            changed_pixels_in_rect(&silent, &cart_face, buy) > 0,
            "the face flag must mount the BUY plate"
        );
        assert!(
            changed_pixels_in_rect(&silent, &cart_face, bagsort) > 0,
            "the face flag must hide BAGSORT"
        );
        finish(session, gateway.server);
    }

    /// Synthetic seven-song catalog for the Music Shop live leg.
    /// Titles are chosen so a flipped TITLE word visibly reverses the
    /// staged first row; ids match the synthetic price words.
    fn music_shop_live_catalog_blob() -> Vec<u8> {
        let names = ["Zulu", "Alpha", "Mike", "Delta", "Echo", "Foxtrot", "Golf"];
        let mut blob = Vec::new();
        for (index, name) in names.iter().enumerate() {
            let song_id = 757u32 + u32::try_from(index).unwrap_or(0);
            let mut record = vec![0u8; 300];
            record[4..8].copy_from_slice(&song_id.to_le_bytes());
            record[8..11].copy_from_slice(b"ojn");
            record[20..24].copy_from_slice(&124f32.to_le_bytes());
            record[112..112 + name.len()].copy_from_slice(name.as_bytes());
            record[176..181].copy_from_slice(b"Bands");
            let file_name = format!("o2ma{song_id}.ojm");
            record[240..240 + file_name.len()].copy_from_slice(file_name.as_bytes());
            blob.extend_from_slice(&record);
        }
        blob
    }

    /// A click that the statics pin marks wire-quiet must leave the
    /// recording gateway silent for a bounded interval. A timeout is
    /// the absence proof; an unexpected frame names its opcode.
    fn assert_no_new_frames(reports: &Receiver<Frame>, label: &str) {
        match reports.recv_timeout(Duration::from_millis(300)) {
            Ok(frame) => panic!("{label} sent opcode {} (P1/P2 pin says no wire)", frame.id),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => panic!("{label}: gateway closed early"),
        }
    }

    /// Find one point inside a staged control rect that actually
    /// resolves to the expected action. Overlapping `.bnd` plates can
    /// take a control's centre, so the live leg must not assume it.
    fn staged_music_shop_action_point(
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

    // EXE: FUN_004ca820 cases `0x1a201011..15` (file `0x4ca820`) call
    // FUN_00513c60 with the five pinned captions; FUN_004c7f70 writes
    // state `+0x14e` and rebuilds five rows through FUN_004d3cc0 /
    // FUN_004d4b10. Evidence: ev_0d6126ab54dbc69aa451d9c4a3cc3bd26b845c5924842ad5ce80de6dfdd24d62
    // Live caller chain: main.rs::run_play -> connect/assemble_online_session
    // -> set_song_catalog_with_labels -> stage_tier_labels -> pointer tab
    // Room -> visit_side(MusicShop) -> GameLoop::mouse_click ->
    // ScreenGame::click_music_shop -> apply_action(Genre) -> visible_rows
    // -> paint_side. Archives absent -> skip cleanly (CI has no data).
    #[test]
    fn live_music_shop_tier_buttons_rebuild_the_rows_from_boot() {
        if !archives_present() {
            println!("SKIP live_music_shop_tier_buttons_rebuild_the_rows_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);

        let catalog_bytes = music_shop_live_catalog_blob();
        let catalog = o2jam_file::parse_ojn_list(&catalog_bytes).expect("synthetic catalog parses");
        // Table 5 category 1..=5 is GOLD/BLACK/BLUE/RED/SILVER; id 757
        // has no label and stays out of every bucket.
        let labels: Vec<o2jam_file::OjnMidTagEntry> = (1..=5u32)
            .map(|category| o2jam_file::OjnMidTagEntry {
                song_id: 757 + category,
                category,
            })
            .collect();
        session
            .game_mut()
            .set_song_catalog_with_labels(&catalog, &labels);

        let shop_tab = &room_top_tabs()[0];
        assert_tab_aim_is_staged(&mut session, shop_tab);
        session.ingest_snapshot(&InputSnapshot::click_at(shop_tab.aim.0, shop_tab.aim.1));
        paint(&mut session);
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::MusicShop),
            "the Room tab mounts the Music Shop"
        );
        wait_for_enter_shop(&gateway.reports, shop_tab.id);
        while gateway.reports.try_recv().is_ok() {}

        let first_row = session
            .game_mut()
            .staged_side_control_rect(MSHOP_EX_FIRST_CODE)
            .expect("the first MS_EX row stages with the installed .bnd");
        let before = paint_frame(&mut session);
        for (offset, filter, title) in [
            (1, MusicShopGenreFilter::Gold, "Alpha"),
            (2, MusicShopGenreFilter::Black, "Mike"),
            (3, MusicShopGenreFilter::Blue, "Delta"),
            (4, MusicShopGenreFilter::Red, "Echo"),
            (5, MusicShopGenreFilter::Silver, "Foxtrot"),
        ] {
            let code = MSHOP_GENRE_FILTER_FIRST_CODE + offset;
            let point = staged_music_shop_action_point(
                &mut session,
                code,
                |action| matches!(action, MusicShopAction::Genre(chosen) if chosen == filter),
            );
            let tier_rect = session
                .game_mut()
                .staged_side_control_rect(code)
                .expect("every tier plate stages with the installed .bnd");
            let before_press = paint_frame(&mut session);
            session.ingest_snapshot(&InputSnapshot::click_at(point.0, point.1));
            paint(&mut session);
            let after_press = paint_frame(&mut session);
            assert_eq!(session.game_mut().music_shop_genre_filter(), filter);
            assert_eq!(session.game_mut().music_shop_frame_index(), offset + 1);
            assert_eq!(
                tone_pixels_in_rect(&after_press, tier_rect, MUSIC_SHOP_NOTICE_TONE),
                0,
                "tier {offset}: the exe paints these hints in a floating tooltip, so the pressed plate carries no caption fill"
            );
            assert_eq!(
                tone_pixels_in_rect(&before_press, tier_rect, MUSIC_SHOP_NOTICE_TONE),
                0,
                "tier {offset}: the plate art itself never uses the notice band tone"
            );
            assert_eq!(
                session.game_mut().music_shop_notice(),
                None,
                "tier {offset}: the press arm frames plates and rebuilds rows, so it never posts a caption notice"
            );
            let rows = session.game_mut().music_shop_visible_rows();
            assert_eq!(rows.len(), 1, "tier {offset} lists only its label bucket");
            assert_eq!(rows[0].song.title, title);
        }
        let after = paint_frame(&mut session);
        assert!(
            changed_pixels_in_rect(&before, &after, first_row) > 0,
            "the rebuilt first row must ink the staged cell"
        );
        assert_no_new_frames(&gateway.reports, "tier presses stay wire quiet");
        finish(session, gateway.server);
    }

    /// #528 Tier 3: the SEARCH press filters the staged catalog and
    /// stays wire-quiet; the CASHFILLUP press posts id `0x12`, stages
    /// the pinned charge-page shape and inks that notice. Both are
    /// reached from a real boot and staged pointer clicks.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot
    ///   (splash, emblem, room row) -> ScreenGame::visit_side(MusicShop)
    ///   -> GameLoop::mouse_click -> ScreenGame::click_music_shop
    ///   -> music_shop_action_at -> MusicShopState::apply_action
    ///   (Search / CashFillup) -> ScreenGame::stage_cash_charge_web_request
    ///   -> ScreenGame::paint_side.
    /// Exe statics: `FUN_004c7f70` cases `0x1a20007c`/`0x1a200009`
    /// (`docs/musicshop-search-cashfillup-statics.md`). Archives absent
    /// -> skip cleanly (CI has no data).
    #[test]
    fn live_music_shop_search_and_cashfillup_presses_follow_the_exe_arms_tier3() {
        if !archives_present() {
            println!("SKIP live_music_shop_search_and_cashfillup_presses_follow_the_exe_arms_tier3: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);

        let catalog_bytes = music_shop_live_catalog_blob();
        let catalog = o2jam_file::parse_ojn_list(&catalog_bytes).expect("synthetic catalog parses");
        session.game_mut().set_song_catalog(&catalog);

        let shop_tab = &room_top_tabs()[0];
        assert_tab_aim_is_staged(&mut session, shop_tab);
        session.ingest_snapshot(&InputSnapshot::click_at(shop_tab.aim.0, shop_tab.aim.1));
        paint(&mut session);
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::MusicShop),
            "the Room tab mounts the Music Shop"
        );
        wait_for_enter_shop(&gateway.reports, shop_tab.id);
        while gateway.reports.try_recv().is_ok() {}

        // SILVER has no staged label bucket in this synthetic catalog,
        // so the full catalog is visible before and after the query.
        click_staged_side_code(&mut session, MSHOP_GENRE_FILTER_FIRST_CODE + 5);
        paint(&mut session);
        let first_row = session
            .game_mut()
            .staged_side_control_rect(MSHOP_EX_FIRST_CODE)
            .expect("the first MS_EX row stages with the installed .bnd");
        let before_search = paint_frame(&mut session);
        session.game_mut().push_music_shop_search_char('a');
        session.game_mut().push_music_shop_search_char('l');
        let search_point =
            staged_music_shop_action_point(&mut session, MSHOP_SEARCH_CODE, |action| {
                action == MusicShopAction::Search
            });
        session.ingest_snapshot(&InputSnapshot::click_at(search_point.0, search_point.1));
        let after_search = paint_frame(&mut session);
        assert!(session.game_mut().music_shop_search_active());
        assert_eq!(
            session.game_mut().music_shop_search_hits(),
            &[758],
            "only Alpha matches the lowercased query"
        );
        assert!(
            changed_pixels_in_rect(&before_search, &after_search, first_row) > 0,
            "the matched title must re-ink the staged first row"
        );
        assert_no_new_frames(&gateway.reports, "SEARCH press");

        let cash_rect = session
            .game_mut()
            .staged_side_control_rect(MSHOP_CASH_FILLUP_CODE)
            .expect("CASHFILLUP stages with the installed .bnd");
        let before_cash: Vec<Vec<u32>> = [0_u64, 16_667, 50_001]
            .iter()
            .map(|now_ms| paint_at_frame(&mut session, *now_ms))
            .collect();
        let cash_point =
            staged_music_shop_action_point(&mut session, MSHOP_CASH_FILLUP_CODE, |action| {
                action == MusicShopAction::CashFillup
            });
        session.ingest_snapshot(&InputSnapshot::click_at(cash_point.0, cash_point.1));
        paint(&mut session);
        assert_eq!(
            session.game_mut().music_shop_cashfillup_notice_id(),
            Some(0x12)
        );
        let charge = session
            .game_mut()
            .music_shop_cash_charge_request()
            .clone()
            .expect("CASHFILLUP stages one charge request");
        assert_eq!(charge.form_key, "USER_INDEX_ID=");
        assert_eq!(charge.form_body(), "USER_INDEX_ID=");
        assert_eq!(charge.url, None, "no runtime host selector is staged");
        for (index, now_ms) in [0_u64, 16_667, 50_001].iter().enumerate() {
            let after = paint_at_frame(&mut session, *now_ms);
            assert!(
                changed_pixels_in_rect(&before_cash[index], &after, cash_rect) > 0,
                "the notice must ink the staged CASHFILLUP rect at {now_ms} ms"
            );
        }
        assert_no_new_frames(&gateway.reports, "CASHFILLUP press");
        finish(session, gateway.server);
    }

    /// P1/P2 + #916 T3 live leg: boot through the real pointer path
    /// into the Music Shop, then prove that sort/pager clicks are
    /// wire-quiet while one BUYITEM click sends one empty 5015.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> GameLoop::ingest_snapshot
    ///   (splash, emblem, room row) -> ScreenGame::click_room_control
    ///   -> ScreenGame::visit_side(MusicShop) -> GameLoop::mouse_click
    ///   -> ScreenGame::click_music_shop -> music_shop_action_at
    ///   -> MusicShopState::apply_action (Sort/MsPrev/BuyRow/CartBuy)
    ///   -> ScreenGame::run_music_shop_checkout -> PendingOutbox
    ///   -> OnlineSession::poll_wire -> flush_start_payment -> C2S 5015.
    ///   The recording gateway sees the frame; the outbox also sees
    ///   no 5010, whose two exe constants are reply/web-side only.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_music_shop_buy_sends_one_5015_and_sort_pager_stay_wire_quiet() {
        if !archives_present() {
            println!("SKIP live_music_shop_buy_sends_one_5015_and_sort_pager_stay_wire_quiet: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);

        let catalog_blob = music_shop_live_catalog_blob();
        let catalog = o2jam_file::parse_ojn_list(&catalog_blob).expect("synthetic catalog parses");
        session.game_mut().set_song_catalog(&catalog);
        session
            .game_mut()
            .set_myroom_character(o2jam_net::CharacterInfo {
                gem: 500,
                o2_cash: 500,
                music_cash: 500,
                item_cash: 500,
                ..o2jam_net::CharacterInfo::default()
            });
        let prices: Vec<o2jam_file::OjnMidParamEntry> = (757u32..=763)
            .map(|song_id| o2jam_file::OjnMidParamEntry {
                song_id,
                param_a: 0,
                param_b: 40,
                anchor: o2jam_file::OJN_MID_TABLE3_ANCHOR,
            })
            .collect();
        session.game_mut().stage_music_shop_prices(&prices);

        let shop_tab = &room_top_tabs()[0];
        assert_tab_aim_is_staged(&mut session, shop_tab);
        session.ingest_snapshot(&InputSnapshot::click_at(shop_tab.aim.0, shop_tab.aim.1));
        paint(&mut session);
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::MusicShop),
            "the staged Room tab must mount the Music Shop"
        );
        wait_for_enter_shop(&gateway.reports, shop_tab.id);
        while gateway.reports.try_recv().is_ok() {}

        // NEW entry hides the catalog cells; the RED filter opens the
        // board the same way the shell's staged board tests do.
        click_staged_side_code(&mut session, MSHOP_GENRE_FILTER_FIRST_CODE + 4);
        paint(&mut session);
        let cue_calls = attach_cue_counter(&mut session);
        let cue_baseline = *cue_calls.borrow();
        let page_digit = session
            .game_mut()
            .staged_side_control_rect(MSHOP_PAGE_CUR_ONES_CODE)
            .expect("the current-page digit stages with the installed .bnd");
        let before_frames: Vec<Vec<u32>> = [0_u64, 16_667, 50_001]
            .iter()
            .map(|now_ms| paint_at_frame(&mut session, *now_ms))
            .collect();

        click_staged_side_code(&mut session, MSHOP_TITLE_SORT_CODE);
        paint(&mut session);
        assert!(session
            .game_mut()
            .music_shop_rank_header_descending(MSHOP_TITLE_SORT_CODE));
        assert_no_new_frames(&gateway.reports, "sort press");

        click_staged_side_code(&mut session, MSHOP_MSALL_LEFT_CODE);
        paint(&mut session);
        assert_eq!(
            session.game_mut().music_shop_page(),
            1,
            "MSALL left wraps to the last page"
        );
        for (index, now_ms) in [0_u64, 16_667, 50_001].iter().enumerate() {
            let after = paint_at_frame(&mut session, *now_ms);
            assert!(
                changed_pixels_in_rect(&before_frames[index], &after, page_digit) > 0,
                "the wrapped page must re-ink the staged digit at {now_ms} ms"
            );
        }
        assert_no_new_frames(&gateway.reports, "pager press");

        click_staged_side_code(&mut session, MSHOP_EX_FIRST_CODE);
        paint(&mut session);
        let picked_song = *session
            .game_mut()
            .music_shop_cart()
            .first()
            .expect("the live MS_EX click staged a cart song");
        // This .bnd stages the row-buy rects absolute, while our
        // tiled hit-test assumes row-local templates, so the bag
        // producer is staged at the seam. The BUYITEM click and its
        // wire ride below still use the real pointer path.
        session.game_mut().music_shop_bag_push(picked_song, true);
        assert!(
            session.game_mut().music_shop_bag_count() > 0,
            "the staged bag entry reaches the BUYITEM ladder"
        );
        assert_no_new_frames(&gateway.reports, "bag staging");

        let buy_point =
            staged_music_shop_action_point(&mut session, MSHOP_CART_BUY_CODE, |action| {
                action == MusicShopAction::CartBuy
            });
        session.ingest_snapshot(&InputSnapshot::click_at(buy_point.0, buy_point.1));
        paint(&mut session);
        assert_eq!(
            session.game_mut().music_shop_payment_mode(),
            Some(o2jam_shell::screens::side::CheckoutMode::Buy),
            "the staged BUYITEM rect must run the checkout ladder"
        );
        let body = wait_for_opcode(&gateway.reports, 5015);
        assert!(body.is_empty(), "BUYITEM sends one empty 5015");
        assert_no_new_frames(&gateway.reports, "the frame after BUYITEM");
        assert_eq!(
            session.game_mut().take_music_buy(),
            None,
            "BUYITEM never queues the 5010 reply opcode"
        );
        assert_eq!(*cue_calls.borrow(), cue_baseline, "no invented audio cue");
        finish(session, gateway.server);
    }

    /// #886 S1/Tier 3: the MESSAGE sheet gate hides both wallet digit
    /// writers and dismissal restores them. The visible sheet scrim
    /// also covers the cells, so the decisive digit-ink assertion is
    /// the seam guard; this leg proves the live state reaches the
    /// gate from a real boot and a staged OK click.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online ->
    ///   connect::connect_and_login_with_transport ->
    ///   assemble_online_session -> OnlineSession::stage_live_art ->
    ///   GameLoop::ingest_snapshot (splash, room, ITEMSHOP, ITEMBUY,
    ///   BUYITEM, Dialog_Question1 OK) -> ScreenGame::click_shop ->
    ///   ScreenGame::shop_message_sheet_up -> ScreenGame::paint_at ->
    ///   ScreenGame::paint_side -> paint_shop_board ->
    ///   paint_shop_wallet gate (shop +0x25a0).
    /// Archives absent -> skip cleanly (CI has no game data).
    //
    // OPEN(#1157): when a 5029 lands after `poll_wallet_answer`'s 1 ms drain,
    // the lobby drain skips it as a foreign chat frame and the wallet never
    // folds. The interleaving, the probe counts and the loss site are in
    // `docs/notes/wallet-5029-loss-1157.md`. The fix belongs in
    // `session.rs::apply_lobby_frame`, not in this leg's deadline.
    #[test]
    fn live_wallet_digits_yield_to_the_message_sheet_from_boot() {
        if !archives_present() {
            println!("SKIP live_wallet_digits_yield_to_the_message_sheet_from_boot: missing install-root interface archive");
            return;
        }
        let (gateway, wallet_answer_written) = spawn_wallet_leg_gateway(
            joined_room(0, true),
            vec![(15_527, 0), (626, 0)],
            [1_111, 2_222, 3_333, 4_444],
        );
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let shop_aim = room_top_tabs()[1].aim;
        enter_item_shop_from_room(&mut session, shop_aim);
        leave_item_shop_by_back(&mut session);
        paint_until_wallet(
            &mut session,
            &wallet_answer_written,
            |wallet| wallet.gem == Some(15_527) && wallet.cash_point == Some(0),
            "wallet refresh",
        );
        enter_item_shop_from_room(&mut session, shop_aim);
        // The 5029 refresh carries gem and cash-point only. The W
        // cell needs the pinned 5001 prefix; the reply probe is the
        // same seam the wallet-ink leg uses.
        session.game_mut().queue_shop_buy_for_reply_probe();
        paint_until_wallet(
            &mut session,
            &wallet_answer_written,
            |wallet| wallet.o2_cash == Some(3_333),
            "5001 prefix",
        );

        let gem_rect = live_shop_rect(&mut session, SHOP_GEMMONEY_CODE);
        let cells = [
            gem_rect,
            live_shop_rect(&mut session, o2jam_shell::screens::side::SHOP_MGASH_CODE),
        ];
        let digit_rect = |rect: Rect| Rect {
            x: rect.x + 45,
            w: rect.w.saturating_sub(45),
            ..rect
        };
        let digits = cells.map(digit_rect);
        let inked = |frame: &[u32]| -> Vec<usize> {
            digits
                .iter()
                .map(|rect| white_ink_in_rect(frame, *rect))
                .collect()
        };
        let before = inked(&paint_at_frame(&mut session, 0));
        assert!(
            before.iter().all(|ink| *ink > 0),
            "both folded wallet words ink digits before the sheet"
        );

        while gateway.reports.try_recv().is_ok() {}
        click_staged_shop_control(&mut session, SHOP_ITEMBUY_FIRST_CODE, SHOP_CHILD_ORIGIN_Y);
        click_staged_shop_control(&mut session, SHOP_BUYITEM_CODE, 0);
        assert!(session.game_mut().shop_charge_confirm_open());
        assert!(
            session.game_mut().shop_message_sheet_up(),
            "the staged sheet sets the +0x25a0 gate"
        );
        for now_ms in [0, 20_000, 50_000] {
            let frame = paint_at_frame(&mut session, now_ms);
            assert!(
                inked(&frame).iter().all(|ink| *ink == 0),
                "no wallet digit ink under the sheet at {now_ms} ms"
            );
        }
        assert!(
            observed(&gateway.reports).is_empty(),
            "the BUYITEM sheet sends no wire frame"
        );

        let ok = rect_centre(message_button_rects(&mut session)[0]);
        session.ingest_snapshot(&InputSnapshot::click_at(ok.0, ok.1));
        assert!(
            !session.game_mut().shop_charge_confirm_open(),
            "the staged OK dismisses the sheet"
        );
        assert!(
            !session.game_mut().shop_message_sheet_up(),
            "OK clears the +0x25a0 gate"
        );
        let restored = inked(&paint_at_frame(&mut session, 80_000));
        assert!(
            restored.iter().all(|ink| *ink > 0),
            "both wallet digits return after dismissal"
        );
        finish(session, gateway.server);
    }

    /// #886 S6/Tier 3: the total pager half reads the full cart
    /// vector's page count from boot. Six picks make two pages; the
    /// five-row visible slice alone would still ink `01`.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online ->
    ///   connect::connect_and_login_with_transport ->
    ///   assemble_online_session -> OnlineSession::stage_live_art ->
    ///   GameLoop::ingest_snapshot (splash, room, ITEMSHOP, six
    ///   ITEMBUY picks, CART_RIGHT) -> ScreenGame::click_shop ->
    ///   ShopState::apply_action -> ScreenGame::paint_at ->
    ///   ScreenGame::paint_side -> ShopBoard.cart_pages ->
    ///   paint_shop_cart -> cart_pager_digits_from_pages.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_cart_pager_total_uses_the_full_vector_from_boot() {
        if !archives_present() {
            println!("SKIP live_cart_pager_total_uses_the_full_vector_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_live_item_shop();
        let total_ones = live_shop_rect(&mut session, SHOP_CART_PAGE_TOT_ONES_CODE);
        let current_ones = live_shop_rect(&mut session, SHOP_CART_PAGE_CUR_ONES_CODE);
        let one_page = paint_at_frame(&mut session, 0);

        click_staged_shop_control(&mut session, SHOP_ITEMBUY_FIRST_CODE, SHOP_CHILD_ORIGIN_Y);
        assert_eq!(session.game_mut().shop_cart().len(), 1);
        let one_digit = paint_at_frame(&mut session, 20_000);
        assert!(
            changed_pixels_in_rect(&one_page, &one_digit, total_ones) > 0,
            "the total cell inks its first page"
        );

        for slot in 1..6 {
            click_staged_shop_control(
                &mut session,
                SHOP_ITEMBUY_FIRST_CODE + slot,
                SHOP_CHILD_ORIGIN_Y,
            );
        }
        assert_eq!(session.game_mut().shop_cart().len(), 6);
        assert_eq!(session.game_mut().shop_cart_pages(), 2);
        let two_pages = paint_at_frame(&mut session, 50_000);
        assert!(
            changed_pixels_in_rect(&one_digit, &two_pages, total_ones) > 0,
            "the total cell advances to two pages from the full vector"
        );

        click_staged_shop_control(&mut session, SHOP_CART_RIGHT_CODE, 0);
        assert_eq!(session.game_mut().shop_cart_page(), 1);
        let page_two = paint_at_frame(&mut session, 80_000);
        assert!(
            changed_pixels_in_rect(&two_pages, &page_two, current_ones) > 0,
            "the current-page half advances at 80_000 ms"
        );
        assert_eq!(
            changed_pixels_in_rect(&two_pages, &page_two, total_ones),
            0,
            "the total half stays 02 across a page turn"
        );
        finish(session, gateway.server);
    }

    /// #886 S6/Tier 3: repeated ordinary row picks append fresh cart
    /// rows through the live pointer path; there is no toggle-off.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online ->
    ///   connect::connect_and_login_with_transport ->
    ///   assemble_online_session -> OnlineSession::stage_live_art ->
    ///   GameLoop::ingest_snapshot (splash, room, ITEMSHOP, three
    ///   ITEMBUY1 clicks) -> ScreenGame::click_shop ->
    ///   ShopState::apply_action -> ShopState::toggle_row ->
    ///   ScreenGame::paint_at -> ScreenGame::paint_side ->
    ///   paint_shop_board -> paint_shop_cart -> paint_shop_cart_rows.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_repeated_row_picks_append_cart_rows_from_boot() {
        if !archives_present() {
            println!("SKIP live_repeated_row_picks_append_cart_rows_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_live_item_shop();
        let price_template = live_shop_rect(&mut session, SHOP_CART_PRICE_CODE);
        let row_rects = (0..3)
            .map(|slot| live_shop_rect(&mut session, SHOP_CART_TOGGLE_FIRST_CODE + slot))
            .collect::<Vec<_>>();
        let price_rects = row_rects
            .iter()
            .map(|slot| music_shop_tiled_rect(price_template, slot))
            .collect::<Vec<_>>();
        let empty = paint_at_frame(&mut session, 0);

        click_staged_shop_control(&mut session, SHOP_ITEMBUY_FIRST_CODE, SHOP_CHILD_ORIGIN_Y);
        let first_id = session.game_mut().shop_cart()[0];
        let first = paint_at_frame(&mut session, 20_000);
        assert!(
            changed_pixels_in_rect(&empty, &first, price_rects[0]) > 0,
            "the first pick inks the first cart row"
        );

        for _ in 0..2 {
            click_staged_shop_control(&mut session, SHOP_ITEMBUY_FIRST_CODE, SHOP_CHILD_ORIGIN_Y);
        }
        assert_eq!(
            session.game_mut().shop_cart(),
            vec![first_id, first_id, first_id],
            "each same-id pick appended a record"
        );
        for now_ms in [50_000_u64, 80_000] {
            let frame = paint_at_frame(&mut session, now_ms);
            for (slot, price_rect) in price_rects.iter().enumerate().skip(1) {
                assert!(
                    changed_pixels_in_rect(&first, &frame, *price_rect) > 0,
                    "appended row {slot} inks at {now_ms} ms"
                );
                assert!(
                    white_ink_in_rect(&frame, *price_rect) > 0,
                    "appended row {slot} carries white price ink at {now_ms} ms"
                );
            }
        }
        finish(session, gateway.server);
    }

    /// Tier 3: the item-purchase reply stages the exe's payment-page form
    /// shape. Exe arm: confirm event `0x1398` selects mode `0` in
    /// `FUN_0049d560` (VA `0x49d560`, file `0x9d560`, call at VA `0x49dd9b`);
    /// `FUN_004f38b0` (VA `0x4f38b0`, file `0xf38b0`) writes the URL literal at
    /// VA `0x64b670` and the `USER_INDEX_ID=` key; `FUN_004f3b30` (VA
    /// `0x4f3b30`, file `0xf3b30`) navigates with the form body. Evidence:
    /// `ev_1bffd6268b1a304857afc9096221be04886a4f66562abf82983a926a9ed40537`,
    /// `ev_869b49b7692e197c1ca821cbfdff3adc9e6946cee5700096fb2d6da7d6332b59`,
    /// `ev_b0d4f8f86078d9af4ddc9ace84c08b5f6634fe9402c5f2845478c202efe68005`.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online ->
    ///   connect::connect_and_login_with_transport -> assemble_online_session
    ///   -> GameLoop::ingest_snapshot (splash, room, ITEMSHOP, ITEMBUY1) ->
    ///   ScreenGame::click_shop -> ShopAction::CartPick ->
    ///   ScreenGame::queue_shop_buy_for_reply_probe -> C2S 5000 ->
    ///   scripted S2C 5001 -> OnlineSession::drain_shop_buy ->
    ///   ScreenGame::apply_shop_purchase_reply ->
    ///   ScreenGame::stage_item_shop_purchase_web_request ->
    ///   ItemPurchaseWebRequest::from_query.
    /// The exe's runtime user-index string and bag flag byte have no shell
    /// source, so the staged body keeps their values empty; no request line is
    /// emitted. Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_item_shop_purchase_reply_stages_the_exe_web_request_shape() {
        if !archives_present() {
            println!("SKIP live_item_shop_purchase_reply_stages_the_exe_web_request_shape: missing install-root interface archive");
            return;
        }
        let (gateway, wallet_answer_written) = spawn_wallet_leg_gateway(
            joined_room(0, true),
            Vec::new(),
            [1_111, 2_222, 3_333, 4_444],
        );
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let shop_aim = room_top_tabs()[1].aim;
        enter_item_shop_from_room(&mut session, shop_aim);
        click_staged_shop_control(&mut session, SHOP_ITEMBUY_FIRST_CODE, SHOP_CHILD_ORIGIN_Y);
        assert!(
            !session.game_mut().shop_cart().is_empty(),
            "the staged ITEMBUY row must check a good into the cart"
        );

        session.game_mut().queue_shop_buy_for_reply_probe();
        paint_until_wallet(
            &mut session,
            &wallet_answer_written,
            |wallet| wallet.o2_cash == Some(3_333),
            "5001 prefix",
        );

        let request = session
            .game_mut()
            .item_purchase_web_request()
            .as_ref()
            .cloned()
            .expect("the purchase reply staged a web request");
        assert_eq!(
            request.url, "http://game1.o2jam.com/np/billing/payment/payment_input.aspx?",
            "exe literal at VA 0x64b670"
        );
        assert_eq!(
            request.content_type, "application/x-www-form-urlencoded",
            "exe content type at VA 0x57de00"
        );
        assert_eq!(
            request.form_body, "USER_INDEX_ID=",
            "the exe user-index string and bag flags are still OPEN"
        );
        let navigation = session
            .game_mut()
            .web_form_navigation()
            .as_ref()
            .cloned()
            .expect("the purchase reply staged a form navigation");
        assert_eq!(navigation.method, "POST");
        assert_eq!(
            navigation.header,
            "Content-Type: application/x-www-form-urlencoded\r\n"
        );
        assert_eq!(navigation.target, request.url);
        assert_eq!(navigation.body, request.form_body);
        assert!(
            session.game_mut().shop_cart().is_empty(),
            "the purchase reply still clears the cart after staging"
        );
        finish(session, gateway.server);
    }
}
