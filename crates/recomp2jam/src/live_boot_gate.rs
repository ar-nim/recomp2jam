//! Live-boot staging completeness gate (ticket #58).
//!
//! Retro 2026-11-11: the room-dialog staging (#53), the character
//! fetch, and the splash clock (#54) each passed seam tests while the
//! live window stayed broken, because the suite staged everything by
//! hand. This gate drives the real boot entry
//! ([`crate::connect::connect_and_login_with_transport`] plus
//! [`crate::assemble_online_session`]) against a scripted gateway and
//! asserts everything paint and dispatch can consume lands in one
//! boot: the room create/password dialog sheets, the fetched character
//! info, and the splash hold advancing on the wall clock. Skips
//! cleanly when the install-root archives are absent.

#[cfg(test)]
mod live_boot_gate_tests {
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::mpsc;
    use std::thread;
    use std::time::{Duration, Instant};

    use o2jam_net::frame::decode_frame;
    use o2jam_net::{
        AuthResponse, ChannelList, ChannelLoginResponse, ChannelState, CharacterInfo, Frame,
        Gender, JoinedRoom, Request, Response, RoomList, RoomListEntry, WireMessage, HEADER_LEN,
    };
    use o2jam_render::{pack_xrgb, Frame as RenderFrame, Rgb555Image};
    use o2jam_shell::avatar::{AvatarFigure, FigureLayer, PlacementRole, ScenePlacement};
    use o2jam_shell::screens::game::{PlanetModal, ShopChargeConfirmOutcome};
    use o2jam_shell::screens::paint::{unbound_scene_placements, CHANNEL_DIALOG_SPRITE};
    use o2jam_shell::screens::side::{
        CheckoutNotice, MyRoomPanel, PlanetOptionTab, MYROOM_BAG_FIRST_CODE, MYROOM_SELECT_CODE,
        MYROOM_VACATE_CODE, QUIT_CANCEL_CODE, QUIT_OK_CODE, SHOP_BUYITEM_CODE, SHOP_CHILD_ORIGIN_Y,
        SHOP_ITEMBUY_FIRST_CODE,
    };
    use o2jam_shell::screens::SideScreen;
    use o2jam_shell::staging::{
        read_install_archives, stage_dialog, stage_state, Dialog, MessengerSheet, StageContext,
        State, MESSENGER_SHEETS,
    };
    use o2jam_shell::{GameLoop, InputSnapshot, Screen};

    use crate::{
        assemble_online_session, connect, install_root, setup_online, stage_online_identity,
    };

    /// Read one whole frame off the scripted gateway's socket.
    fn read_frame(stream: &mut TcpStream) -> Frame {
        let mut header = [0u8; 4];
        stream.read_exact(&mut header).unwrap();
        let body_len = u16::from_le_bytes([header[0], header[1]]) as usize;
        let mut rest = vec![0u8; body_len - HEADER_LEN];
        stream.read_exact(&mut rest).unwrap();
        let mut bytes = header.to_vec();
        bytes.extend_from_slice(&rest);
        decode_frame(&bytes).unwrap()
    }

    /// Centre of one staged `Dialog_Question1` button. The origin and
    /// child rect both come from the installed art; no literal aim.
    fn question1_button_center(game: &o2jam_shell::ScreenGame, code: u32) -> (i32, i32) {
        let art = game
            .question1_dialog_art()
            .expect("the MESSAGE sheet is staged");
        let origin = o2jam_shell::screens::paint::dialog_origin(&art.placements);
        let rect = art
            .placements
            .iter()
            .find(|placed| placed.code == code)
            .unwrap_or_else(|| panic!("staged MESSAGE sheet has button {code:#x}"))
            .rect;
        (
            origin.0 + rect.x + i32::try_from(rect.w / 2).expect("button width fits"),
            origin.1 + rect.y + i32::try_from(rect.h / 2).expect("button height fits"),
        )
    }

    /// Drive one native canvas click through the game loop: the same
    /// press/release snapshots the window shell sends for a pointer.
    fn click_canvas(session: &mut impl GameLoop, x: i32, y: i32) {
        session.ingest_snapshot(&InputSnapshot::press_at(x, y));
        session.ingest_snapshot(&InputSnapshot::release_at(x, y));
    }

    /// Paint the open planet modal into a fresh native canvas.
    fn paint_options_frame(session: &mut crate::session::OnlineSession) -> Vec<u32> {
        let mut frame = vec![0u32; 800 * 600];
        session.game_mut().paint(&mut RenderFrame {
            buf: &mut frame,
            w: 800,
            h: 600,
        });
        frame
    }

    /// The 7.55 interface archive holds the dialog sheets the gate
    /// asserts; without it the gate skips (CI has no game data).
    fn archives_present() -> bool {
        o2jam_shell::staging::read_install_archives(&install_root())
            .interface
            .is_some()
    }

    /// The 7.55 playing archive holds the exe-literal sheets (#166);
    /// without it the gate skips only the by-name asserts below.
    fn playing_present() -> bool {
        o2jam_shell::staging::read_install_archives(&install_root())
            .playing
            .is_some()
    }

    /// Script the boot exchange: authorize, channel list, channel
    /// login, room list, then the `GetCharacterInfo` 2001 fetch the
    /// gate asserts. Returns the port and the served character.
    fn spawn_boot_gateway() -> (u16, thread::JoinHandle<CharacterInfo>) {
        spawn_boot_gateway_with_equipment([0; 17])
    }

    /// Same boot, but the fetched hero wears the given equipment table
    /// (the live tester's face-only kit is the #243 oracle).
    fn spawn_boot_gateway_with_equipment(
        equipment: [i32; 17],
    ) -> (u16, thread::JoinHandle<CharacterInfo>) {
        spawn_boot_gateway_with_rooms(equipment, Vec::new())
    }

    /// Same boot, but the 2003 reply carries `rooms` (empty or live).
    fn spawn_boot_gateway_with_rooms(
        equipment: [i32; 17],
        rooms: Vec<RoomListEntry>,
    ) -> (u16, thread::JoinHandle<CharacterInfo>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            let authed = AuthResponse {
                result_code: 0,
                tail: vec![],
            };
            stream.write_all(&authed.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelList.id());
            let listed = ChannelList { channels: vec![] };
            stream.write_all(&listed.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::ChannelLogin.id());
            let entered = ChannelLoginResponse {
                result_code: 0,
                restricted: Some(false),
            };
            stream.write_all(&entered.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelInfo.id());
            stream.write_all(&RoomList { rooms }.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetCharacterInfo.id());
            let hero = CharacterInfo {
                nickname: "gate".to_owned(),
                gender: Gender::Male,
                level: 3,
                equipment,
                ..Default::default()
            };
            stream.write_all(&hero.encode()).unwrap();
            hero
        });
        (port, server)
    }

    /// Script the 1000/1001/1002/1003 boot exchange with real 1003
    /// rows, returning the gateway's observed frame order. The order
    /// is the relay-down story's socket-side pin (close-cp boot-2:
    /// manifest `64caf0c4…8c7208`, citation `30d1b061…2e5290c7`).
    fn spawn_boot_gateway_with_channels(
        channels: Vec<ChannelState>,
    ) -> (u16, thread::JoinHandle<(CharacterInfo, Vec<u16>)>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            serve_boot_frames(&mut stream, channels, None)
        });
        (port, server)
    }

    /// Ordered signals of the relay-notice bracket. A channel gives
    /// the three events one happens-before order; wall-clock stamps
    /// taken on two threads can invert when the gateway thread is
    /// descheduled between its write and its stamp (#754).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum NoticeEvent {
        /// The guarded "1003" answer (RoomList 2003) is on the wire.
        AnswerWritten,
        /// The notice sheet is up in the client.
        SheetShown,
        /// The OK click dismissed the sheet.
        OkClicked,
    }

    /// Handles of a gateway held open across the relay notice.
    struct HeldBootGateway {
        port: u16,
        release: mpsc::Sender<()>,
        events: mpsc::Receiver<NoticeEvent>,
        staged_events: mpsc::Sender<NoticeEvent>,
        server: thread::JoinHandle<(CharacterInfo, Vec<u16>)>,
    }

    /// Same boot, but the socket stays open until the test releases it
    /// after the OK click. The gateway signals its 1003 write on the
    /// wire and checks that no later frame arrives before release. The
    /// socket's quiet window stays a real-time leg: the timing is the
    /// exe behavior pinned by #696.
    fn spawn_boot_gateway_channels_held(channels: Vec<ChannelState>) -> HeldBootGateway {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (release, released) = mpsc::channel();
        let (events_tx, events) = mpsc::channel();
        let staged_events = events_tx.clone();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let (hero, order) = serve_boot_frames(&mut stream, channels, Some(&events_tx));
            released
                .recv()
                .expect("the OK-click guard must release the gateway");
            stream
                .set_read_timeout(Some(Duration::from_millis(100)))
                .unwrap();
            let mut next = [0u8; 1];
            match stream.peek(&mut next) {
                Ok(0) | Err(_) => {}
                Ok(_) => panic!("a gateway frame arrived after the 1003 answer"),
            }
            (hero, order)
        });
        HeldBootGateway {
            port,
            release,
            events,
            staged_events,
            server,
        }
    }

    /// Serve one whole 1000/1001/1002/1003 exchange and return the
    /// observed frame order plus the fetched character. Both gateway
    /// spawns share this script so the quiet-window guard cannot drift
    /// from the boot guard's wire order. A held gateway also receives
    /// a signal at the 1003 write, before any wall clock is read.
    fn serve_boot_frames(
        stream: &mut TcpStream,
        channels: Vec<ChannelState>,
        answer_signal: Option<&mpsc::Sender<NoticeEvent>>,
    ) -> (CharacterInfo, Vec<u16>) {
        let mut order = Vec::new();

        let authorize = read_frame(stream);
        order.push(authorize.id);
        assert_eq!(authorize.id, Request::Authorize.id());
        stream
            .write_all(
                &AuthResponse {
                    result_code: 0,
                    tail: vec![],
                }
                .encode(),
            )
            .unwrap();
        order.push(Response::Authorize.id());

        let listed = read_frame(stream);
        order.push(listed.id);
        assert_eq!(listed.id, Request::GetChannelList.id());
        stream
            .write_all(&ChannelList { channels }.encode())
            .unwrap();
        order.push(Response::GetChannelList.id());

        let login = read_frame(stream);
        order.push(login.id);
        assert_eq!(login.id, Request::ChannelLogin.id());
        stream
            .write_all(
                &ChannelLoginResponse {
                    result_code: 0,
                    restricted: Some(false),
                }
                .encode(),
            )
            .unwrap();
        order.push(Response::ChannelLogin.id());

        let rooms = read_frame(stream);
        order.push(rooms.id);
        assert_eq!(rooms.id, Request::GetChannelInfo.id());
        stream
            .write_all(&RoomList { rooms: vec![] }.encode())
            .unwrap();
        order.push(Response::RoomList.id());
        if let Some(signal) = answer_signal {
            signal.send(NoticeEvent::AnswerWritten).unwrap();
        }

        let fetched = read_frame(stream);
        order.push(fetched.id);
        assert_eq!(fetched.id, Request::GetCharacterInfo.id());
        let hero = CharacterInfo {
            nickname: "gate".to_owned(),
            ..Default::default()
        };
        stream.write_all(&hero.encode()).unwrap();
        order.push(Response::GetCharacterInfo.id());
        (hero, order)
    }

    /// Record the frame clock at every banner change in a window.
    /// The paint seam is the same one the windowed heartbeat drives,
    /// so the returned instants are the client's own advance times.
    fn promo_changes_between(
        game: &mut o2jam_shell::ScreenGame,
        from_ms: u64,
        until_ms: u64,
    ) -> Vec<(u64, u32)> {
        let mut changes = Vec::new();
        let mut shown = game.planet_promo_index();
        let mut buf = vec![0u32; 16 * 12];
        for now_ms in (from_ms..=until_ms).step_by(50) {
            game.paint_at(
                &mut RenderFrame {
                    buf: &mut buf,
                    w: 16,
                    h: 12,
                },
                now_ms,
            );
            let next = game.planet_promo_index();
            if next != shown {
                changes.push((now_ms, next));
                shown = next;
            }
        }
        changes
    }

    /// Waiting room with no wire peers: the self seat still restages
    /// from the fetched hero when the avatar source lands.
    fn self_only_room() -> JoinedRoom {
        JoinedRoom {
            member_id: 0,
            team: 0,
            title: "Jam".to_owned(),
            music_id: 0,
            arena: 2,
            key_mode: 2,
            game_mode: 0,
            difficulty: 0,
            speed: 1,
            has_super_manager: false,
            user_count: 1,
            slots: Vec::new(),
            skills: Vec::new(),
            premium: false,
            champion: None,
            champion_streak: None,
        }
    }

    /// Boot options the windowed entries assemble for a channel login
    /// (the character flag rides the channel, ticket #58).
    fn boot_options(port: u16) -> connect::ConnectOptions {
        connect::ConnectOptions {
            host: "127.0.0.1".to_owned(),
            port,
            user_id: 7,
            token: "gate".to_owned(),
            gender: Gender::Any,
            relay_key1: 0,
            relay_key2: 0,
            channel: Some((1, 2)),
            character: true,
            wallet: false,
            avatar_opa: None,
            join_room: None,
            room_password: String::new(),
            song: None,
        }
    }

    /// OPEN DEVIATION: this gate mixes real live-boot staging facts
    /// (create/password/payment/sheet placement non-emptiness, fetched
    /// hero `nickname == "gate"` and `level == 3`, snapshot-driven gear
    /// modal open and Back close) with parked sheet geometry slots
    /// whose own assertions state the exe mount types stay OPEN (the
    /// type `0x17` music-info mount, 5018 gift-view type `0xc`, emotion
    /// `0xb`, skill `0xd`, nickname `0xe`, title `0xa`, whisper `0x9`,
    /// question2 `0x3`, event `0x13` and conference `0x14` mounts and
    /// Messenger liveness). It also drives a literal gear coordinate
    /// `(729, 580)` and relies on the shell's wall-clock splash hold
    /// rather than an exe clock constant. The staging loader and
    /// ordinal `.bnd` pairing rules themselves are exe-pinned.
    /// Evidence: ev_b883667940629341c301d6ae7e18d4f1fe87bad63ad354c28eb0d0aaf42cc280,
    /// ev_1445bceb62c28504fc37b73ae70a1b20bcd72110bf21f64e99c4a7d5fb16f798.
    /// next evidence step: pin the exe scene-type mount sites listed in
    /// `docs/parked-dialog-mounts.md` and the gear control's staged rect
    /// so parked slots and literal aims can become exe-pinned checks
    /// under #916 (#316).
    #[test]
    fn live_boot_stages_everything_paint_and_dispatch_consume() {
        if !archives_present() {
            println!("SKIP live_boot_stages_everything_paint_and_dispatch_consume: missing install-root interface archive");
            return;
        }
        let (port, server) = spawn_boot_gateway();
        let (report, gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, report.character.as_ref());
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        let game = session.game_mut();
        assert!(
            game.create_room_art_staged(),
            "live boot stages the create-room dialog sheet"
        );
        assert!(
            game.password_art_staged(),
            "live boot stages the password dialog sheet"
        );
        assert!(
            game.payment_art_staged(),
            "live boot stages the payment sheets"
        );
        // Spec #316 story 11: stage_live_scenes also calls
        // stage_shopping_bag_add_parked -> staging::stage_shopping_bag_add_sheet
        // -> ScreenGame::load_shopping_bag_add_sheet. The sheet parks its
        // seven bound rects; the row-pick panel switch stays local.
        assert!(
            game.shopping_bag_add_art_staged(),
            "live boot parks the cart-add sheet rects"
        );
        // Live caller chain: main.rs::run_play -> setup_online ->
        // connect::connect_and_login_with_transport ->
        // assemble_online_session -> session::OnlineSession::stage_live_art
        // -> live_art::stage_live_scenes -> stage_music_info_sheet_parked
        // -> staging::stage_music_info_sheet -> ScreenGame::load_music_info_sheet.
        // Geometry only: the exe's type-0x17 messenger mount stays OPEN.
        assert!(
            game.music_info_sheet_staged(),
            "live boot parks the music-info sheet rects"
        );
        assert!(
            !game.music_info_sheet_placements().is_empty(),
            "the parked music-info slot carries real rects"
        );
        // Live caller chain: main.rs::run_play -> setup_online ->
        // connect::connect_and_login_with_transport ->
        // assemble_online_session -> session::OnlineSession::stage_live_art
        // -> live_art::stage_live_scenes -> stage_gift_view_sheet_parked
        // -> staging::stage_gift_view_sheet -> ScreenGame::load_gift_view_sheet.
        // Geometry only: the exe's 5018 scene type-`0xc` mount stays OPEN.
        assert!(
            game.gift_view_sheet_staged(),
            "live boot parks the gift-view sheet rects"
        );
        assert!(
            !game.gift_view_sheet_placements().is_empty(),
            "the parked gift-view slot carries real rects"
        );
        // Live caller chain: main.rs::run_play -> setup_online ->
        // connect::connect_and_login_with_transport ->
        // assemble_online_session -> session::OnlineSession::stage_live_art
        // -> live_art::stage_live_scenes -> stage_emotion_sheet_parked
        // -> staging::stage_emotion_sheet -> ScreenGame::load_emotion_sheet.
        // Geometry only: the exe's type-`0xb` Waiting mount stays OPEN.
        assert!(
            game.emotion_sheet_staged(),
            "live boot parks the emotion-help sheet rects"
        );
        assert!(
            !game.emotion_sheet_placements().is_empty(),
            "the parked emotion-help slot carries real rects"
        );
        // Live caller chain: main.rs::run_play -> setup_online ->
        // connect::connect_and_login_with_transport ->
        // assemble_online_session -> session::OnlineSession::stage_live_art
        // -> live_art::stage_live_scenes -> stage_skill_info_sheet_parked
        // -> staging::stage_skill_info_sheet -> ScreenGame::load_skill_info_sheet.
        // Geometry only: the exe's type-`0xd` item-skill mount stays OPEN.
        assert!(
            game.skill_info_sheet_staged(),
            "live boot parks the skill-info sheet rects"
        );
        assert!(
            !game.skill_info_sheet_placements().is_empty(),
            "the parked skill-info slot carries real rects"
        );
        // Live caller chain: main.rs::run_play -> setup_online ->
        // connect::connect_and_login_with_transport ->
        // assemble_online_session -> session::OnlineSession::stage_live_art
        // -> live_art::stage_live_scenes -> stage_change_nickname_sheet_parked
        // -> staging::stage_change_nickname_sheet -> ScreenGame::load_change_nickname_sheet.
        // Geometry only: the exe's type-`0xe` Shop/MyRoom mount stays OPEN.
        assert!(
            game.change_nickname_sheet_staged(),
            "live boot parks the nickname sheet rects"
        );
        assert!(
            !game.change_nickname_sheet_placements().is_empty(),
            "the parked nickname slot carries real rects"
        );
        // Live caller chain: main.rs::run_play -> setup_online ->
        // connect::connect_and_login_with_transport ->
        // assemble_online_session -> session::OnlineSession::stage_live_art
        // -> live_art::stage_live_scenes -> stage_change_title_sheet_parked
        // -> staging::stage_change_title_sheet -> ScreenGame::load_change_title_sheet.
        // Geometry only: the exe's type-`0xa` mount stays OPEN.
        assert!(
            game.change_title_sheet_staged(),
            "live boot parks the title sheet rects"
        );
        assert!(
            !game.change_title_sheet_placements().is_empty(),
            "the parked title slot carries real rects"
        );
        // Live caller chain: main.rs::run_play -> setup_online ->
        // connect::connect_and_login_with_transport ->
        // assemble_online_session -> session::OnlineSession::stage_live_art
        // -> live_art::stage_live_scenes -> stage_whisper_sheet_parked
        // -> staging::stage_whisper_sheet -> ScreenGame::load_whisper_sheet.
        // Geometry only: the exe's type-`0x9` Room mount stays OPEN.
        assert!(
            game.whisper_sheet_staged(),
            "live boot parks the whisper sheet rects"
        );
        assert!(
            !game.whisper_sheet_placements().is_empty(),
            "the parked whisper slot carries real rects"
        );
        // Live caller chain: main.rs::run_play -> setup_online ->
        // connect::connect_and_login_with_transport ->
        // assemble_online_session -> session::OnlineSession::stage_live_art
        // -> live_art::stage_live_scenes -> stage_question2_sheet_parked
        // -> staging::stage_question2_sheet -> ScreenGame::load_question2_sheet.
        // Geometry only: the exe's type-`0x3` Waiting mount stays OPEN.
        assert!(
            game.question2_sheet_staged(),
            "live boot parks the question2 sheet rects"
        );
        assert!(
            !game.question2_sheet_placements().is_empty(),
            "the parked question2 slot carries real rects"
        );
        // Live caller chain: main.rs::run_play -> setup_online ->
        // connect::connect_and_login_with_transport ->
        // assemble_online_session -> session::OnlineSession::stage_live_art
        // -> live_art::stage_live_scenes -> stage_event_sheet_parked
        // -> staging::stage_event_sheet -> ScreenGame::load_event_sheet.
        // Geometry only: the exe's type-`0x13` Room mount stays OPEN.
        assert!(
            game.event_sheet_staged(),
            "live boot parks the event sheet rects"
        );
        assert!(
            !game.event_sheet_placements().is_empty(),
            "the parked event slot carries real rects"
        );
        // Live caller chain: main.rs::run_play -> setup_online ->
        // connect::connect_and_login_with_transport ->
        // assemble_online_session -> session::OnlineSession::stage_live_art
        // -> live_art::stage_live_scenes -> stage_conference_sheet_parked
        // -> staging::stage_conference_sheet -> ScreenGame::load_conference_sheet.
        // Geometry only: the exe's type-`0x14` mounts stay OPEN.
        assert!(
            game.conference_sheet_staged(),
            "live boot parks the conference sheet rects"
        );
        assert!(
            !game.conference_sheet_placements().is_empty(),
            "the parked conference slot carries real rects"
        );
        // Live caller chain: main.rs::run_play -> setup_online ->
        // connect::connect_and_login_with_transport ->
        // assemble_online_session -> session::OnlineSession::stage_live_art
        // -> live_art::stage_live_scenes -> stage_interface_scenes ->
        // stage_messenger_sheets -> ScreenGame::load_messenger_sheet
        // (the slot this gate inspects). Geometry only; no sheet opens.
        for sheet in MESSENGER_SHEETS {
            assert!(
                game.messenger_sheet_staged(sheet),
                "live boot parks the {} sheet rects",
                sheet.block_name()
            );
            // The parsed rect count is pinned in the staging guard;
            // `SET` clones add placements in MAIN, so only geometry
            // presence is asserted here.
            assert!(
                !game.messenger_sheet_placements(sheet).is_empty(),
                "parked {} sheet carries placements",
                sheet.block_name()
            );
        }
        if playing_present() {
            assert!(
                game.tutorial_art_staged(),
                "live boot stages the tutorial guide bodies before FIRSTSTEP"
            );
            for sheet in [
                "State_Playing_network.bnd",
                "Avatar_Info.bnd",
                "Map_Avatar.bnd",
            ] {
                assert!(
                    game.byname_art_staged(sheet),
                    "live boot stages the {sheet} literal sheet"
                );
            }
        }
        // No sheet opens at boot: the pinned packs never mount one
        // and no messenger wire shape exists (story 12 is geometry
        // only; N-MOUNT stays OPEN).
        assert!(
            !game.messenger_liveness_open(),
            "staging never opens a Messenger sheet"
        );
        assert_eq!(
            MessengerSheet::from_block("DIALOG_MESSENGER_MAIN"),
            Some(MessengerSheet::Main)
        );
        let hero = game
            .myroom_character()
            .expect("live boot stages the fetched character info");
        assert_eq!(hero.nickname, "gate");
        assert_eq!(hero.level, 3);
        // The splash hold advances on the live wall clock (claims B38):
        // no input, no audio; condition polling only (#52 flake lesson).
        assert_eq!(session.screen(), Screen::Avi);
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut buf = vec![0u32; 16 * 12];
        while session.screen() == Screen::Avi {
            assert!(
                Instant::now() < deadline,
                "splash hold never advanced on the wall clock"
            );
            session.game_mut().paint(&mut RenderFrame {
                buf: &mut buf,
                w: 16,
                h: 12,
            });
            thread::yield_now();
        }
        assert_eq!(session.screen(), Screen::Planet);
        // The live input path reaches the game THROUGH the session's
        // GameLoop impl (the window holds `Box<dyn GameLoop>`). #118's
        // no-input leg: the impl overrode the whole-gesture edge but
        // not the #115 press edges, whose trait defaults were no-ops
        // — presses, releases, and motion vanished while menu_key
        // forwarded fine (Enter worked, clicks and hover did not).
        // The snapshot intake is required now, so the seam cannot
        // recur: every implementor names how it sweeps.
        assert!(
            session.game_mut().planet_modal().is_none(),
            "fresh boot owns a bare planet board"
        );
        {
            let game_loop: &mut dyn o2jam_shell::GameLoop = &mut session;
            game_loop.ingest_snapshot(&o2jam_shell::InputSnapshot::press_at(729, 580)); // gear disc (pinned e2e coord)
            game_loop.ingest_snapshot(&o2jam_shell::InputSnapshot::release_at(729, 580));
        }
        assert!(
            session.game_mut().planet_modal().is_some(),
            "snapshot press/release through the session GameLoop must open the gear dialog"
        );
        session
            .game_mut()
            .menu_key(o2jam_shell::MenuKey::Back, true);
        assert!(
            session.game_mut().planet_modal().is_none(),
            "escape closes the gear dialog after the forwarded gesture"
        );
        let served = server.join().unwrap();
        assert_eq!(served.nickname, "gate");
    }

    /// One synthetic 2003 row; `has_password` stays false so a click
    /// on the first band enters Waiting instead of opening a dialog.
    fn listed_room(number: i32, title: &str) -> RoomListEntry {
        RoomListEntry {
            number,
            state_code: 1,
            title: title.to_owned(),
            has_password: false,
            music_id: 0,
            difficulty: 0,
            key_mode: 2,
            game_mode: 0,
            speed: 1,
            capacity: 8,
            user_count: 1,
            min_level: 0,
            max_level: 0,
            skills: Vec::new(),
            premium: false,
            room_type: 0,
        }
    }

    /// Walk a booted game from the splash to the Room lobby.
    fn enter_room_lobby(game: &mut o2jam_shell::ScreenGame) {
        use o2jam_shell::MenuKey;
        // The scripted gateway lists no channels; stage one active row
        // so the offline menu walk has a channel to enter. Rooms stay
        // exactly what the 2003 reply staged.
        game.set_channels(vec![o2jam_net::ChannelState {
            gateway_id: 1,
            channel_id: 2,
            capacity: 100,
            population: 5,
            active: true,
        }]);
        game.menu_key(MenuKey::Back, true);
        game.ingest_snapshot(&o2jam_shell::InputSnapshot::click_at(136, 88));
        // The scripted gateway has no relay, so the boot arms the
        // relay-down notice over the channel frame (#348); dismiss
        // it before the Enter that opens the Room lobby.
        assert_eq!(game.planet_modal(), Some(PlanetModal::RelayDown));
        game.menu_key(MenuKey::Back, true);
        game.menu_key(MenuKey::Confirm, true);
        assert_eq!(game.screen(), Screen::Room);
    }

    /// Exe statics: 2003 (`0x7d3`) wire handler `FUN_0055b710` reads i32
    /// row count into `DAT_0076fc98`, reads that many rows via
    /// `FUN_0055b780`, and posts `FUN_00478d50(0x12, 0x7d3, 0, 0)`. Room's
    /// `0x7d3` UI arm in `FUN_00490950` runs `FUN_00492300`, which first
    /// calls `FUN_005251b0(0)` on all six row controls `0x1301201b + row`
    /// (null argument clears record pointer `+0x64` and disables the
    /// control enable word via `FUN_00409bd0(0)`) before filling only
    /// `0..DAT_0076fc98`. An empty 2003 therefore leaves zero clickable
    /// room rows. Our `set_rooms` replaces the stored row vector and
    /// resets `room_page_start`.
    /// Evidence: ev_1445bceb62c28504fc37b73ae70a1b20bcd72110bf21f64e99c4a7d5fb16f798,
    /// ev_a41ee5df5bdcd604860fff6a5c2a3f4bc19e01dc26f6d2fd2dc944e50dee588f,
    /// ev_8e39ae6f21a16b165b7adc296de41dfe13aa5afe106fa0ea56415fab9107d02d,
    /// ev_25b28b0629813624020079a479d35bc0947b56e2e48154b79da5f69f86d5d5ac.
    /// Live chain: main.rs::run_play -> main.rs::setup_online ->
    /// connect::connect_and_login_with_transport -> main.rs::stage_online_rooms
    /// -> ScreenGame::set_rooms -> listed_rooms / click_dispatch.
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn empty_2003_on_online_entry_clears_stale_clickable_rows() {
        let (port, server) = spawn_boot_gateway_with_rooms([0; 17], Vec::new());
        let host = Some("127.0.0.1".to_owned());
        let token = Some("gate".to_owned());
        let mut game = o2jam_shell::ScreenGame::new();
        game.set_rooms(vec![listed_room(3, "Stale")]);
        let _transport = setup_online(
            &mut game,
            true,
            &host,
            Some(7),
            &token,
            None,
            port,
            Some(1),
            Some(2),
            None,
            "",
            None,
            0,
            0,
            0,
        )
        .unwrap()
        .expect("online entry returns the live transport");
        assert!(
            game.listed_rooms().is_empty(),
            "an empty 2003 reply must replace the stale room rows"
        );
        enter_room_lobby(&mut game);
        game.ingest_snapshot(&o2jam_shell::InputSnapshot::click_at(400, 154));
        assert_eq!(
            game.screen(),
            Screen::Room,
            "no stale row may stay clickable after an empty list"
        );
        server.join().unwrap();
    }

    /// Non-empty arm of the 2003 replacement rule: exe `FUN_0055b710`
    /// sets wire count `DAT_0076fc98`, `FUN_00492300` clears all six row
    /// controls (`FUN_005251b0(0)` on `0x1301201b + row`, null record and
    /// enable word 0 in `FUN_005251b0`) and refills only from
    /// `0..DAT_0076fc98` (`0x76fc98` row records stride `0xb4`). The
    /// shell `set_rooms` replaces the previous vector rather than
    /// appending, so `WireOne` and `WireTwo` appear and stale row 5 is
    /// gone.
    /// Evidence: ev_1445bceb62c28504fc37b73ae70a1b20bcd72110bf21f64e99c4a7d5fb16f798,
    /// ev_a41ee5df5bdcd604860fff6a5c2a3f4bc19e01dc26f6d2fd2dc944e50dee588f,
    /// ev_8e39ae6f21a16b165b7adc296de41dfe13aa5afe106fa0ea56415fab9107d02d,
    /// ev_25b28b0629813624020079a479d35bc0947b56e2e48154b79da5f69f86d5d5ac.
    /// Live chain: main.rs::run_play -> main.rs::setup_online ->
    /// connect::connect_and_login_with_transport -> main.rs::stage_online_rooms
    /// -> ScreenGame::set_rooms -> listed_rooms.
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn non_empty_2003_on_online_entry_replaces_stale_rows_with_wire_rows() {
        let wire_rooms = vec![listed_room(3, "WireOne"), listed_room(7, "WireTwo")];
        let (port, server) = spawn_boot_gateway_with_rooms([0; 17], wire_rooms.clone());
        let host = Some("127.0.0.1".to_owned());
        let token = Some("gate".to_owned());
        let mut game = o2jam_shell::ScreenGame::new();
        game.set_rooms(vec![listed_room(5, "Stale")]);
        let _transport = setup_online(
            &mut game,
            true,
            &host,
            Some(7),
            &token,
            None,
            port,
            Some(1),
            Some(2),
            None,
            "",
            None,
            0,
            0,
            0,
        )
        .unwrap()
        .expect("online entry returns the live transport");
        let titles: Vec<&str> = game
            .listed_rooms()
            .iter()
            .map(|room| room.title.as_str())
            .collect();
        assert_eq!(titles, vec!["WireOne", "WireTwo"]);
        server.join().unwrap();
    }

    /// Ticket #356 live chain: `live_boot_gate` test ->
    /// `connect::connect_and_login_with_transport` ->
    /// `assemble_online_session` -> `OnlineSession`'s `GameLoop::lane_key`
    /// -> `ScreenGame::lane_key`. The exe keeps the splash on Space and
    /// the other lane binds (`~/scratch/wt24-rig/key-space/`); only
    /// Escape is the pinned fast dismiss (`avi-hold/run3-escape/`).
    #[test]
    fn live_boot_lane_press_keeps_the_splash_then_escape_dismisses_it() {
        if !archives_present() {
            println!("SKIP live_boot_lane_press_keeps_the_splash_then_escape_dismisses_it: missing install-root interface archive");
            return;
        }
        let (port, server) = spawn_boot_gateway();
        let (report, gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, report.character.as_ref());
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        assert_eq!(session.screen(), Screen::Avi);
        {
            let game_loop: &mut dyn GameLoop = &mut session;
            game_loop.lane_key(3, true); // Space, the pinned lane-3 bind
            game_loop.lane_key(3, false);
            assert_eq!(
                game_loop.screen_name(),
                "avi",
                "a live lane press must not skip the splash hold"
            );
        }
        assert_eq!(session.screen(), Screen::Avi);
        session
            .game_mut()
            .menu_key(o2jam_shell::MenuKey::Back, true);
        assert_eq!(session.screen(), Screen::Planet, "Escape reaches Planet");
        server.join().unwrap();
    }

    /// Ticket #359 live chain: `live_boot_gate` test ->
    /// `connect::connect_and_login_with_transport` ->
    /// `assemble_online_session` (stages `Dialog_Option_*.bnd`) ->
    /// `OnlineSession`'s `GameLoop::ingest_snapshot` (gear press/release)
    /// -> `ScreenGame::click_planet` -> `planet_board.open_modal(Options)`
    /// -> `ScreenGame::paint` -> `paint_planet_options` over the open
    /// tab's staged sheet. The b3/b4 exe captures (manifest sha256
    /// `4f0428d0…` / `e2241ab5…`, `options.png` `333f9bae…` / `6d17a781…`)
    /// pin Sound sliders as the first sheet.
    #[test]
    fn live_boot_gear_opens_the_pinned_sound_sheet() {
        if !archives_present() {
            println!("SKIP live_boot_gear_opens_the_pinned_sound_sheet: missing install-root interface archive");
            return;
        }
        let (port, server) = spawn_boot_gateway();
        let (report, gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, report.character.as_ref());
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        assert_eq!(session.screen(), Screen::Avi);
        session
            .game_mut()
            .menu_key(o2jam_shell::MenuKey::Back, true);
        assert_eq!(session.screen(), Screen::Planet);
        {
            let game_loop: &mut dyn GameLoop = &mut session;
            game_loop.ingest_snapshot(&o2jam_shell::InputSnapshot::press_at(729, 580));
            game_loop.ingest_snapshot(&o2jam_shell::InputSnapshot::release_at(729, 580));
        }
        assert!(
            session.game_mut().planet_modal().is_some(),
            "gear press opens the options modal"
        );
        assert_eq!(
            session.game_mut().planet_option_tab(),
            PlanetOptionTab::Sound,
            "b3/b4 pin the four volume sliders as the first sheet"
        );
        // The painter reads the open tab's staged `.bnd` sheet: paint
        // Sound, flip to Key through the switch, and require the frame
        // to change. A constant flip with no painter wiring stays red.
        let mut sound_frame = vec![0u32; 800 * 600];
        let mut key_frame = vec![0u32; 800 * 600];
        session.game_mut().paint(&mut RenderFrame {
            buf: &mut sound_frame,
            w: 800,
            h: 600,
        });
        session.game_mut().switch_option_tab(PlanetOptionTab::Key);
        session.game_mut().paint(&mut RenderFrame {
            buf: &mut key_frame,
            w: 800,
            h: 600,
        });
        assert_ne!(sound_frame, key_frame, "the painter shows the open sheet");
        server.join().unwrap();
    }

    /// Ticket #854: driven tab switches must flip the painted sheet.
    /// Live chain: main.rs::run_online -> assemble_online_session ->
    /// live_boot_gate boot -> GameLoop::ingest_snapshot ->
    /// ScreenGame::apply_pointer_down -> click_dispatch -> click_planet
    /// -> click_planet_modal -> click_options_dialog ->
    /// OptionsDialog::click -> PlanetOptionTab::switch_tab ->
    /// paint_planet_options. Real `Dialog_Option_*.bnd` children are
    /// parent-relative: origin (217,42) + rect. The journey Sound aim
    /// (405,123) is the *selected* Sound tab's own centre on the exe
    /// first-open sheet, so a no-op there is correct; from the Game
    /// sheet the same aim is Game SOUNDSET. Game aim (509,123) is
    /// Sound GAMESET. The Key tab's paired exe frame stays OPEN (#854).
    #[test]
    fn live_boot_driven_tab_clicks_repaint_sound_and_game_sheets() {
        if !archives_present() {
            println!("SKIP live_boot_driven_tab_clicks_repaint_sound_and_game_sheets: missing install-root interface archive");
            return;
        }
        let (port, server) = spawn_boot_gateway();
        let (report, gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, report.character.as_ref());
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        session
            .game_mut()
            .menu_key(o2jam_shell::MenuKey::Back, true);
        assert_eq!(session.screen(), Screen::Planet);
        click_canvas(&mut session, 729, 580);
        assert_eq!(
            session.game_mut().planet_modal(),
            Some(PlanetModal::Options)
        );
        assert_eq!(
            session.game_mut().planet_option_tab(),
            PlanetOptionTab::Sound
        );

        let sound_frame = paint_options_frame(&mut session);
        click_canvas(&mut session, 509, 123);
        assert_eq!(
            session.game_mut().planet_option_tab(),
            PlanetOptionTab::Game,
            "the staged Sound GAMESET child switches to Game"
        );
        let game_frame = paint_options_frame(&mut session);
        assert_ne!(sound_frame, game_frame, "the Game sheet reaches the canvas");

        click_canvas(&mut session, 405, 123);
        assert_eq!(
            session.game_mut().planet_option_tab(),
            PlanetOptionTab::Sound,
            "the staged Game SOUNDSET child switches back to Sound"
        );
        let sound_again = paint_options_frame(&mut session);
        assert_ne!(game_frame, sound_again, "the Sound sheet repaints");

        click_canvas(&mut session, 300, 125);
        assert_eq!(
            session.game_mut().planet_option_tab(),
            PlanetOptionTab::Key,
            "the staged Sound KEYSET child switches to Key"
        );
        let key_frame = paint_options_frame(&mut session);
        assert_ne!(sound_again, key_frame, "the Key sheet repaints");
        // Paired exe Key-tab frame stays OPEN (#854): this guard proves
        // the driven Rust leg only, not exe pixel parity for that sheet.
        server.join().unwrap();
    }

    /// Archive-staging paint contract: live boot must mount the staged
    /// State side art into the side overlay slots so Shop, MusicShop,
    /// MyRoom and Payment each paint non-zero pixels from the Room
    /// lobby and return on `leave_side()`. Only non-black output and
    /// side transitions are asserted — no capture-pinned pixel values —
    /// so this checks the staging mount path, backed by the exe scene
    /// loader (`FUN_0048a060`) and ordinal `.bnd` rect pairing
    /// (`FUN_00548640`).
    /// Evidence: ev_b883667940629341c301d6ae7e18d4f1fe87bad63ad354c28eb0d0aaf42cc280,
    /// ev_1445bceb62c28504fc37b73ae70a1b20bcd72110bf21f64e99c4a7d5fb16f798.
    /// Live chain: main.rs::run_play -> setup_online ->
    /// connect::connect_and_login_with_transport -> assemble_online_session
    /// -> OnlineSession::stage_live_art -> stage_live_scenes -> visit_side
    /// -> mount_staged_side_art -> paint.
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn live_boot_side_entry_paints_staged_art() {
        use o2jam_render::{NATIVE_HEIGHT, NATIVE_WIDTH};
        use o2jam_shell::screens::side::SideScreen;

        if !archives_present() {
            println!("SKIP live_boot_side_entry_paints_staged_art: missing install-root interface archive");
            return;
        }
        let (port, server) = spawn_boot_gateway();
        let (report, gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, report.character.as_ref());
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        let width = usize::try_from(NATIVE_WIDTH).unwrap_or(1);
        let height = usize::try_from(NATIVE_HEIGHT).unwrap_or(1);
        let game = session.game_mut();
        for lobby in [Screen::Planet, Screen::Channel, Screen::Room] {
            assert!(
                game.enter_screen(lobby),
                "gate reaches the room lobby through {lobby:?}"
            );
        }
        for side in [
            SideScreen::Shop,
            SideScreen::MusicShop,
            SideScreen::MyRoom,
            SideScreen::Payment,
        ] {
            assert!(
                game.visit_side(side),
                "room opens {side:?} on the live path"
            );
            let mut buf = vec![0u32; width * height];
            game.paint(&mut RenderFrame {
                buf: &mut buf,
                w: width,
                h: height,
            });
            assert!(
                buf.iter().any(|pixel| *pixel != 0),
                "live-path {side:?} paints fully black from the room"
            );
            assert!(game.leave_side(), "{side:?} returns to the room");
        }

        server.join().unwrap();
    }

    /// OPEN DEVIATION: the client-area RGB check compares pixel
    /// `(400, 300)` within tolerance 1 against capture-pinned RGB
    /// `(25, 24, 25)` (b8 capture, manifest `f9d4a695...`, image
    /// `27fd5435...`) and clicks literal charge coordinate `(92, 355)`.
    /// The Cash Charge view is a native stand-in for the IE `WebCtrl32`
    /// web client (RGB555 decode `(24,24,24)` vs captured `(25,24,25)` is
    /// explicitly reconciled by the test). Exe window hub `FUN_005a5190`
    /// routes `0x232` high word `0x12` to `FUN_0045e450` and state word
    /// `0xc` to `FUN_004f3d00`; the `State_Shop` chrome staging itself
    /// uses `FUN_0048a060` and `FUN_00548640` ordinal rect pairing.
    /// Evidence: ev_7139c945f523bbd1a2933ac5b4eae1772322fcb082de4b22053dedb8f1e07369,
    /// ev_b883667940629341c301d6ae7e18d4f1fe87bad63ad354c28eb0d0aaf42cc280,
    /// ev_1445bceb62c28504fc37b73ae70a1b20bcd72110bf21f64e99c4a7d5fb16f798.
    /// next evidence step: pin `FUN_0045e450` and `FUN_004f3d00` web
    /// client rect/creation flags and the charge-money control rect in
    /// `Dialog_ChargeCash` statics under #916 (#362).
    #[test]
    fn live_boot_itemshop_charge_plate_paints_cash_charge_chrome() {
        if !archives_present() {
            println!("SKIP live_boot_itemshop_charge_plate_paints_cash_charge_chrome: missing install-root interface archive");
            return;
        }
        let (port, server) = spawn_boot_gateway();
        let (report, gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, report.character.as_ref());
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        let game = session.game_mut();
        for lobby in [Screen::Planet, Screen::Channel, Screen::Room] {
            assert!(
                game.enter_screen(lobby),
                "gate reaches the shop lobby through {lobby:?}"
            );
        }
        assert!(
            game.cash_charge_art_staged(),
            "live boot stages the Cash Charge frame and close"
        );
        assert!(game.visit_side(SideScreen::Shop));
        game.click_shop(92, 355);
        assert_eq!(
            game.side(),
            Some(SideScreen::Payment),
            "Item Shop charge plate opens the Cash Charge view"
        );
        let mut buf = vec![0u32; 800 * 600];
        game.paint(&mut RenderFrame {
            buf: &mut buf,
            w: 800,
            h: 600,
        });
        // The b8 capture reads RGB (25,24,25) in the client area;
        // the exe's RGB555 body decodes to (24,24,24) here, one step
        // per captured channel. Both pin the same black web client.
        let client = buf[300 * 800 + 400];
        let channels = [(client >> 16) as u8, (client >> 8) as u8, client as u8];
        for (painted, captured) in channels.into_iter().zip([25, 24, 25]) {
            assert!(
                painted.abs_diff(captured) <= 1,
                "exe-pinned web client colour at the Cash Charge rect: {channels:?}"
            );
        }
        assert_ne!(
            buf[300 * 800 + 180],
            client,
            "staged frame chrome borders the web client"
        );
        assert!(
            game.take_shop_buy().is_none(),
            "charge plate queues no purchase send"
        );
        server.join().unwrap();
    }

    /// OPEN DEVIATION: row pick `(238, 263)` and BUYITEM `(41, 574)` are
    /// capture-recipe coordinates from #867, the item table is a
    /// synthetic one-row fixture, and the pixel checks are envelopes
    /// (`changed > half` and `leaked == 0`). The sheet's OK behavior is
    /// also a shell local outcome stand-in: the test expects `Committed`
    /// with `take_shop_buy() == None` and says purchase wire stays OPEN.
    /// In the exe `FUN_00499760` cash-shortfall arms post
    /// `FUN_00478c90(2, 0x14200004, &0x648b38, 0)` — a type-2 sheet with
    /// caption `0x648b38` ("O2CASH is insufficient. Charge O2CASH?") and
    /// code `0x14200004`, which is the Shop charge-money code whose own
    /// arm posts `0x12` to open Cash Charge rather than an item buy.
    /// Evidence: ev_233402a81250dd6a9bc6656ba50bc979cc4430ecf18d584c88759a20c27903b3,
    /// ev_97274f555dbb87167dbc12805366aaf363ca143e6506f7c59ecfe5f5b5b63b45,
    /// ev_1445bceb62c28504fc37b73ae70a1b20bcd72110bf21f64e99c4a7d5fb16f798.
    /// next evidence step: trace the dialog OK dispatch for code
    /// `0x14200004` (confirm dialog OK handler -> charge-money `0x14200004`
    /// arm) and replace literal click aims with staged control centers
    /// under #916 (#867).
    #[test]
    fn live_boot_cart_row_buy_paints_the_native_message_sheet() {
        if !archives_present() {
            println!("SKIP live_boot_cart_row_buy_paints_the_native_message_sheet: missing install-root interface archive");
            return;
        }
        let (port, server) = spawn_boot_gateway();
        let (report, gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, report.character.as_ref());
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        for lobby in [Screen::Planet, Screen::Channel, Screen::Room] {
            assert!(
                session.game_mut().enter_screen(lobby),
                "gate reaches the shop lobby through {lobby:?}"
            );
        }
        assert!(
            session.game_mut().question1_dialog_art().is_some(),
            "live boot stages the MESSAGE sheet the cart BUYITEM posts"
        );
        assert!(session.game_mut().visit_side(SideScreen::Shop));
        let mut before = vec![0u32; 800 * 600];
        session.paint(&mut RenderFrame {
            buf: &mut before,
            w: 800,
            h: 600,
        });
        session
            .game_mut()
            .set_shop_catalog(&o2jam_file::AvatarItemTable {
                rows: vec![o2jam_file::AvatarItemRow {
                    item_id: 1,
                    item_type: 0,
                    price: 4500,
                    // Cash-only class: the won word `+0x14` carries the
                    // price, so the row pick stages a won cart record.
                    params: [0, 4500, 0, 0],
                    flags: (2, 0),
                    name: "W6Good".to_owned(),
                    description: String::new(),
                    sprites: Vec::new(),
                }],
            });

        session.ingest_snapshot(&InputSnapshot::click_at(238, 263));
        assert_eq!(
            session.game_mut().shop_cart(),
            vec![1],
            "row pick staged a cart row"
        );
        assert_eq!(
            session.game_mut().shop_panel(),
            o2jam_shell::screens::side::ShopPanel::ShoppingBag
        );

        session.ingest_snapshot(&InputSnapshot::click_at(41, 574));
        assert!(
            session.game_mut().shop_charge_confirm_open(),
            "BUYITEM posted the native MESSAGE sheet"
        );
        assert_eq!(
            session.game_mut().shop_checkout_notice(),
            Some(CheckoutNotice::InsufficientCash),
            "the sheet uses the pinned O2CASH caption"
        );
        assert_eq!(
            session.game_mut().take_shop_buy(),
            None,
            "no invented 5000 on the buy leg"
        );
        let mut after = vec![0u32; 800 * 600];
        session.paint(&mut RenderFrame {
            buf: &mut after,
            w: 800,
            h: 600,
        });
        let changed = (190..410)
            .flat_map(|y| (240..560).map(move |x| y * 800 + x))
            .filter(|index| before[*index] != after[*index])
            .count();
        assert!(
            changed > (410 - 190) * (560 - 240) / 2,
            "the MESSAGE sheet must repaint the exe sheet region, changed={changed}"
        );
        // No shop overlay may leak through the sheet: compare the live
        // pixels with the same staged sheet painted on a blank frame.
        let mut sheet_only = vec![0u32; 800 * 600];
        {
            let mut frame = RenderFrame {
                buf: &mut sheet_only,
                w: 800,
                h: 600,
            };
            o2jam_shell::screens::paint::paint_shop_charge_confirm(
                &mut frame,
                session.game_mut().question1_dialog_art(),
            );
        }
        let leaked = (220..390)
            .flat_map(|y| (260..530).map(move |x| y * 800 + x))
            .filter(|index| after[*index] != sheet_only[*index])
            .count();
        assert_eq!(
            leaked, 0,
            "the sheet must cover the shop board it posts over, leaked={leaked}"
        );

        // Both choices come from the staged sheet's own OK and CANCEL
        // rects. The test clicks OK and reads the local outcome; the
        // purchase wire stays OPEN and no opcode is claimed.
        let ok = question1_button_center(session.game_mut(), QUIT_OK_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(ok.0, ok.1));
        assert!(
            !session.game_mut().shop_charge_confirm_open(),
            "OK dismissed the MESSAGE sheet"
        );
        assert_eq!(
            session.game_mut().shop_charge_confirm_outcome(),
            Some(ShopChargeConfirmOutcome::Committed)
        );
        assert_eq!(
            session.game_mut().take_shop_buy(),
            None,
            "the OK sends no buy opcode"
        );
        // CANCEL has its own staged rect: reopen the sheet and click it.
        session.ingest_snapshot(&InputSnapshot::click_at(41, 574));
        assert!(session.game_mut().shop_charge_confirm_open());
        let cancel = question1_button_center(session.game_mut(), QUIT_CANCEL_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(cancel.0, cancel.1));
        assert_eq!(
            session.game_mut().shop_charge_confirm_outcome(),
            Some(ShopChargeConfirmOutcome::Cancelled)
        );
        assert!(!session.game_mut().shop_charge_confirm_open());
        server.join().unwrap();
    }

    /// OPEN DEVIATION: snapshot click point `(92, 355)` is the b8
    /// capture-pinned charge point, the pixel check is a changed-pixel
    /// envelope (`changed > half` of `(190..630, 58..564)`), and pixel
    /// `(400, 300)` is pinned within tolerance 1 to capture RGB
    /// `(25, 24, 25)` for the Cash Charge web client stand-in. Exe hub
    /// `FUN_005a5190` routes `0x232` UI events (`0x12` high word to
    /// `FUN_0045e450`, state `0xc` to `FUN_004f3d00`); staging pairing
    /// follows `FUN_0048a060` and `FUN_00548640`.
    /// Evidence: ev_7139c945f523bbd1a2933ac5b4eae1772322fcb082de4b22053dedb8f1e07369,
    /// ev_b883667940629341c301d6ae7e18d4f1fe87bad63ad354c28eb0d0aaf42cc280,
    /// ev_1445bceb62c28504fc37b73ae70a1b20bcd72110bf21f64e99c4a7d5fb16f798.
    /// next evidence step: pin the charge plate control code/rect and
    /// Cash Charge web rect in exe statics and derive aims from staged
    /// placements under #916 (#362).
    #[test]
    fn live_boot_charge_plate_snapshot_click_paints_chrome() {
        if !archives_present() {
            println!("SKIP live_boot_charge_plate_snapshot_click_paints_chrome: missing install-root interface archive");
            return;
        }
        let (port, server) = spawn_boot_gateway();
        let (report, gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, report.character.as_ref());
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        for lobby in [Screen::Planet, Screen::Channel, Screen::Room] {
            assert!(
                session.game_mut().enter_screen(lobby),
                "gate reaches the shop lobby through {lobby:?}"
            );
        }
        assert!(
            session.game_mut().cash_charge_art_staged(),
            "live boot stages the Cash Charge chrome"
        );
        assert!(session.game_mut().visit_side(SideScreen::Shop));
        let mut before = vec![0u32; 800 * 600];
        let mut after = vec![0u32; 800 * 600];
        let paint = |session: &mut crate::session::OnlineSession, buf: &mut [u32]| {
            session.paint(&mut RenderFrame {
                buf,
                w: 800,
                h: 600,
            });
        };
        paint(&mut session, &mut before);

        session.ingest_snapshot(&o2jam_shell::InputSnapshot::click_at(92, 355));

        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Payment),
            "the live snapshot click opens the Cash Charge view"
        );
        paint(&mut session, &mut after);
        let changed = (58..564)
            .flat_map(|y| (190..630).map(move |x| y * 800 + x))
            .filter(|index| before[*index] != after[*index])
            .count();
        assert!(
            changed > (564 - 58) * (630 - 190) / 2,
            "the click repaints the b8 web-client region, changed={changed}"
        );
        let client = after[300 * 800 + 400];
        let channels = [(client >> 16) as u8, (client >> 8) as u8, client as u8];
        for (painted, captured) in channels.into_iter().zip([25, 24, 25]) {
            assert!(
                painted.abs_diff(captured) <= 1,
                "exe-pinned web client colour after the live click: {channels:?}"
            );
        }
        server.join().unwrap();
    }

    /// OPEN DEVIATION: both click aims — charge plate `(92, 355)` and
    /// close X `(590, 23)` — and the `[25, 24, 25]` web-client color
    /// negative check are pinned from b8 / boot-3 captures (manifest
    /// `391212db…`, post-X frame `ce0e0970…`), not derived from staged
    /// close/control rects (compare the shell's own OPEN DEVIATION label
    /// on `cash_charge_close_press_hits_the_b8_sprite_anchor`). Exe
    /// window hub `FUN_005a5190` routes Cash Charge web teardown through
    /// `0x232` (`0x45e450` / state `0xc` `0x4f3d00`); `State_Shop` art
    /// stages through `FUN_0048a060` / `FUN_00548640`.
    /// Evidence: ev_7139c945f523bbd1a2933ac5b4eae1772322fcb082de4b22053dedb8f1e07369,
    /// ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8,
    /// ev_b883667940629341c301d6ae7e18d4f1fe87bad63ad354c28eb0d0aaf42cc280.
    /// next evidence step: pin the `Dialog_ChargeCash` close control code
    /// and staged `.bnd` rect in exe statics and aim via staged rect under
    /// #916 (#430).
    #[test]
    fn live_boot_charge_plate_close_press_returns_to_host_board() {
        if !archives_present() {
            println!("SKIP live_boot_charge_plate_close_press_returns_to_host_board: missing install-root interface archive");
            return;
        }
        let (port, server) = spawn_boot_gateway();
        let (report, gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, report.character.as_ref());
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        for lobby in [Screen::Planet, Screen::Channel, Screen::Room] {
            assert!(
                session.game_mut().enter_screen(lobby),
                "gate reaches the shop lobby through {lobby:?}"
            );
        }
        assert!(session.game_mut().visit_side(SideScreen::Shop));
        session.ingest_snapshot(&InputSnapshot::click_at(92, 355));
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Payment),
            "the charge plate opens the Cash Charge view"
        );

        session.ingest_snapshot(&InputSnapshot::click_at(590, 23));

        assert_eq!(
            session.game_mut().side(),
            None,
            "the pinned X press dismisses the Cash Charge view"
        );
        let mut buf = vec![0u32; 800 * 600];
        session.paint(&mut RenderFrame {
            buf: &mut buf,
            w: 800,
            h: 600,
        });
        let client = buf[300 * 800 + 400];
        let channels = [(client >> 16) as u8, (client >> 8) as u8, client as u8];
        assert!(
            channels
                .into_iter()
                .zip([25, 24, 25])
                .any(|(a, b)| a.abs_diff(b) > 1),
            "the web-client colour is gone after the close press: {channels:?}"
        );
        assert!(
            session.game_mut().take_shop_buy().is_none(),
            "the close press queues no purchase send"
        );
        server.join().unwrap();
    }

    /// Installed-catalog staging contract: on a default list-only login
    /// (no `--avatar-opa`, no character fetch) the shell stages the
    /// shop goods, slot-0 portraits, music-shop rows and lanking rows
    /// from the installed `avatar.opa` item table (`Itemdata_Korea.dat`,
    /// loaded in exe by `FUN_0052cff0` and staged in Shop init flow
    /// `FUN_004984d0`) and installed `OJNList.dat`, while leaving the
    /// shop avatar pane unstaged (`shop_avatar_staged() == false`) rather
    /// than inventing a hero figure when no character record arrived.
    /// Asserts non-emptiness and pane presence flags only — no pixel
    /// literals.
    /// Evidence: ev_8e39ae6f21a16b165b7adc296de41dfe13aa5afe106fa0ea56415fab9107d02d,
    /// ev_95068a475132ca2c8600aacb67f0ecc91cebdce39b41d93655256d6759e29dc6.
    /// Live chain: main.rs::run_play -> main.rs::setup_online ->
    /// connect::connect_and_login_with_transport -> stage_online_identity
    /// -> set_avatar_source / set_song_catalog -> assemble_online_session
    /// -> shop_visible_goods / shop_item_portrait_count /
    /// music_shop_visible_rows / lanking_visible_songs / shop_avatar_staged.
    /// Archives absent -> skip cleanly (CI has no game data).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn live_boot_default_stages_shop_catalog() {
        if !install_root().join("O2Jam/Image/avatar.opa").exists() {
            println!("SKIP live_boot_default_stages_shop_catalog: missing install-root avatar.opa");
            return;
        }
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            let authed = AuthResponse {
                result_code: 0,
                tail: vec![],
            };
            stream.write_all(&authed.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelList.id());
            let listed = ChannelList { channels: vec![] };
            stream.write_all(&listed.encode()).unwrap();
        });
        // The default boot: online, but list-only — no gateway or
        // channel ids (so no character fetch), no `--avatar-opa`.
        let mut game = o2jam_shell::ScreenGame::new();
        let host = Some("127.0.0.1".to_owned());
        let user_id = Some(7);
        let token = Some("gate".to_owned());
        let transport = setup_online(
            &mut game, true, &host, user_id, &token, None, port, None, None, None, "", None, 0, 0,
            0,
        )
        .unwrap()
        .expect("online setup returns the live transport");
        let (gateway, pending_room, pending_song, _login) = transport;
        assert!(pending_room.is_none(), "default boot stages no room join");
        assert!(pending_song.is_none(), "default boot stages no song pick");
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        let game = session.game_mut();
        assert!(
            !game.shop_visible_goods().is_empty(),
            "default live boot stages the shop catalog"
        );
        assert!(
            game.shop_item_portrait_count() > 0,
            "default live boot resolves slot-0 shop portraits for the goods cards (#363)"
        );
        assert!(
            !game.music_shop_visible_rows().is_empty(),
            "default live boot stages the music-shop board from the installed song catalog"
        );
        assert!(
            !game.lanking_visible_songs().is_empty(),
            "default live boot stages the lanking board from the installed song catalog"
        );
        assert!(
            !game.shop_avatar_staged(),
            "default boot stages no avatar pane without a fetched hero (never invented)"
        );
        server.join().unwrap();
    }

    /// Corrected exe statics for Shop entry (`FUN_004984d0`, VA `0x4984d0`
    /// / file `0x984d0` — ctor is `FUN_00497f60` at file `0x97f60`):
    /// ctor `0x497f60` zeroes byte `+0x58` and byte `+0x59` and stores
    /// dword `0xc` at `in_ECX[0x17]`, i.e. byte offset `+0x5c` (NOT
    /// `+0x58`); `0x4984d0` calls vtable slot `+0x2c` (`0x6485e8` ->
    /// `FUN_00498bc0`) with `0x14208013`, so `FUN_0048c810` returns
    /// `0x14208013 - 0x14208012 = 1` into byte `+0x59` and, because
    /// dword `+0x5c == 0xc`, runs `FUN_0049e2d0(1)` (not `FUN_0049ead0(0)`).
    /// `FUN_0049e2d0(1)` selects table row `0x648530` entry
    /// `[cat 0][sub 1]` = dword at `0x648534` = `0x1c` (28), runs
    /// `FUN_0052dc90` (buckets `11..1` gathered, then whole vector sorted
    /// descending by id via `FUN_00535770` and comparator `FUN_0052c9a0`),
    /// filters worn slot `(word+6 >> 7) & 0xf == gender(+0x60) || 2` and
    /// paints via `FUN_0049e8d0` (four cells `0x1401d088..8b`). On the
    /// installed table, category 28 submenu 11 top ids `1541, 1540,
    /// 1539, 1537` all have worn slot `2` (unisex) and won price word
    /// `+0x14` = `4500` (gem word `0`), giving the four literal pairs
    /// asserted first. Production `exe_new_arrivals_goods` now matches the
    /// exact exe rule (`category == 28`, sub-buckets `1..=11`, descending
    /// `item_id` sort per `0x52c9a0`, worn slot `== gender || 2`; pre-entry
    /// staging uses default `gender` byte `+0x60 == 0`), and this guard
    /// asserts the FULL staged id list against that literal formula, not
    /// just the first four cards
    /// (`ev_212c36635989eb748b392aca1721deb0b341cf5e6f1598e82ba732abb503ba76`,
    /// `ev_bb188aded9cf074f8cd3a2fc6a1199415a2435704fa1b1946a7a398899cba1f2`,
    /// `ev_7ccde62b4032a3d5729150ee61c3c86507bbdaed420732206ebeb6fa713467d9`).
    /// Evidence: ev_95068a475132ca2c8600aacb67f0ecc91cebdce39b41d93655256d6759e29dc6,
    /// ev_ac7d8ef6c1c69f6e889ea2444b8970b84cd86da7d28b5fd5ea7c43b49e62fac2,
    /// ev_4542ce50bb96f26e5562e1f8d1c0c4d74ee9398461a3d3d86ad9eb4e1ab5d85c,
    /// ev_eb025837b2ae4a3687b6e7f738fcd1bdac0c8f1b08a93ec617f209480cb669ba,
    /// ev_b74cc67ccc3b0a55801a67d09b60b8ff9e9e692e09f4647c019a02e18e18ae33,
    /// ev_abd89e0286b43532de9c7d5a67c4102bd1bebeaf1ce8eae4d350bbb675ea444f,
    /// ev_6313f283f0a16bbdee50301a9de68b8130e934e6efd6f674145703363d613407.
    /// Live chain: main.rs::run_play -> main.rs::setup_online ->
    /// connect::connect_and_login_with_transport -> stage_online_identity
    /// -> assemble_online_session -> stage_exe_item_shop_catalog ->
    /// ShopState::stage_exe_catalog -> exe_new_arrivals_goods ->
    /// shop_visible_goods.
    /// Archives absent -> skip cleanly (CI has no game data).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn live_boot_default_stages_exe_new_arrivals_avatar_catalog() {
        if !install_root().join("O2Jam/Image/avatar.opa").exists() {
            println!("SKIP live_boot_default_stages_exe_new_arrivals_avatar_catalog: missing install-root avatar.opa");
            return;
        }
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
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
                .write_all(&ChannelList { channels: vec![] }.encode())
                .unwrap();
        });
        let mut game = o2jam_shell::ScreenGame::new();
        let host = Some("127.0.0.1".to_owned());
        let user_id = Some(7);
        let token = Some("gate".to_owned());
        let transport = setup_online(
            &mut game, true, &host, user_id, &token, None, port, None, None, None, "", None, 0, 0,
            0,
        )
        .unwrap()
        .expect("online setup returns the live transport");
        let (gateway, _, _, _login) = transport;
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        let goods = session.game_mut().shop_visible_goods();
        let first_page: Vec<_> = goods
            .iter()
            .take(4)
            .map(|good| (good.name.as_str(), good.price))
            .collect();
        assert_eq!(
            first_page,
            [
                ("블루", 4500),
                ("투스", 4500),
                ("해피쥴리", 4500),
                ("콘트루리", 4500),
            ],
            "the live Item Shop must stage the exe new-arrivals outfits"
        );
        // Independent literal formula from the raw install table: all rows,
        // not only the first four cards.
        let source = o2jam_shell::avatar_source::read_installed_avatar(&install_root())
            .expect("installed avatar source with item table");
        let mut expected_ids: Vec<u32> = source
            .table()
            .rows
            .iter()
            .filter(|row| {
                let category = row.item_type & 0xff;
                let submenu = (row.item_type >> 8) & 0xff;
                let worn_slot = (row.item_type >> 23) & 0xf;
                category == 28 && (1..=11).contains(&submenu) && (worn_slot == 0 || worn_slot == 2)
            })
            .map(|row| row.item_id)
            .collect();
        expected_ids.sort_unstable_by(|a, b| b.cmp(a));
        let staged_ids: Vec<u32> = goods.iter().map(|good| good.item_id).collect();
        assert_eq!(
            staged_ids, expected_ids,
            "entire new-arrivals list matches exe category-28 + worn-slot 0/2 id-descending rule"
        );
        assert!(staged_ids.len() > 4, "full list guard covers past card 4");
        server.join().unwrap();
    }

    /// OPEN DEVIATION: `SHOP_CHILD_ORIGIN_Y` (`+70` px) used to offset
    /// the `ITEMBUY1` click is a capture-derived offset (pinned from
    /// entry frame `05b24e64…cb00` per `side.rs`), the item table and
    /// bag capacity `150` are synthetic staging inputs, and the sheet's
    /// post-mount wire/OK outcome stays OPEN in the shell. The sheet
    /// mount rule itself has exe statics: `FUN_00499760` posts
    /// `FUN_00478c90(2, 0x14200004, &0x648b38, 0)` on its cash-range
    /// shortfall branch — a type-2 sheet carrying the O2CASH-shortfall
    /// caption `0x648b38` — and the staged Shop controls use
    /// `FUN_00548640` ordinal `.bnd` rect pairing.
    /// Evidence: ev_233402a81250dd6a9bc6656ba50bc979cc4430ecf18d584c88759a20c27903b3,
    /// ev_97274f555dbb87167dbc12805366aaf363ca143e6506f7c59ecfe5f5b5b63b45,
    /// ev_1445bceb62c28504fc37b73ae70a1b20bcd72110bf21f64e99c4a7d5fb16f798.
    /// next evidence step: pin the exe child-rect `OffsetRect` offsets
    /// for `ITEMBUY1` in `FUN_0048a620` (replacing the capture-derived
    /// 70 px offset) and the sheet OK dispatch under #916 (#861).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_shop_buyitem_mounts_the_confirmation_sheet() {
        let Some(archive) = read_install_archives(&install_root()).interface else {
            println!("SKIP live_shop_buyitem_mounts_the_confirmation_sheet: missing install-root interface archive");
            return;
        };
        let Some(source) = o2jam_shell::read_installed_avatar(&install_root()) else {
            println!("SKIP live_shop_buyitem_mounts_the_confirmation_sheet: missing install-root avatar.opa");
            return;
        };
        let art = stage_state(&archive, State::Shop, StageContext::default())
            .art
            .expect("STATE_SHOP stages with installed bytes");
        let mut game = o2jam_shell::ScreenGame::new();
        game.set_decoded_avatar_source(&source);
        game.stage_exe_item_shop_catalog(source.table());
        game.load_side_scene(art.placements, art.figures);
        let question1 = stage_dialog(&archive, Dialog::PlanetQuit, StageContext::default())
            .art
            .expect("Dialog_Question1 stages with installed bytes");
        game.load_planet_quit_scene(question1.placements, question1.figures);
        for lobby in [Screen::Planet, Screen::Channel, Screen::Room] {
            assert!(game.enter_screen(lobby), "staged walk reaches {lobby:?}");
        }
        assert!(game.visit_side(SideScreen::Shop));
        game.stage_checkout_bag_capacity(150);
        let row = game
            .staged_side_control_rect(SHOP_ITEMBUY_FIRST_CODE)
            .expect("ITEMBUY1 rides the staged STATE_SHOP block");
        game.click_shop(
            row.x + i32::try_from(row.w / 2).expect("row width fits a click"),
            row.y
                + i32::try_from(row.h / 2).expect("row height fits a click")
                + SHOP_CHILD_ORIGIN_Y,
        );
        assert_eq!(game.shop_cart().len(), 1, "one avatar good enters the cart");
        let buy = game
            .staged_side_control_rect(SHOP_BUYITEM_CODE)
            .expect("BUYITEM rides the staged STATE_SHOP block");
        game.click_shop(
            buy.x + i32::try_from(buy.w / 2).expect("buy width fits a click"),
            buy.y + i32::try_from(buy.h / 2).expect("buy height fits a click"),
        );
        assert!(
            game.shop_charge_confirm_open(),
            "BUYITEM posts the native MESSAGE sheet"
        );
        assert!(
            game.question1_dialog_art().is_some(),
            "the staged sheet carries the exe OK/CANCEL art"
        );
        assert_eq!(
            game.shop_checkout_notice(),
            Some(CheckoutNotice::InsufficientCash),
            "BUYITEM's O2CASH shortfall posts the pinned caption"
        );
    }

    /// Character-pane staging contract: a channel-login boot with hero
    /// equipment slot 0 = item 1 must stage the worn shop avatar pane
    /// (`shop_avatar_staged() == true`) and must not open a try-on
    /// preview (`shop_try_on() == None`). Exe Shop ctor `FUN_00497f60`
    /// copies the local hero block `0x77cd00` (`0x2190` bytes) into the
    /// shop object's local character area and `FUN_004984d0` sets gender
    /// byte `+0x60` from `DAT_0077cd28` for equipment filtering; the
    /// item table comes from `Itemdata_Korea.dat` (`FUN_0052cff0`).
    /// Evidence: ev_ac7d8ef6c1c69f6e889ea2444b8970b84cd86da7d28b5fd5ea7c43b49e62fac2,
    /// ev_95068a475132ca2c8600aacb67f0ecc91cebdce39b41d93655256d6759e29dc6,
    /// ev_8e39ae6f21a16b165b7adc296de41dfe13aa5afe106fa0ea56415fab9107d02d.
    /// Live chain: main.rs::run_play -> main.rs::setup_online ->
    /// connect::connect_and_login_with_transport -> stage_online_identity
    /// -> set_myroom_character -> set_avatar_source -> restage_shop_avatar
    /// -> shop_avatar_staged.
    /// Archives absent -> skip cleanly (CI has no game data).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn live_boot_shop_avatar_pane_stages_equipped_figure() {
        if !install_root().join("O2Jam/Image/avatar.opa").exists() {
            println!("SKIP live_boot_shop_avatar_pane_stages_equipped_figure: missing install-root avatar.opa");
            return;
        }
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            let authed = AuthResponse {
                result_code: 0,
                tail: vec![],
            };
            stream.write_all(&authed.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelList.id());
            let listed = ChannelList { channels: vec![] };
            stream.write_all(&listed.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::ChannelLogin.id());
            let entered = ChannelLoginResponse {
                result_code: 0,
                restricted: Some(false),
            };
            stream.write_all(&entered.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelInfo.id());
            let rooms = RoomList { rooms: vec![] };
            stream.write_all(&rooms.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetCharacterInfo.id());
            let mut hero = CharacterInfo {
                nickname: "gate".to_owned(),
                gender: Gender::Male,
                level: 3,
                ..Default::default()
            };
            hero.equipment[0] = 1;
            stream.write_all(&hero.encode()).unwrap();
            hero
        });
        let (report, gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, report.character.as_ref());
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        let game = session.game_mut();
        assert_eq!(
            game.shop_try_on(),
            None,
            "live boot stages no preview, only the equipped pane"
        );
        assert!(
            game.shop_avatar_staged(),
            "channel login stages the shop avatar pane from the equipped hero"
        );
        server.join().unwrap();
    }

    /// OPEN DEVIATION: default kit ids 30 (body), 31 (bare arms) and 35
    /// (male face, worn at wire slot 11 with `Equip12`) come from
    /// capture/crop-diff and sprite-anchor pins (`#336` body/face sprite
    /// offsets and `#375` arm crop match at mean error 0.9 over 298 arm
    /// pixels, per `avatar.rs` `DEFAULT_*` constants), not from an exe
    /// constant load we verified in statics here. Moreover `pinned` is
    /// computed by calling the same production stacker
    /// (`connect::stack_worn_figure` with `[30, 31, 35]`) and comparing
    /// `len()` and `extent()` across room/shop/seat panes (plus literal
    /// layer count `25`), so those arms check cross-pane stacker
    /// consistency rather than an independent exe static rule.
    /// Related exe statics: item table loader `FUN_0052cff0`
    /// (`Itemdata_Korea.dat`) and Waiting seat panel fill in `FUN_004b2e30`.
    /// Evidence: ev_8e39ae6f21a16b165b7adc296de41dfe13aa5afe106fa0ea56415fab9107d02d,
    /// ev_e0839f4061acec11b08f57b62af5207a142ed017c962cb6ba929866852c2da01.
    /// next evidence step: locate and decompile the exe naked/default
    /// equipment filler that writes items 30/31/35 (and slot 11 face) to
    /// pin the ids and slot index in code rather than crop diffs under
    /// #916 (#243/#336/#375).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn live_boot_empty_body_slot_stages_the_default_naked_figure() {
        if !install_root().join("O2Jam/Image/avatar.opa").exists() {
            println!("SKIP live_boot_empty_body_slot_stages_the_default_naked_figure: missing install-root avatar.opa");
            return;
        }
        let mut face_only = [0; 17];
        face_only[11] = 35;
        let (port, server) = spawn_boot_gateway_with_equipment(face_only);
        let (report, gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        assert!(
            report
                .character
                .as_ref()
                .is_some_and(|hero| hero.equipment[11] == 35
                    && hero
                        .equipment
                        .iter()
                        .enumerate()
                        .all(|(slot, id)| { slot == 11 || *id == 0 })),
            "the gateway hero carries the live face-only equipment table"
        );
        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, report.character.as_ref());
        game.set_joined_room(self_only_room());
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        let game = session.game_mut();

        let (archive, _) = connect::read_avatar_source(
            install_root()
                .join("O2Jam/Image/avatar.opa")
                .to_string_lossy()
                .as_ref(),
        )
        .unwrap();
        let pinned = connect::stack_worn_figure(&archive, &[30, 31, 35], true).unwrap();
        assert_eq!(
            pinned.len(),
            25,
            "body and face carry 12 frames each, bare arms one"
        );

        let room = game.room_avatar().expect("room card stages a figure");
        assert_eq!(room.len(), pinned.len(), "room card stages the default kit");
        assert_eq!(room.extent(), pinned.extent());
        assert!(game.shop_avatar_staged(), "character card stages a figure");
        let seat = game.waiting_avatar(0).expect("self seat stages a figure");
        assert_eq!(seat.len(), pinned.len(), "seat stages the default kit");
        assert_eq!(seat.extent(), pinned.extent());
        server.join().unwrap();
    }

    /// Installed `OJNList.dat` catalog staging contract: booting through
    /// the real online entry with the installed song catalog stages both
    /// the Music Shop visible rows and the Lanking song list from that
    /// one catalog. Only non-emptiness of decoded catalog rows is
    /// asserted (no pixel coordinates or capture values); staged Music
    /// Shop placements follow `.bnd` ordinal pairing (`FUN_00548640`)
    /// and scene loading (`FUN_0048a060`).
    /// Evidence: ev_b883667940629341c301d6ae7e18d4f1fe87bad63ad354c28eb0d0aaf42cc280,
    /// ev_1445bceb62c28504fc37b73ae70a1b20bcd72110bf21f64e99c4a7d5fb16f798,
    /// ev_5f3fca6dbfdacd694bb430ed098c54fd03447398cc676c5987a0c050139f889b.
    /// Live chain: main.rs::run_play -> main.rs::assemble_online_session
    /// -> stage_session_catalog -> OnlineSession::set_song_catalog ->
    /// ScreenGame::set_song_catalog -> music_shop_visible_rows and
    /// lanking_visible_songs.
    /// Archives absent -> skip cleanly (CI has no game data).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn live_boot_stages_music_shop_and_lanking_boards() {
        // Live caller chain:
        //   main.rs::run_play -> assemble_online_session ->
        //   stage_session_catalog ->
        //   session::OnlineSession::set_song_catalog ->
        //   ScreenGame::set_song_catalog ->
        //   MusicShopState::set_catalog + LankingState::set_catalog
        // Archives absent -> skip cleanly (CI has no game data).
        if !archives_present() {
            println!("SKIP live_boot_stages_music_shop_and_lanking_boards: missing install-root interface archive");
            return;
        }
        let catalog = install_root().join(crate::SESSION_CATALOG);
        let bytes = match std::fs::read(&catalog) {
            Ok(bytes) => bytes,
            Err(_) => {
                println!(
                    "SKIP live_boot_stages_music_shop_and_lanking_boards: missing {}",
                    catalog.display()
                );
                return;
            }
        };
        if o2jam_file::parse_ojn_list(&bytes).is_err() {
            println!(
                "SKIP live_boot_stages_music_shop_and_lanking_boards: unparsable {}",
                catalog.display()
            );
            return;
        }
        let (port, server) = spawn_boot_gateway();
        let (report, gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, report.character.as_ref());
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        let game = session.game_mut();
        assert!(
            !game.music_shop_visible_rows().is_empty(),
            "live boot stages the music-shop board from the installed song catalog"
        );
        assert!(
            !game.lanking_visible_songs().is_empty(),
            "live boot stages the lanking board from the installed song catalog"
        );
        server.join().unwrap();
    }

    /// WRONG TEST: MyRoom data staging and ITEMSELL vacate rule. The old
    /// tail of this test wrongly expected OK to clear `equipment[0]`
    /// locally, contradicting the exe and passing production.
    /// Exe statics: MyRoom `ITEMSELL` (`0x15200004`) in `FUN_004a3ee0`
    /// refuses the empty/default (`0x23`/`0x24`) cases with type-1
    /// notices and otherwise posts only a type-2 confirm
    /// `FUN_00478c90(2, 0x15200004, caption_0x648a90, 0)` — no wire send
    /// and no equipment write before OK. Confirm OK case 4 in
    /// `FUN_004a4c50` calls `FUN_004a4df0(0x138a, 0, 0)`: case `0x138a`
    /// (5002) appends two i32 words (selection `DAT_0077ccc0` and entry
    /// first dword) and sends, without writing any worn-equipment slot
    /// — the 5003 reply owns the worn-set update.
    /// Evidence: ev_b4b393eced15d1278c6caa01e7ecea232a79ab26534e18b423dd00325360e202,
    /// ev_6b6581e4a9b933a641b6e3f8bdec70a776241695cd762cf6d849cbe2bf8a66da,
    /// ev_03feefa9f20b1786e61c5738613a97920b088ce18b009c9584c742213e198ad2,
    /// ev_661dd44e99cfae14127873ddac53e7c3675f189755b8a6839d0437d3f9d56b4d.
    /// Crafted equipment table and stand-in band checks above stay
    /// harness staging checks. Archives absent -> skip cleanly.
    /// Live chain: main.rs::run_play -> main.rs::setup_online ->
    /// connect::connect_and_login_with_transport -> stage_online_identity
    /// -> set_myroom_character -> set_avatar_source -> stage_live_art ->
    /// visit_side(MyRoom) -> ingest_snapshot -> confirm_myroom_action ->
    /// queue_myroom_dialog_send -> take_myroom_sends.
    #[test]
    fn live_boot_myroom_data_path_paints_on_channel_login() {
        if !archives_present() {
            println!("SKIP live_boot_myroom_data_path_paints_on_channel_login: missing install-root interface archive");
            return;
        }
        let avatar_path = install_root().join("O2Jam/Image/avatar.opa");
        let Some(path) = avatar_path.to_str() else {
            println!(
                "SKIP live_boot_myroom_data_path_paints_on_channel_login: non-UTF8 avatar.opa path"
            );
            return;
        };
        let Ok((_, table)) = connect::read_avatar_source(path) else {
            println!("SKIP live_boot_myroom_data_path_paints_on_channel_login: missing or unparsable install-root avatar.opa");
            return;
        };
        if table.rows.is_empty() {
            println!("SKIP live_boot_myroom_data_path_paints_on_channel_login: installed item table holds no rows");
            return;
        }
        let (port, server) = spawn_boot_gateway();
        let (report, gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        let mut hero = report
            .character
            .clone()
            .expect("channel login fetches the character");
        for (slot, row) in table.rows.iter().take(5).enumerate() {
            if let Ok(id) = i32::try_from(row.item_id) {
                hero.equipment[slot] = id;
                hero.inventory.push(id);
            }
        }
        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, Some(&hero));
        assert!(
            game.myroom_character().is_some(),
            "channel login stages the character record live"
        );
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        let live = session.game_mut();
        crate::live_art::stage_live_scenes(live);
        assert!(live.enter_screen(Screen::Planet));
        assert!(live.enter_screen(Screen::Channel));
        assert!(live.enter_screen(Screen::Room));
        assert!(live.visit_side(SideScreen::MyRoom));
        assert_eq!(
            live.myroom().panel(),
            MyRoomPanel::Inventory,
            "default live MyRoom entry opens the exe's Inventory face (#369)"
        );
        let mut painted = vec![0u32; 800 * 600];
        live.paint_at(
            &mut RenderFrame {
                buf: &mut painted,
                w: 800,
                h: 600,
            },
            0,
        );
        let bare = {
            let mut unstaged = o2jam_shell::ScreenGame::new();
            crate::live_art::stage_live_scenes(&mut unstaged);
            assert!(unstaged.enter_screen(Screen::Planet));
            assert!(unstaged.enter_screen(Screen::Channel));
            assert!(unstaged.enter_screen(Screen::Room));
            assert!(unstaged.visit_side(SideScreen::MyRoom));
            let mut buf = vec![0u32; 800 * 600];
            unstaged.paint_at(
                &mut RenderFrame {
                    buf: &mut buf,
                    w: 800,
                    h: 600,
                },
                0,
            );
            buf
        };
        assert_ne!(
            painted, bare,
            "entered MyRoom paints staged character data live (figure, bag, captions)"
        );
        // #305: the real selection frame body and its bnd control
        // must land in the same live staging pass, and a picked
        // cell must repaint with the art instead of the amber
        // stand-in. Geometry comes from the staged archive block,
        // never a literal in this gate.
        let interface = read_install_archives(&install_root())
            .interface
            .expect("interface archive checked above");
        let myroom = stage_state(&interface, State::MyRoom, StageContext::default())
            .art
            .expect("MyRoom block stages from the installed archive");
        let selection = myroom
            .placements
            .iter()
            .find(|placed| placed.code == MYROOM_SELECT_CODE)
            .expect("MYBAGSELECT control is staged");
        let sprite = selection
            .sprite
            .as_deref()
            .expect("MYBAGSELECT names a sprite body");
        assert!(
            myroom.figures.contains_key(sprite),
            "Myroom_MybagSelect.oji decodes through the live staging path"
        );
        let cell = myroom
            .placements
            .iter()
            .find(|placed| placed.code == MYROOM_BAG_FIRST_CODE)
            .expect("MYBAGITEM1 is staged");
        live.ingest_snapshot(&InputSnapshot::click_at(
            cell.rect.x + i32::try_from(cell.rect.w / 2).unwrap_or(0),
            cell.rect.y + i32::try_from(cell.rect.h / 2).unwrap_or(0),
        ));
        assert_eq!(live.myroom().bag_cell(), Some(0));
        let mut picked = vec![0u32; 800 * 600];
        live.paint_at(
            &mut RenderFrame {
                buf: &mut picked,
                w: 800,
                h: 600,
            },
            0,
        );
        assert_ne!(
            painted, picked,
            "a live bag pick repaints the staged selection frame"
        );
        let amber = pack_xrgb(0xFF, 0xD0, 0x20);
        assert_eq!(
            picked.iter().filter(|pixel| **pixel == amber).count(),
            0,
            "no amber stand-in survives the live staged path"
        );
        // ITEMSELL (0x15200004) opens the type-2 no-compensation confirm
        // with no send; its OK queues one 5002 sell body and leaves the
        // worn slot untouched until the 5003 reply.
        let vacate = myroom
            .placements
            .iter()
            .find(|placed| placed.code == MYROOM_VACATE_CODE)
            .expect("ITEMSELL control is staged");
        assert!(
            live.myroom_character()
                .is_some_and(|hero| hero.equipment[0] != 0),
            "the live hero wears the first table item before vacating"
        );
        let equipment_before = live
            .myroom_character()
            .expect("hero staged before vacate")
            .equipment;
        live.ingest_snapshot(&InputSnapshot::click_at(
            vacate.rect.x + i32::try_from(vacate.rect.w / 2).unwrap_or(0),
            vacate.rect.y + i32::try_from(vacate.rect.h / 2).unwrap_or(0),
        ));
        assert!(
            live.myroom_confirm_text().is_some(),
            "the live ITEMSELL press asks before selling"
        );
        assert!(
            live.take_myroom_sends().is_empty(),
            "ITEMSELL queues no sell request before confirm OK"
        );
        live.ingest_snapshot(&InputSnapshot::click_at(400, 368));
        assert!(
            live.myroom_confirm_text().is_none(),
            "confirm OK closes the question sheet"
        );
        assert_eq!(
            live.myroom_character().map(|hero| hero.equipment),
            Some(equipment_before),
            "ITEMSELL OK leaves the worn set unchanged until the 5003 reply"
        );
        assert_eq!(
            live.myroom_character().map(|hero| hero.equipment[0]),
            Some(1),
            "item 1 stays worn after the local OK"
        );
        let sends = live.take_myroom_sends();
        assert_eq!(sends.len(), 1, "OK queues exactly one sell request");
        assert_eq!(sends[0].command, 5002, "ITEMSELL OK queues 5002");
        assert_eq!(
            o2jam_net::shop::SellItem::decode_body(&sends[0].body),
            Ok(o2jam_net::shop::SellItem {
                selection: 0,
                entry: 1,
            }),
            "5002 body carries selection 0 and item id 1",
        );
        server.join().unwrap();
    }

    /// One solid-colour sprite layer, colourkey white so every pixel paints.
    fn solid_figure(w: usize, h: usize, word: [u8; 2], dx: i32, dy: i32) -> AvatarFigure {
        let mut pixels = vec![0u8; w * h * 2];
        for pixel in pixels.as_chunks_mut::<2>().0 {
            pixel.copy_from_slice(&word);
        }
        let mut figure = AvatarFigure::default();
        figure.push_layer(FigureLayer {
            image: Rgb555Image::decode(&pixels, w, h).unwrap(),
            dx,
            dy,
            colorkey: 0xFFFF,
            covered: Vec::new(),
        });
        figure
    }

    /// Stage a synthetic Planet board, Channel dialog and one-OK sheet:
    /// the three layers the exe keeps behind the relay notice (#244 pack
    /// `baf781b8…`). No game data, so CI runs the same path.
    fn stage_relay_notice_layers(game: &mut o2jam_shell::ScreenGame) {
        game.load_scene(
            Screen::Planet,
            unbound_scene_placements(&["Board_Backdrop.ojs".to_owned()]),
            [(
                "Board_Backdrop.ojs".to_owned(),
                solid_figure(800, 600, [0x1F, 0x00], 0, 0),
            )]
            .into(),
        );
        game.load_scene(
            Screen::Channel,
            Vec::new(),
            [(
                CHANNEL_DIALOG_SPRITE.to_owned(),
                solid_figure(800, 466, [0xE0, 0x03], 0, 0),
            )]
            .into(),
        );
        game.load_relay_down_scene(
            vec![ScenePlacement {
                role: PlacementRole::Single,
                id: "information".to_owned(),
                // Dialog backdrop control class 0x10: CCBackground setup
                // leaves record 0 visible.
                code: 0x2410_0001,
                sprite: Some("Dialog_Information.ojs".to_owned()),
                rect: o2jam_render::Rect {
                    x: 241,
                    y: 206,
                    w: 100,
                    h: 60,
                },
            }],
            [(
                "Dialog_Information.ojs".to_owned(),
                solid_figure(100, 60, [0x00, 0x7C], 241, 206),
            )]
            .into(),
        );
    }

    /// Paint one frame through the live path at 800x600.
    fn paint_relay_frame(game: &mut o2jam_shell::ScreenGame) -> Vec<u32> {
        let mut buf = vec![0u32; 800 * 600];
        game.paint_at(
            &mut RenderFrame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            0,
        );
        buf
    }

    /// Ticket #244 with the #348 boundary: `run_online` ->
    /// `relay_gate::relay_down_now` ->
    /// `stage_channel_list_after_relay_gate` ->
    /// `ScreenGame::hold_channel_rows_for_relay_notice`. The exe's
    /// qualified pack (`~/scratch/p244-capture`, popup sha256
    /// `baf781b8…`) pins the one-OK box at channel entry; boot only
    /// holds the rows, leaving the splash and board untouched.
    #[test]
    fn relay_down_boot_holds_channel_rows_for_the_notice() {
        let channels = vec![o2jam_net::ChannelState {
            gateway_id: 1,
            channel_id: 2,
            capacity: 10,
            population: 1,
            active: true,
        }];
        let mut game = o2jam_shell::ScreenGame::new();
        crate::stage_channel_list_after_relay_gate(&mut game, channels, true);
        assert!(game.relay_down_notice_pending());
        assert!(!game.relay_down_dialog_open());
        assert!(game.channel_rows().is_empty());
    }

    /// FIXED CODE: fresh `FUN_00474630` (VA `0x474630`, file `0x74630`,
    /// ev `ev_c83d5be3861bb7d4633955e66ad07850dbfb651ec48704a7226cba8d30aa703b`)
    /// gates the five channel mode codes `0x8c201011..15` on the
    /// download-manager active flag `FUN_004f7a10() == 1` and posts the
    /// download caption `0x647210` (69 bytes, ev
    /// `ev_b5ed4e867e8bcd9d7cba5124358146ee6d72c28feca2498351a667062f259e80`),
    /// not on relay state. The relay word `[0x768358+0x10410]` posts
    /// the NORMAL-only caption `0x644d98` only on the Live Battle arms
    /// (`0x2420b005`, `0x3eb`, Room row byte `+0x8e == 1`) per
    /// `FUN_00435aa0`/`FUN_00474e20`/`FUN_00493a50` (same batch
    /// `ev_c83d5be3861bb7d4633955e66ad07850dbfb651ec48704a7226cba8d30aa703b`).
    #[test]
    fn relay_down_boot_leaves_channel_mode_clicks_to_their_reconnect() {
        use o2jam_shell::screens::lobby_controls::{CHANNEL_MODE_COUNT, CHANNEL_MODE_FIRST_CODE};
        const DOWNLOAD_CAPTION: &[u8] = &[
            0xB4, 0xD9, 0xBF, 0xEE, 0xB9, 0xDE, 0xB0, 0xED, 0x20, 0xC0, 0xD6, 0xB4, 0xC2, 0x20,
            0xB0, 0xEE, 0xC0, 0xCC, 0x20, 0xC0, 0xD6, 0xBD, 0xC0, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E,
            0x20, 0x0A, 0xB4, 0xD9, 0xBF, 0xEE, 0xB7, 0xCE, 0xB5, 0xE5, 0xB8, 0xA6, 0x20, 0xC3,
            0xEB, 0xBC, 0xD2, 0xC7, 0xCF, 0xB0, 0xED, 0x0A, 0xC7, 0xE0, 0xBC, 0xBA, 0xC0, 0xBB,
            0x20, 0xC0, 0xCC, 0xB5, 0xBF, 0xC7, 0xD8, 0xC1, 0xD6, 0xBC, 0xBC, 0xBF, 0xE4,
        ];
        // Relay-down does not gate the five channel mode buttons: with
        // no download active the press selects the family and reconnect.
        for offset in 0..CHANNEL_MODE_COUNT {
            let mut game = o2jam_shell::ScreenGame::new();
            crate::stage_channel_list_after_relay_gate(&mut game, Vec::new(), true);
            game.enter_screen(Screen::Planet);
            game.enter_screen(Screen::Channel);
            assert!(game.dismiss_relay_down_dialog());
            game.load_scene(
                Screen::Channel,
                vec![ScenePlacement {
                    role: PlacementRole::Single,
                    id: String::new(),
                    code: CHANNEL_MODE_FIRST_CODE + offset,
                    sprite: None,
                    rect: o2jam_render::Rect {
                        x: 10,
                        y: 10,
                        w: 20,
                        h: 20,
                    },
                }],
                std::collections::HashMap::new(),
            );
            game.ingest_snapshot(&InputSnapshot::click_at(15, 15));
            assert!(
                !game.information_dialog_open(),
                "relay state must not open the NORMAL-only notice from a channel mode click"
            );
            assert!(
                game.channel_mode().is_some(),
                "mode {offset} selects its family"
            );
            assert!(
                game.channel_reconnect().is_some(),
                "mode {offset} stages its reconnect"
            );
        }
        // An active song download gates all five mode codes with the
        // `0x647210` caption and no family/reconnect write.
        for offset in 0..CHANNEL_MODE_COUNT {
            let mut game = o2jam_shell::ScreenGame::new();
            assert!(game.begin_music_download(757), "download active flag");
            game.enter_screen(Screen::Planet);
            game.enter_screen(Screen::Channel);
            game.load_scene(
                Screen::Channel,
                vec![ScenePlacement {
                    role: PlacementRole::Single,
                    id: String::new(),
                    code: CHANNEL_MODE_FIRST_CODE + offset,
                    sprite: None,
                    rect: o2jam_render::Rect {
                        x: 10,
                        y: 10,
                        w: 20,
                        h: 20,
                    },
                }],
                std::collections::HashMap::new(),
            );
            game.ingest_snapshot(&InputSnapshot::click_at(15, 15));
            assert!(
                game.information_dialog_open(),
                "mode {offset} posts the download-active notice"
            );
            assert_eq!(
                game.channel_refusal_message(),
                Some(DOWNLOAD_CAPTION),
                "the caption is the exact 0x647210 bytes, not NORMAL-only"
            );
            assert_eq!(
                game.channel_mode(),
                None,
                "gated mode {offset} selects no family"
            );
            assert_eq!(
                game.channel_reconnect(),
                None,
                "gated mode {offset} stages no refetch"
            );
        }
    }

    /// Boot boundary (#348): the live chain
    /// `run_online` -> `stage_channel_list_after_relay_gate` holds the
    /// relay-down rows without opening the notice. The splash and the
    /// bare planet board stay clean; the notice opens only at the
    /// Planet -> Channel entry edge, over the channel frame. OK still
    /// reveals the held rows in Channel (#244).
    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn relay_down_notice_waits_for_channel_entry_and_leaves_boot_on_avi() {
        let channels = vec![o2jam_net::ChannelState {
            gateway_id: 1,
            channel_id: 2,
            capacity: 10,
            population: 1,
            active: true,
        }];
        let mut game = o2jam_shell::ScreenGame::new();
        crate::stage_channel_list_after_relay_gate(&mut game, channels.clone(), true);

        assert_eq!(game.screen(), Screen::Avi, "boot still lands on the splash");
        assert!(
            !game.relay_down_dialog_open(),
            "the notice is not painted before channel entry"
        );
        assert!(game.channel_rows().is_empty(), "rows stay held");
        assert!(
            game.relay_down_notice_pending(),
            "the held rows wait for channel entry"
        );

        assert!(game.enter_screen(Screen::Planet));
        assert_eq!(
            game.screen(),
            Screen::Planet,
            "splash dismiss lands on planet"
        );
        assert!(
            !game.relay_down_dialog_open(),
            "the bare planet board stays clean"
        );

        assert!(game.enter_screen(Screen::Channel));
        assert!(
            game.relay_down_dialog_open(),
            "channel entry opens the notice"
        );
        assert!(
            !game.relay_down_notice_pending(),
            "the notice is open, no longer waiting"
        );
        assert!(
            game.channel_rows().is_empty(),
            "rows stay held behind the notice"
        );
        assert_eq!(
            game.screen(),
            Screen::Channel,
            "the notice sits over the channel frame"
        );

        assert!(game.dismiss_relay_down_dialog());
        assert_eq!(game.channel_rows(), channels, "OK reveals the held rows");
        assert_eq!(game.screen(), Screen::Channel, "OK keeps the channel frame");
    }

    /// Relay-notice composition: the exe's `baf781b8…` frame keeps the
    /// Planet board, Channel dialog and held rows visible behind the
    /// one-OK sheet; our wave-2 frame `deee19d9…` showed black.
    /// Live chain: `run_online` -> `stage_channel_list_after_relay_gate`
    /// -> `hold_channel_rows_for_relay_notice` -> `enter_screen(Channel)`
    /// -> `open_relay_down_dialog` -> `ScreenGame::paint_at` ->
    /// `paint_channel` -> `paint_channel_scene` (board + dialog + held
    /// rows) -> `paint_planet_modal` -> `paint_relay_down_dialog`.
    #[test]
    fn relay_notice_paints_the_board_and_dialog_behind_the_sheet() {
        let channels = vec![ChannelState {
            gateway_id: 1,
            channel_id: 2,
            capacity: 10,
            population: 1,
            active: true,
        }];
        let mut held = o2jam_shell::ScreenGame::new();
        stage_relay_notice_layers(&mut held);
        held.hold_channel_rows_for_relay_notice(channels);
        assert!(held.enter_screen(Screen::Planet));
        assert!(held.enter_screen(Screen::Channel));
        assert_eq!(held.planet_modal(), Some(PlanetModal::RelayDown));

        let mut empty = o2jam_shell::ScreenGame::new();
        stage_relay_notice_layers(&mut empty);
        empty.hold_channel_rows_for_relay_notice(Vec::new());
        assert!(empty.enter_screen(Screen::Planet));
        assert!(empty.enter_screen(Screen::Channel));

        let held_frame = paint_relay_frame(&mut held);
        let empty_frame = paint_relay_frame(&mut empty);
        let blue = pack_xrgb(0x00, 0x00, 0xFF);
        let green = pack_xrgb(0x00, 0xFF, 0x00);
        let red = pack_xrgb(0xFF, 0x00, 0x00);
        assert_eq!(held_frame[550 * 800 + 700], blue, "board MENU strip");
        assert_eq!(held_frame[100 * 800 + 700], green, "dialog body");
        assert_eq!(held_frame[220 * 800 + 250], red, "one-OK sheet");
        assert_ne!(
            held_frame[400 * 800 + 250],
            empty_frame[400 * 800 + 250],
            "held rows paint behind the notice"
        );
        assert!(
            held.channel_rows().is_empty(),
            "held rows stay non-interactive until OK"
        );
    }

    /// Ticket #504: the relay-down notice's wire half. Live chain:
    /// `main.rs::run_online` -> `connect::connect_and_login_with_transport`
    /// (1000/1001/1002/1003 on the gateway) -> `stage_channel_list_after_relay_gate`
    /// -> `ScreenGame::hold_channel_rows_for_relay_notice` ->
    /// `enter_screen(Channel)` -> `open_relay_down_dialog` ->
    /// `paint_channel` -> `paint_planet_modal` -> OK at the pinned
    /// (400,365) `Dialog_Information` rect -> `dismiss_relay_down_dialog`.
    /// The exe's close-cp boot-2 pack pins this wire order and the
    /// popup frame before the channel rows become visible.
    ///
    /// Ticket #510 pin: relay-down manifest `64caf0c4…8ebd629bbec7208`,
    /// citation `30d1b061…2e5290c7`, tap `a33fc8d1…a40387e08913`:
    /// 1000/1001/1002/1003 at 15:37:32, popup blue 0.986 at :33, no
    /// gateway frame between the 1003 answer and the sheet. The exact
    /// `order` assertion below is the client half of that witness; the
    /// elapsed popup timing stays an exe-capture pin.
    #[test]
    fn relay_down_notice_holds_the_pinned_1003_rows_until_ok() {
        let row = ChannelState {
            gateway_id: 1,
            channel_id: 2,
            capacity: 10,
            population: 3,
            active: true,
        };
        let (port, server) = spawn_boot_gateway_with_channels(vec![row]);
        let (report, _gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        let (hero, order) = server.join().unwrap();

        assert_eq!(
            order,
            [
                Request::Authorize.id(),
                Response::Authorize.id(),
                Request::GetChannelList.id(),
                Response::GetChannelList.id(),
                Request::ChannelLogin.id(),
                Response::ChannelLogin.id(),
                Request::GetChannelInfo.id(),
                Response::RoomList.id(),
                Request::GetCharacterInfo.id(),
                Response::GetCharacterInfo.id(),
            ],
            "exe boot wire order 1000/1001/1002/1003 before the notice"
        );
        assert_eq!(report.channels, [row], "1003 carries the held row");

        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, Some(&hero));
        crate::stage_channel_list_after_relay_gate(&mut game, report.channels, true);
        assert_eq!(game.screen(), Screen::Avi, "notice is not a boot sheet");
        assert!(game.relay_down_notice_pending());
        assert!(game.enter_screen(Screen::Planet));
        assert!(game.enter_screen(Screen::Channel));
        assert_eq!(
            game.planet_modal(),
            Some(PlanetModal::RelayDown),
            "1003 rows arrive behind the exe's notice"
        );
        assert!(game.channel_rows().is_empty(), "the notice holds the rows");

        game.ingest_snapshot(&o2jam_shell::InputSnapshot::click_at(400, 365));
        assert_eq!(game.planet_modal(), None, "OK releases the held rows");
        assert_eq!(game.channel_rows(), [row]);
    }

    /// Ticket #696: the OK timing bracket of the relay notice.
    /// Live caller chain: `main.rs::run_online` ->
    /// `connect::connect_and_login_with_transport` (1000/1001/1002/1003
    /// on the scripted gateway) -> `stage_channel_list_after_relay_gate`
    /// -> `enter_screen(Channel)` -> `open_relay_down_dialog` -> OK at
    /// the pinned (400,365) rect -> `dismiss_relay_down_dialog`.
    /// Pin `64caf0c4…8ebd629bbec7208`: 1003 at 15:37:32, popup at :33,
    /// no gateway frame in between. The gateway signals its 1003 write
    /// on a channel; the test stages the sheet and OK events on that
    /// same channel, so the bracket is ordered by happens-before, not
    /// by wall-clock stamps on two threads (#754). The gateway keeps
    /// the socket open through the click and checks a quiet wire in
    /// the whole window — the leg where the timing is the behavior.
    /// No timeout is invented as an exe rule.
    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn relay_notice_ok_click_comes_after_the_1003_answer_with_no_wire_gap() {
        let row = ChannelState {
            gateway_id: 1,
            channel_id: 2,
            capacity: 10,
            population: 3,
            active: true,
        };
        let held = spawn_boot_gateway_channels_held(vec![row]);
        let (report, _gateway) =
            connect::connect_and_login_with_transport(&boot_options(held.port)).unwrap();
        let answer_written = held
            .events
            .recv()
            .expect("the gateway wrote the 1003 answer");
        assert_eq!(answer_written, NoticeEvent::AnswerWritten);

        let mut game = o2jam_shell::ScreenGame::new();
        crate::stage_channel_list_after_relay_gate(&mut game, report.channels.clone(), true);
        assert!(
            !game.relay_down_dialog_open(),
            "boot keeps the notice pending"
        );
        assert!(game.enter_screen(Screen::Planet));
        assert!(game.enter_screen(Screen::Channel));
        assert_eq!(game.planet_modal(), Some(PlanetModal::RelayDown));
        assert!(game.channel_rows().is_empty(), "rows wait behind the sheet");
        held.staged_events.send(NoticeEvent::SheetShown).unwrap();

        game.ingest_snapshot(&o2jam_shell::InputSnapshot::click_at(400, 365));
        held.staged_events.send(NoticeEvent::OkClicked).unwrap();
        assert_eq!(game.planet_modal(), None, "OK dismisses the notice");
        assert_eq!(game.channel_rows(), [row], "OK reveals the 1003 rows");

        held.release.send(()).unwrap();
        let (hero, order) = held.server.join().unwrap();
        stage_online_identity(&mut game, Some(&hero));

        assert_eq!(
            order,
            [
                Request::Authorize.id(),
                Response::Authorize.id(),
                Request::GetChannelList.id(),
                Response::GetChannelList.id(),
                Request::ChannelLogin.id(),
                Response::ChannelLogin.id(),
                Request::GetChannelInfo.id(),
                Response::RoomList.id(),
                Request::GetCharacterInfo.id(),
                Response::GetCharacterInfo.id(),
            ],
            "no gateway frame between the 1003 answer and the OK click"
        );
        let bracket: Vec<NoticeEvent> = std::iter::once(answer_written)
            .chain(held.events.try_iter())
            .collect();
        assert_eq!(
            bracket,
            [
                NoticeEvent::AnswerWritten,
                NoticeEvent::SheetShown,
                NoticeEvent::OkClicked,
            ],
            "answer, sheet, OK in happens-before order"
        );
    }

    /// Ticket #393: the blue "NORMAL mode only" sheet owns the
    /// board after a lit emblem click. Live chain:
    /// `main.rs::run_online` -> `connect_and_login_with_transport` ->
    /// `stage_channel_list_after_relay_gate` -> splash dismissal ->
    /// `ScreenGame::click_planet` at the pinned EASY rect ->
    /// `dispatch_planet_action` -> `enter_screen(Channel)` ->
    /// `open_relay_down_dialog` -> `click_dispatch` ->
    /// `click_planet_modal` -> OK at the pinned (400,365) rect.
    /// `docs/captures/t240/wine-drive.log` pins the popup
    /// (`max_blue=0.986`, fallback OK, `max_blue=0.000`).
    #[test]
    fn normal_mode_popup_blocks_canvas_clicks_after_lit_emblem() {
        use std::collections::HashMap;

        use o2jam_shell::avatar::{PlacementRole, ScenePlacement};
        use o2jam_shell::screens::side::{PLANET_BUTTON_EASY_CODE, PLANET_EASY_RECT};

        let row = ChannelState {
            gateway_id: 1,
            channel_id: 2,
            capacity: 10,
            population: 3,
            active: true,
        };
        let (port, server) = spawn_boot_gateway_with_channels(vec![row]);
        let (report, _gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        let (hero, _) = server.join().unwrap();

        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, Some(&hero));
        crate::stage_channel_list_after_relay_gate(&mut game, report.channels, true);
        game.load_scene(
            Screen::Planet,
            vec![ScenePlacement {
                id: "easy".to_owned(),
                code: PLANET_BUTTON_EASY_CODE,
                sprite: None,
                rect: PLANET_EASY_RECT,
                role: PlacementRole::Single,
            }],
            HashMap::new(),
        );
        // #385: the pinned ESC key leaves Avi; a canvas click is not
        // an exe dismiss edge any more.
        game.menu_key(o2jam_shell::MenuKey::Back, true);
        assert_eq!(game.screen(), Screen::Planet);

        game.ingest_snapshot(&o2jam_shell::InputSnapshot::click_at(136, 88));
        assert_eq!(game.screen(), Screen::Channel);
        assert_eq!(game.planet_modal(), Some(PlanetModal::RelayDown));

        game.ingest_snapshot(&o2jam_shell::InputSnapshot::click_at(526, 248));
        assert_eq!(
            game.planet_modal(),
            Some(PlanetModal::RelayDown),
            "the sheet still owns the canvas after a row-face click"
        );
        assert!(game.channel_rows().is_empty(), "rows stay behind the sheet");

        game.ingest_snapshot(&o2jam_shell::InputSnapshot::click_at(400, 365));
        assert_eq!(game.planet_modal(), None, "OK clears the blue sheet");
        assert_eq!(game.channel_rows(), [row]);
    }

    /// Ticket #409: conformance of the client's three-record cycle
    /// against the exe's pinned bare-board and dialog windows. Live
    /// chain: `main.rs::run_online` -> `setup_online` ->
    /// `assemble_online_session` -> `OnlineSession::stage_live_art`
    /// -> `ScreenGame::paint_at` -> `tick_planet_promo_at` ->
    /// `PlanetBoardState::tick_promo_clocked`.
    /// Solo gaps `3056.5/2957.9/3052.9` (citation `d135105a…4ef3b0fe`);
    /// guest/dialog gaps `2955.6/3053.6/2956.2` and
    /// `2975.7/2966.4/3066.1` (boot-4 manifest `78e0617b…7c3ba9de8`).
    #[test]
    fn promo_cadence_conforms_on_solo_guest_and_dialog_arms() {
        if !archives_present() {
            println!("SKIP promo_cadence_conforms_on_solo_guest_and_dialog_arms: missing install-root interface archive");
            return;
        }
        // The exe's slowest and fastest three-gap samples bound the
        // 100 ms-poll cadence on every arm; our clock steps at 3000 ms.
        const MIN_EXE_GAP_MS: u64 = 2_955;
        const MAX_EXE_GAP_MS: u64 = 3_067;

        for user in ["solo", "guest"] {
            let (port, server) = spawn_boot_gateway();
            let (report, gateway) =
                connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
            let mut game = o2jam_shell::ScreenGame::new();
            stage_online_identity(&mut game, report.character.as_ref());
            let mut session =
                assemble_online_session(game, gateway, Some(user), None, None, None).unwrap();
            server.join().unwrap();
            let game = session.game_mut();
            game.menu_key(o2jam_shell::MenuKey::Back, true);
            assert_eq!(game.screen(), Screen::Planet, "{user} reaches the board");

            let changes = promo_changes_between(game, 0, 9_500);
            assert_eq!(changes.len(), 3, "{user}: three record changes");
            let shown: Vec<u32> = changes.iter().map(|(_, index)| *index).collect();
            assert_eq!(shown, [2, 3, 1], "{user}: three-record cycle");
            let instants: Vec<u64> = changes.iter().map(|(ms, _)| *ms).collect();
            let gaps: Vec<u64> = instants.windows(2).map(|pair| pair[1] - pair[0]).collect();
            assert_eq!(gaps.len(), 2, "{user}: two measured gaps");
            assert!(
                gaps.iter()
                    .all(|gap| (MIN_EXE_GAP_MS..=MAX_EXE_GAP_MS).contains(gap)),
                "{user}: cadence inside the exe envelope, got {gaps:?}"
            );
        }

        let (port, server) = spawn_boot_gateway();
        let (report, gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, report.character.as_ref());
        let mut session =
            assemble_online_session(game, gateway, Some("dialog"), None, None, None).unwrap();
        server.join().unwrap();
        let game = session.game_mut();
        game.menu_key(o2jam_shell::MenuKey::Back, true);
        game.menu_key(o2jam_shell::MenuKey::Confirm, true);
        assert_eq!(
            game.screen(),
            Screen::Channel,
            "dialog raised over the board"
        );

        // #876 correction: the dialog belongs to CStatePlanet, whose
        // update keeps paging the banner behind the sheet. The v3
        // quiesced exe pair shows a different promo frame under the
        // Channel dialog, so the old "dialog holds" expectation was a
        // stand-in, not an exe pin.
        let changes = promo_changes_between(game, 0, 9_500);
        assert_eq!(
            changes.len(),
            3,
            "the dialog arm keeps the three-record cycle"
        );
        let shown: Vec<u32> = changes.iter().map(|(_, index)| *index).collect();
        assert_eq!(shown, [2, 3, 1], "the dialog arm cycles the same records");
        game.enter_screen(Screen::Planet);
        let resumed = promo_changes_between(game, 9_500, 12_500);
        assert_eq!(resumed.len(), 1, "the board keeps one tick per cadence");
        assert_eq!(resumed[0].1, 2, "the cycle resumes on the next record");
    }

    /// Count bright text pixels and magenta ribbon pixels in one
    /// native-frame region. The two colours separate the five dated
    /// cell captions from the diagonal NEW ITEM ribbon in the pinned
    /// exe frame.
    fn promo_ink_counts(
        frame: &[u32],
        left: usize,
        top: usize,
        right: usize,
        bottom: usize,
    ) -> (u32, u32) {
        let (mut bright, mut magenta) = (0, 0);
        for y in top..bottom {
            for x in left..right {
                let pixel = frame[y * 800 + x];
                let red = pixel & 0xff;
                let green = (pixel >> 8) & 0xff;
                let blue = (pixel >> 16) & 0xff;
                if red > 0xb4 && green > 0xb4 && blue > 0xb4 {
                    bright += 1;
                }
                if red > 0x8c && blue > 0x8c && green + 0x3c < red && green + 0x3c < blue {
                    magenta += 1;
                }
            }
        }
        (bright, magenta)
    }

    /// Ticket #400: the five dated promo cells and the NEW ITEM
    /// ribbon are the real banner art, not a flat stand-in. Live
    /// chain: `main.rs::run_online` -> `setup_online` ->
    /// `assemble_online_session` -> `OnlineSession::stage_live_art`
    /// -> `live_art::stage_interface_scenes` -> `ScreenGame::load_scene`
    /// -> `paint_at` -> `paint_planet_scene`. Region counts come from
    /// the exe frame sha256 `235f5352…c21` in `docs/captures/t240/`;
    /// the ±40 envelope covers archive decode and the capture's
    /// screenshot scaling. Skips cleanly without game data (#0a3ba).
    #[test]
    fn promo_banner_stages_five_dated_cells_and_new_item_ribbon() {
        if !archives_present() {
            println!("SKIP promo_banner_stages_five_dated_cells_and_new_item_ribbon: missing install-root interface archive");
            return;
        }
        let (port, server) = spawn_boot_gateway();
        let (report, gateway) =
            connect::connect_and_login_with_transport(&boot_options(port)).unwrap();
        let mut game = o2jam_shell::ScreenGame::new();
        stage_online_identity(&mut game, report.character.as_ref());
        let mut session =
            assemble_online_session(game, gateway, Some("gate"), None, None, None).unwrap();
        server.join().unwrap();
        let game = session.game_mut();
        game.menu_key(o2jam_shell::MenuKey::Back, true);
        assert_eq!(game.screen(), Screen::Planet);

        let mut buf = vec![0u32; 800 * 600];
        game.paint_at(
            &mut RenderFrame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            0,
        );

        // (label, left, top, right, bottom, exe bright, exe magenta)
        let regions = [
            ("1일", 271, 390, 322, 450, 200, 0),
            ("1일+이벤트", 324, 390, 397, 450, 255, 0),
            ("7일", 400, 390, 456, 450, 173, 0),
            ("30일", 458, 390, 514, 450, 112, 0),
            ("90일", 516, 390, 635, 450, 431, 0),
            ("NEW ITEM", 57, 175, 166, 260, 774, 2478),
        ];
        for (label, left, top, right, bottom, exe_bright, exe_magenta) in regions {
            let (bright, magenta) = promo_ink_counts(&buf, left, top, right, bottom);
            assert!(
                bright.abs_diff(exe_bright) <= 40,
                "{label}: bright ink {bright} differs from exe {exe_bright}"
            );
            assert!(
                magenta.abs_diff(exe_magenta) <= 40,
                "{label}: magenta ink {magenta} differs from exe {exe_magenta}"
            );
        }
    }

    /// Same boot chain, relay-up arm: no notice, the existing
    /// `set_channels` path still loads the rows immediately.
    #[test]
    fn relay_up_boot_keeps_the_existing_channel_path() {
        let channels = vec![o2jam_net::ChannelState {
            gateway_id: 1,
            channel_id: 2,
            capacity: 10,
            population: 1,
            active: true,
        }];
        let mut game = o2jam_shell::ScreenGame::new();
        crate::stage_channel_list_after_relay_gate(&mut game, channels.clone(), false);
        assert!(!game.relay_down_dialog_open());
        assert_eq!(game.channel_rows(), channels);
    }

    /// The information sheet comes from `Dialog_Information.bnd`
    /// via the same declaration the live boot stages; skip cleanly
    /// in CI without archives (#0a3ba).
    #[test]
    fn relay_down_sheet_stages_from_the_installed_information_block() {
        if !archives_present() {
            println!("SKIP relay_down_sheet_stages_from_the_installed_information_block: missing install-root interface archive");
            return;
        }
        let archive = o2jam_shell::staging::read_install_archives(&install_root())
            .interface
            .expect("interface archive present");
        let mut game = o2jam_shell::ScreenGame::new();
        crate::live_art::stage_relay_down_sheet(&mut game, &archive);
        assert!(game.relay_down_art_staged());
    }

    /// OPEN DEVIATION: the tracked poll in this test is the shell's
    /// `#858` 07DA/07DB (`0x07da` / `0x07db`) user-list poll pair with a
    /// one-07DA-per-visit latch and injected `Instant` clock — `room_fuse.rs`
    /// itself states no exe refresh trigger is pinned. The scene-enable
    /// map it asserts (Avi, Planet and Channel disabled; Room and
    /// Waiting enabled via `fuse_watcher_watched()`) is also shell flow
    /// mapping: in exe `FUN_00558b10` (VA `0x558b10` / file `0x158b10`)
    /// the `FUN_00478a00() != 7 && != 8` check sits on the separate
    /// 15,000 ms `0x1771` keepalive arm, whereas the 5,000 ms
    /// (`FUN_00411ea0(..., 5000, 1)`) tracked-node queue walk below it
    /// runs outside that scene gate, checks node type word `+2 == 0` and
    /// 20,000 ms elapsed, posts `FUN_00478c90(1, 0xffd, 0x64d02c, 0)` and
    /// erases one node. Only the 20,000 ms overdue literal and
    /// one-OK Information sheet family overlap with exe statics.
    /// Evidence: ev_02c42f02bcf7f4f1e06ffab6080c758af919d702aaf1562c2e65702c040c457f,
    /// ev_b883667940629341c301d6ae7e18d4f1fe87bad63ad354c28eb0d0aaf42cc280.
    /// next evidence step: pin the writers of tracked nodes with
    /// `node+2 == 0` in exe state `5` (Waiting/Room scenes) and map
    /// scene ids `7`/`8` and Channel before claiming exe scene gating
    /// under #916 (#367/#858).
    #[test]
    fn room_fuse_sheet_skips_avi_and_planet_scenes_and_fires_elsewhere_after_07da_starves() {
        use std::time::Instant;

        let mut game = o2jam_shell::ScreenGame::new();
        crate::stage_channel_list_after_relay_gate(&mut game, vec![], true);

        game.pump_room_user_list_fuse();
        assert!(
            !game.room_no_response_fuse_enabled(),
            "scene 7 (Avi) is skipped"
        );
        assert!(
            !game.room_no_response_dialog_open(),
            "boot Avi never shows the fuse"
        );
        game.enter_screen(Screen::Planet);
        game.pump_room_user_list_fuse();
        assert!(!game.room_no_response_fuse_enabled());
        assert!(
            !game.room_no_response_dialog_open(),
            "scene 8 (Planet) never shows the fuse"
        );

        game.enter_screen(Screen::Channel);
        assert!(
            !game.room_no_response_fuse_enabled(),
            "Channel is the scene-8 Planet state"
        );
        game.enter_screen(Screen::Room);
        assert!(game.room_no_response_fuse_enabled());
        let now = Instant::now();
        assert!(game.track_room_user_list_send_at(
            now.checked_sub(Duration::from_secs(21))
                .expect("clock margin")
        ));
        assert!(game.enter_screen(Screen::Waiting));
        assert!(
            game.room_no_response_fuse_enabled(),
            "every scene except 7/8 watches the global node"
        );
        game.pump_room_user_list_fuse_at(now);
        assert!(
            game.room_no_response_dialog_open(),
            "starved 07DA node opens the sheet after leaving Room"
        );
    }

    /// CONFIRMED (static evidence; test cleanup only, not red-capable):
    /// the test drives the shell's `#858` ADR 07DA poll latch to open
    /// the sheet, then clicks only the staged `INFORMATION_OK_CODE`
    /// (`0x21200002`) rect center derived from `Dialog_Information.bnd`;
    /// no literal aim remains. `FUN_00433f50` (VA `0x433f50`, file
    /// `0x33f50`) tests `0x21200002` and posts
    /// `FUN_00478c90(100, 0, 0, 0)` (VA `0x478c90`, file `0x78c90`,
    /// queue type `100`). Its code reference is the CDInformation vtable
    /// data slot at `0x6449c4`; a direct `FUN_00433840` call path is not
    /// proven. The sheet stages from `Dialog_Information` via
    /// `FUN_0048a060` and `FUN_00548640` ordinal rect pairing. The old
    /// literal aims `(1,1)` and center `(401,369)` also passed the old
    /// code because the fallback OK rect `(343,356,117,26)` equals the
    /// staged rect `(102,150)` + origin `(241,206)`.
    /// Evidence: ev_ed68de2411ab409a01de160d0c63bcb8c1589be35f74096e8796eb11f9cfe277,
    /// ev_9e42481338fe93f06265345b3afd7c5898811030af26e1442d1f3280a72444e6,
    /// ev_02c42f02bcf7f4f1e06ffab6080c758af919d702aaf1562c2e65702c040c457f,
    /// ev_b883667940629341c301d6ae7e18d4f1fe87bad63ad354c28eb0d0aaf42cc280,
    /// ev_1445bceb62c28504fc37b73ae70a1b20bcd72110bf21f64e99c4a7d5fb16f798.
    /// The separate 07DA poll trigger remains OPEN in
    /// `room_fuse_sheet_skips_avi_and_planet_scenes_and_fires_elsewhere_after_07da_starves`.
    /// Skips cleanly in CI without archives (#0a3ba).
    #[test]
    fn room_fuse_ok_uses_the_staged_information_block_rect() {
        if !archives_present() {
            println!("SKIP room_fuse_ok_uses_the_staged_information_block_rect: missing install-root interface archive");
            return;
        }
        let archive = o2jam_shell::staging::read_install_archives(&install_root())
            .interface
            .expect("interface archive present");
        let mut game = o2jam_shell::ScreenGame::new();
        crate::live_art::stage_relay_down_sheet(&mut game, &archive);
        crate::stage_channel_list_after_relay_gate(&mut game, vec![], true);
        game.enter_screen(Screen::Planet);
        game.enter_screen(Screen::Channel);
        game.enter_screen(Screen::Room);
        let now = Instant::now();
        assert!(game.track_room_user_list_send_at(
            now.checked_sub(Duration::from_secs(21))
                .expect("clock margin")
        ));
        game.pump_room_user_list_fuse_at(now);
        assert!(game.room_no_response_sheet_staged());

        game.ingest_snapshot(&o2jam_shell::InputSnapshot::click_at(1, 1));
        assert!(
            game.room_no_response_dialog_open(),
            "a click outside the staged OK rect does not dismiss"
        );
        let (ok_x, ok_y) = crate::live_leg_support::information_ok_centre();
        game.ingest_snapshot(&o2jam_shell::InputSnapshot::click_at(ok_x, ok_y));
        assert_eq!(game.room_no_response_dismissal_queued(), Some(100));
        game.pump_dialog_queue();
        assert!(
            !game.room_no_response_dialog_open(),
            "the staged OK rect dismisses through the dialog queue"
        );
    }
}
