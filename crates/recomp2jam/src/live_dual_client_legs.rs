#![cfg(test)]

//! Deterministic two-client legs for Room, Waiting and Loading fan-out.
//!
//! One loopback listener serves both Rust clients. Every leg boots through
//! the real connect entry and session assembly. Missing `install-root`
//! archives skip the leg cleanly (#0a3ba).

pub(crate) mod harness {
    use std::io::Write;
    use std::net::{TcpListener, TcpStream};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::sync::{Arc, Mutex};
    use std::thread::{self, JoinHandle};
    use std::time::{Duration, Instant};

    use o2jam_net::frame::decode_frame;
    use o2jam_net::testing::read_frame;
    use o2jam_net::{
        AuthResponse, ChannelList, ChannelLoginResponse, Frame, JoinRoomResponse, Request,
        RoomList, WireMessage,
    };
    use o2jam_render::{Rect, NATIVE_HEIGHT, NATIVE_WIDTH};
    use o2jam_shell::screens::paint::ChannelChatMessage;
    use o2jam_shell::{GameLoop, Keymap, Screen, ScreenGame};
    use winit::keyboard::KeyCode;

    use crate::live_leg_support::{
        channel_row, dismiss_splash, enter_room_by_clicks, join_waiting_by_click, paint,
        read_frame_until_eof, room_row, route_raw_key,
    };
    use crate::{
        assemble_online_session, connect, session::OnlineSession,
        stage_channel_list_after_relay_gate, stage_online_identity, stage_online_rooms,
    };

    /// One listener serves exactly two Rust clients in every leg.
    pub(crate) const CLIENT_COUNT: usize = 2;

    /// A slow guest paint must not end the server's read loop (#592 review).
    const GATEWAY_READ_TIMEOUT: Duration = Duration::from_secs(300);
    const SIGNAL_WAIT: Duration = Duration::from_secs(300);
    const POLL_STEP: Duration = Duration::from_millis(2);

    /// Shared scenario vocabulary. These names are test-owned literals,
    /// not values read from the 7.55 client.
    pub(crate) const ROOM_NUMBER: i32 = 3;
    pub(crate) const MASTER_MEMBER_ID: u8 = 0;
    pub(crate) const GUEST_MEMBER_ID: u8 = 1;
    pub(crate) const MASTER_NAME: &str = "Alpha";
    pub(crate) const GUEST_NAME: &str = "Beta";
    pub(crate) const WHISPER_SENDER: &str = MASTER_NAME;
    pub(crate) const WHISPER_TARGET: &str = "beta";
    pub(crate) const WHISPER_CONTENT: &str = "psst";
    const BOOT_USER_ID_BASE: i32 = 7;

    pub(crate) const DISBAND_OPCODE: u16 = 2007;
    pub(crate) const WHISPER_SEND_OPCODE: u16 = 2017;
    pub(crate) const WHISPER_RECEIVE_OPCODE: u16 = 2019;
    pub(crate) const SLOT_UPDATE_OPCODE: u16 = 3009;
    pub(crate) const START_REQUEST_OPCODE: u16 = 4010;
    pub(crate) const START_ANSWER_OPCODE: u16 = 4011;
    pub(crate) const LOADED_CONFIRM_OPCODE: u16 = 4012;
    pub(crate) const MEMBER_STATE_OPCODE: u16 = 4026;
    pub(crate) const MUSIC_STATE_OPCODE: u16 = 4037;
    pub(crate) const ACQUIRE_MUSIC_OPCODE: u16 = 4035;

    const ROOM_CHAT_ID: &str = "IDC_LIST_SROOM_CHAT";
    const DOWNLOAD_BADGE_SPRITE: &str = "Wait_Downloding.ojs";
    const SEAT_PARENT_PREFIX: &str = "IDC_BUTTON_SWAIT_EXTEND";

    /// Which side of the fake socket carried one frame.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum Direction {
        ClientToServer,
        ServerToClient,
    }

    /// One frame in a client's wire leg, tagged with the harness label.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(crate) struct WireRecord {
        pub(crate) direction: Direction,
        pub(crate) harness_tag: String,
        pub(crate) id: u16,
        pub(crate) payload: Vec<u8>,
    }

    #[derive(Clone)]
    struct LoggedFrame {
        harness_tag: String,
        frame: Frame,
    }

    struct ClientChannels {
        index: usize,
        script: Receiver<Vec<u8>>,
        written: Sender<()>,
        requests: Sender<u16>,
        join_written: Sender<()>,
        c2s: Arc<Mutex<Vec<Vec<LoggedFrame>>>>,
        s2c: Arc<Mutex<Vec<Vec<LoggedFrame>>>>,
        harness_tag: Arc<Mutex<String>>,
    }

    /// Server-side handles the reader loop needs after boot.
    struct ReaderChannels {
        index: usize,
        requests: Sender<u16>,
        join_written: Sender<()>,
        c2s: Arc<Mutex<Vec<Vec<LoggedFrame>>>>,
        harness_tag: Arc<Mutex<String>>,
    }

    struct ClientLink {
        script: Sender<Vec<u8>>,
        written: Receiver<()>,
        requests: Receiver<u16>,
        join_written: Receiver<()>,
    }

    /// Fake Memoryer listener shared by both booted clients.
    pub(crate) struct DualGateway {
        port: u16,
        links: Vec<ClientLink>,
        c2s: Arc<Mutex<Vec<Vec<LoggedFrame>>>>,
        s2c: Arc<Mutex<Vec<Vec<LoggedFrame>>>>,
        harness_tag: Arc<Mutex<String>>,
        next_client: AtomicUsize,
        server: JoinHandle<()>,
    }

    impl DualGateway {
        /// Bind a loopback listener with one 3003 snapshot for both clients.
        pub(crate) fn spawn(joined: o2jam_net::JoinedRoom) -> Self {
            Self::spawn_with_rooms(vec![joined; CLIENT_COUNT])
        }

        /// Same listener with per-client snapshots, so master and guest can
        /// hold different member ids (#559, #592).
        pub(crate) fn spawn_with_rooms(rooms: Vec<o2jam_net::JoinedRoom>) -> Self {
            assert_eq!(rooms.len(), CLIENT_COUNT, "two joined snapshots");
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            let c2s = Arc::new(Mutex::new(vec![Vec::new(); CLIENT_COUNT]));
            let s2c = Arc::new(Mutex::new(vec![Vec::new(); CLIENT_COUNT]));
            let harness_tag = Arc::new(Mutex::new("dual-client-room".to_owned()));
            let (links, channels) = Self::client_channels(&c2s, &s2c, &harness_tag);
            let server = serve_clients(listener, rooms, channels);
            Self {
                port,
                links,
                c2s,
                s2c,
                harness_tag,
                next_client: AtomicUsize::new(0),
                server,
            }
        }

        /// Process hosting the fake gateway's server threads.
        pub(crate) fn harness_process_id() -> u32 {
            std::process::id()
        }

        /// Label later wire records with a harness-local tag.
        pub(crate) fn set_harness_tag(&self, tag: &str) {
            *self.harness_tag.lock().unwrap() = tag.to_owned();
        }

        /// Boot one client through login, channel staging and assembly.
        pub(crate) fn boot_client(&self, name: &str) -> (usize, OnlineSession) {
            let index = self.next_client.fetch_add(1, Ordering::Relaxed);
            assert!(index < CLIENT_COUNT, "gateway serves two clients");
            let options = connect::ConnectOptions {
                host: "127.0.0.1".to_owned(),
                port: self.port(),
                user_id: i32::try_from(index).unwrap() + BOOT_USER_ID_BASE,
                token: name.to_owned(),
                gender: o2jam_net::Gender::Any,
                relay_key1: 0,
                relay_key2: 0,
                channel: Some((1, 2)),
                character: false,
                wallet: false,
                avatar_opa: None,
                join_room: None,
                room_password: String::new(),
                song: None,
            };
            let (report, gateway) = connect::connect_and_login_with_transport(&options).unwrap();
            let mut game = o2jam_shell::ScreenGame::new();
            stage_online_identity(&mut game, report.character.as_ref());
            stage_channel_list_after_relay_gate(&mut game, report.channels.clone(), false);
            stage_online_rooms(&mut game, report.rooms.clone());
            let mut session =
                assemble_online_session(game, gateway, Some(name), None, None, None).unwrap();
            session.set_resident_channel(channel_row());
            (index, session)
        }

        /// Push the same raw S2C frames to both sockets, in order.
        pub(crate) fn broadcast(&self, frames: &[Vec<u8>]) {
            for frame in frames {
                for link in &self.links {
                    link.script.send(frame.clone()).unwrap();
                }
                for link in &self.links {
                    link.written.recv_timeout(SIGNAL_WAIT).unwrap();
                }
            }
        }

        /// Wait for one C2S opcode on one socket. Frames stay in the log.
        pub(crate) fn wait_for_request(&self, client: usize, want: u16) {
            loop {
                let id = self.links[client]
                    .requests
                    .recv_timeout(SIGNAL_WAIT)
                    .unwrap_or_else(|_| panic!("client {client} never sent opcode {want}"));
                if id == want {
                    return;
                }
            }
        }

        /// Whether one C2S opcode is in the persisted log.
        fn logged_request(&self, client: usize, want: u16) -> bool {
            self.c2s.lock().unwrap()[client]
                .iter()
                .any(|logged| logged.frame.id == want)
        }

        /// Wait for a C2S opcode without consuming a request signal.
        pub(crate) fn wait_for_logged_request(&self, client: usize, want: u16) {
            let deadline = Instant::now() + SIGNAL_WAIT;
            while Instant::now() < deadline {
                if self.logged_request(client, want) {
                    return;
                }
                thread::sleep(POLL_STEP);
            }
            panic!("client {client} never logged opcode {want}");
        }

        /// Paint the client until its timed gate posts one C2S opcode.
        pub(crate) fn paint_until_logged_request(
            &self,
            session: &mut OnlineSession,
            client: usize,
            want: u16,
        ) {
            let deadline = Instant::now() + SIGNAL_WAIT;
            while Instant::now() < deadline {
                paint(session);
                if self.logged_request(client, want) {
                    return;
                }
                thread::sleep(POLL_STEP);
            }
            panic!("client {client} never posted opcode {want} while painting");
        }

        /// Both wire legs, ordered as the fake server saw them.
        pub(crate) fn wire_log(&self, client: usize) -> Vec<WireRecord> {
            let c2s = self.c2s.lock().unwrap();
            let s2c = self.s2c.lock().unwrap();
            c2s[client]
                .iter()
                .map(|logged| self.record(Direction::ClientToServer, logged))
                .chain(
                    s2c[client]
                        .iter()
                        .map(|logged| self.record(Direction::ServerToClient, logged)),
                )
                .collect()
        }

        fn record(&self, direction: Direction, logged: &LoggedFrame) -> WireRecord {
            WireRecord {
                direction,
                harness_tag: logged.harness_tag.clone(),
                id: logged.frame.id,
                payload: logged.frame.payload.clone(),
            }
        }

        /// Drop clients and script senders, then join the gateway threads.
        pub(crate) fn finish(self, sessions: Vec<OnlineSession>) {
            drop(sessions);
            let Self { links, server, .. } = self;
            drop(links);
            server.join().unwrap();
        }

        fn port(&self) -> u16 {
            self.port
        }

        fn client_channels(
            c2s: &Arc<Mutex<Vec<Vec<LoggedFrame>>>>,
            s2c: &Arc<Mutex<Vec<Vec<LoggedFrame>>>>,
            harness_tag: &Arc<Mutex<String>>,
        ) -> (Vec<ClientLink>, Vec<ClientChannels>) {
            (0..CLIENT_COUNT)
                .map(|index| {
                    let (script, script_rx) = mpsc::channel::<Vec<u8>>();
                    let (written_tx, written) = mpsc::channel::<()>();
                    let (requests_tx, requests) = mpsc::channel::<u16>();
                    let (join_tx, join_written) = mpsc::channel::<()>();
                    (
                        ClientLink {
                            script,
                            written,
                            requests,
                            join_written,
                        },
                        ClientChannels {
                            index,
                            script: script_rx,
                            written: written_tx,
                            requests: requests_tx,
                            join_written: join_tx,
                            c2s: Arc::clone(c2s),
                            s2c: Arc::clone(s2c),
                            harness_tag: Arc::clone(harness_tag),
                        },
                    )
                })
                .unzip()
        }

        /// 3003 write signal for one client's staged row click.
        fn join_signal(&self, client: usize) -> &Receiver<()> {
            &self.links[client].join_written
        }
    }

    /// Bind, accept two sockets and join both server handlers.
    fn serve_clients(
        listener: TcpListener,
        rooms: Vec<o2jam_net::JoinedRoom>,
        channels: Vec<ClientChannels>,
    ) -> JoinHandle<()> {
        thread::spawn(move || {
            let mut handlers = Vec::with_capacity(CLIENT_COUNT);
            for (index, channels) in channels.into_iter().enumerate() {
                let stream = accept_with_retry(&listener);
                let joined = rooms[index].clone();
                handlers.push(thread::spawn(move || {
                    serve_client(stream, joined, channels)
                }));
            }
            for handler in handlers {
                handler.join().unwrap();
            }
        })
    }

    fn accept_with_retry(listener: &TcpListener) -> TcpStream {
        loop {
            match listener.accept() {
                Ok((stream, _)) => return stream,
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(error) => panic!("dual gateway accept failed: {error}"),
            }
        }
    }

    /// One accepted socket's boot and steady-state server loop.
    fn serve_client(
        mut stream: TcpStream,
        joined: o2jam_net::JoinedRoom,
        channels: ClientChannels,
    ) {
        stream.set_read_timeout(Some(GATEWAY_READ_TIMEOUT)).unwrap();
        answer_boot(&mut stream, &joined, channels);
    }

    /// The shared 1000/1001/1002/1003 exchange for one socket.
    fn answer_boot(
        stream: &mut TcpStream,
        joined: &o2jam_net::JoinedRoom,
        channels: ClientChannels,
    ) {
        assert_eq!(read_frame(stream).id, Request::Authorize.id());
        stream
            .write_all(
                &AuthResponse {
                    result_code: 0,
                    tail: Vec::new(),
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
        start_writer(stream, channels, joined);
    }

    /// Start the scripted S2C writer, then read C2S frames until EOF.
    fn start_writer(
        stream: &mut TcpStream,
        channels: ClientChannels,
        joined: &o2jam_net::JoinedRoom,
    ) {
        let ClientChannels {
            index,
            script,
            written,
            requests,
            join_written,
            c2s,
            s2c,
            harness_tag,
        } = channels;
        let writer_tag = Arc::clone(&harness_tag);
        let writer_log = Arc::clone(&s2c);
        let mut writer_stream = stream.try_clone().unwrap();
        let writer = thread::spawn(move || {
            for frame in script {
                let decoded = decode_frame(&frame).expect("scripted S2C frame decodes");
                writer_stream.write_all(&frame).unwrap();
                let tag = { writer_tag.lock().unwrap().clone() };
                writer_log.lock().unwrap()[index].push(LoggedFrame {
                    harness_tag: tag,
                    frame: decoded,
                });
                written.send(()).unwrap();
            }
        });
        serve_reader(
            stream,
            joined,
            ReaderChannels {
                index,
                requests,
                join_written,
                c2s,
                harness_tag,
            },
            writer,
        );
    }

    /// Record and dispatch every C2S frame after boot.
    fn serve_reader(
        stream: &mut TcpStream,
        joined: &o2jam_net::JoinedRoom,
        channels: ReaderChannels,
        writer: JoinHandle<()>,
    ) {
        while let Some(frame) = read_frame_until_eof(stream) {
            let tag = { channels.harness_tag.lock().unwrap().clone() };
            channels.c2s.lock().unwrap()[channels.index].push(LoggedFrame {
                harness_tag: tag,
                frame: frame.clone(),
            });
            let _ = channels.requests.send(frame.id);
            answer_join_when_asked(stream, joined, &channels, frame.id);
        }
        writer.join().unwrap();
    }

    fn answer_join_when_asked(
        stream: &mut TcpStream,
        joined: &o2jam_net::JoinedRoom,
        channels: &ReaderChannels,
        id: u16,
    ) {
        if id != Request::JoinWaiting.id() {
            return;
        }
        stream
            .write_all(
                &JoinRoomResponse {
                    result_code: 0,
                    room: Some(joined.clone()),
                }
                .encode(),
            )
            .unwrap();
        let _ = channels.join_written.send(());
    }

    /// Boot one client and walk the staged pointer path to the Room board.
    pub(crate) fn boot_room_client(gateway: &DualGateway, name: &str) -> (usize, OnlineSession) {
        let (index, mut session) = gateway.boot_client(name);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        (index, session)
    }

    /// Boot one client and join the staged Waiting room by row click.
    pub(crate) fn boot_waiting_client(gateway: &DualGateway, name: &str) -> (usize, OnlineSession) {
        let (index, mut session) = boot_room_client(gateway, name);
        join_waiting_by_click(&mut session, gateway.join_signal(index));
        (index, session)
    }

    /// Paint until one condition holds; the predicate cannot mutate state.
    pub(crate) fn paint_until(session: &mut OnlineSession, ready: impl Fn(&OnlineSession) -> bool) {
        for _ in 0..crate::live_leg_support::MAX_SCREEN_PAINTS {
            paint(session);
            if ready(&*session) {
                return;
            }
        }
        panic!("two-client leg never staged the broadcast fields");
    }

    /// Paint until one read-only shell condition holds.
    pub(crate) fn paint_until_game(
        session: &mut OnlineSession,
        ready: impl Fn(&ScreenGame) -> bool,
    ) {
        for _ in 0..crate::live_leg_support::MAX_SCREEN_PAINTS {
            paint(session);
            let game: &ScreenGame = session.game_mut();
            if ready(game) {
                return;
            }
        }
        panic!("two-client leg never staged the shell fields");
    }

    /// Count one direction/opcode pair in one client's wire leg.
    pub(crate) fn count_records(log: &[WireRecord], direction: Direction, id: u16) -> usize {
        log.iter()
            .filter(|record| record.direction == direction && record.id == id)
            .count()
    }

    /// Find one direction/opcode pair in one client's wire leg.
    pub(crate) fn find_record(log: &[WireRecord], direction: Direction, id: u16) -> &WireRecord {
        log.iter()
            .find(|record| record.direction == direction && record.id == id)
            .unwrap_or_else(|| panic!("no {direction:?} {id} record in the wire leg"))
    }

    /// Native pixels that differ between two painted frames.
    pub(crate) fn changed_pixels(before: &[u32], after: &[u32]) -> usize {
        before
            .iter()
            .zip(after)
            .filter(|(was, now)| was != now)
            .count()
    }

    /// Absolute staged rect of one Waiting seat's DOWNLOADING sprite.
    pub(crate) fn waiting_badge_rect(session: &mut OnlineSession, seat: u8) -> Rect {
        let parent_id = format!("{SEAT_PARENT_PREFIX}{}", seat + 1);
        session
            .game_mut()
            .scene_placements(Screen::Waiting)
            .iter()
            .find(|placed| {
                placed.id == parent_id && placed.sprite.as_deref() == Some(DOWNLOAD_BADGE_SPRITE)
            })
            .map(|placed| placed.rect)
            .unwrap_or_else(|| panic!("no staged DOWNLOADING sprite for {parent_id}"))
    }

    /// Absolute staged rect of the Room chat list.
    pub(crate) fn room_chat_rect(session: &mut OnlineSession) -> Rect {
        session
            .game_mut()
            .scene_placements(Screen::Room)
            .iter()
            .find(|placed| placed.id == ROOM_CHAT_ID)
            .map(|placed| placed.rect)
            .unwrap_or_else(|| panic!("no staged Room chat list"))
    }

    /// Drive the real Room chat grammar: `/w Beta psst`, then Enter.
    pub(crate) fn send_room_whisper(session: &mut OnlineSession) {
        let mut keymap = Keymap::new();
        for (code, text) in whisper_keys() {
            let _ = route_raw_key(session, &mut keymap, *code, Some(text));
        }
        let _ = route_raw_key(session, &mut keymap, KeyCode::Enter, None);
    }

    fn whisper_keys() -> &'static [(KeyCode, &'static str)] {
        &[
            (KeyCode::Slash, "/"),
            (KeyCode::KeyW, "w"),
            (KeyCode::Space, " "),
            (KeyCode::KeyB, "b"),
            (KeyCode::KeyE, "e"),
            (KeyCode::KeyT, "t"),
            (KeyCode::KeyA, "a"),
            (KeyCode::Space, " "),
            (KeyCode::KeyP, "p"),
            (KeyCode::KeyS, "s"),
            (KeyCode::KeyS, "s"),
            (KeyCode::KeyT, "t"),
        ]
    }

    /// Every record in each leg must carry the one harness tag.
    pub(crate) fn assert_harness_tag(legs: &[Vec<WireRecord>], tag: &str) {
        for (index, log) in legs.iter().enumerate() {
            assert!(
                log.iter().all(|record| record.harness_tag == tag),
                "client {index} has records outside harness tag {tag}"
            );
        }
    }

    /// One native frame from the session paint path.
    pub(crate) fn paint_frame(session: &mut OnlineSession) -> Vec<u32> {
        let width = usize::try_from(NATIVE_WIDTH).unwrap();
        let height = usize::try_from(NATIVE_HEIGHT).unwrap();
        let mut buf = vec![0u32; width * height];
        session.paint(&mut o2jam_render::Frame {
            buf: &mut buf,
            w: width,
            h: height,
        });
        buf
    }

    /// Pixels in one absolute staged rect from an already painted frame.
    pub(crate) fn rect_pixels(frame: &[u32], rect: Rect) -> Vec<u32> {
        let width = usize::try_from(NATIVE_WIDTH).unwrap();
        let top = usize::try_from(rect.y).unwrap();
        let left = usize::try_from(rect.x).unwrap();
        let rows = usize::try_from(rect.h).unwrap();
        let columns = usize::try_from(rect.w).unwrap();
        (top..top + rows)
            .flat_map(|y| (left..left + columns).map(move |x| (y, x)))
            .map(|(y, x)| frame[y * width + x])
            .collect()
    }

    /// Per-pixel change mask for one staged rect against a rest frame.
    pub(crate) fn changed_mask(frame: &[u32], rest: &[u32], rect: Rect) -> Vec<bool> {
        rect_pixels(frame, rect)
            .iter()
            .zip(rest)
            .map(|(now, was)| now != was)
            .collect()
    }

    /// Chat history of one client's Room panel.
    pub(crate) fn room_chat(session: &mut OnlineSession) -> Vec<ChannelChatMessage> {
        session.game_mut().room_chat().to_vec()
    }
}

#[cfg(test)]
mod live_dual_client_leg_tests {
    use o2jam_net::frame::encode_frame;
    use o2jam_net::message::MemberStateChanged;
    use o2jam_net::{
        AcquireMusic, MemberMusicState, MusicState, ReceiveWhisper, RoomRemoved, RoomSlotAction,
        RoomSlotUpdate, SendWhisper, SyncMemberMusicStateEvent, WireMessage,
    };
    use o2jam_shell::screens::game::StartGateVerdict;
    use o2jam_shell::{GameLoop, MenuKey, Screen, ScreenGame};

    use super::harness::{
        assert_harness_tag, boot_room_client, boot_waiting_client, changed_mask, changed_pixels,
        count_records, find_record, paint_frame, paint_until, paint_until_game, room_chat,
        room_chat_rect, send_room_whisper, waiting_badge_rect, Direction, DualGateway,
        ACQUIRE_MUSIC_OPCODE, DISBAND_OPCODE, GUEST_MEMBER_ID, GUEST_NAME, LOADED_CONFIRM_OPCODE,
        MASTER_MEMBER_ID, MASTER_NAME, MEMBER_STATE_OPCODE, MUSIC_STATE_OPCODE, ROOM_NUMBER,
        SLOT_UPDATE_OPCODE, START_ANSWER_OPCODE, START_REQUEST_OPCODE, WHISPER_CONTENT,
        WHISPER_RECEIVE_OPCODE, WHISPER_SENDER, WHISPER_SEND_OPCODE, WHISPER_TARGET,
    };
    use crate::live_leg_support::{archives_present, joined_room, paint, staged_rect_pixels};

    const LOADING_HARNESS_TAG: &str = "dual-loading-4010-4011-4012";
    // Harness label only, not a field read from the 7.55 client.
    // An independent Memoryer PID and epoch stay OPEN.
    const HARNESS_RUN_ORDINAL: u64 = 1;

    /// Skip notice used by every Tier 3 leg in this file.
    fn skip_if_no_archives(guard: &str) -> bool {
        if archives_present() {
            return false;
        }
        println!("SKIP {guard}: missing install-root interface archive");
        true
    }

    /// OPEN DEVIATION: two-Rust-client fan-out harness against a scripted
    /// loopback `DualGateway` with harness tags, not a captured exe pair
    /// run. Exe 2007 handler `FUN_0055bc60` (VA `0x55bc60`, file `0x15bc60`,
    /// batch ev `ev_e0ead61b18c72cdaff51499e816978891952035f27ec7f698b90bbada0c681dd`)
    /// reads i32 slot index and when `<= DAT_0076fc98` resets that `0xb4`
    /// record via `FUN_00435010` (record reset `*rec=0` etc., ev
    /// `ev_5104cd6825aa77f9c85b493ff6e2565f5165bb9e3f0d27dc974fcf55a8fe876c`)
    /// and posts `(0x12, 0x7d7, idx, 0)` (row removal rule pinned; shell
    /// `remove_room` currently removes by `room.number` and wire slot
    /// index mapping shares the S3 `rewrite_room_row` index question).
    /// next evidence step: run two real 7.55 Wine clients in one channel
    /// under one room disband and capture the 2007 S2C broadcast plus
    /// both Room list frames, then compare each Rust client's frame to
    /// the exe frames instead of client-to-client only (#916). Archives
    /// absent -> skip cleanly.
    #[test]
    fn two_room_clients_drop_the_disbanded_row() {
        let guard = "two_room_clients_drop_the_disbanded_row";
        if skip_if_no_archives(guard) {
            return;
        }
        let gateway = DualGateway::spawn(joined_room(MASTER_MEMBER_ID, true));
        gateway.set_harness_tag(guard);
        let (alpha_index, mut alpha) = boot_room_client(&gateway, MASTER_NAME);
        let (beta_index, mut beta) = boot_room_client(&gateway, GUEST_NAME);

        let alpha_before = paint_frame(&mut alpha);
        let beta_before = paint_frame(&mut beta);
        assert!(alpha
            .game_mut()
            .listed_rooms()
            .iter()
            .any(|r| r.number == ROOM_NUMBER));
        assert!(beta
            .game_mut()
            .listed_rooms()
            .iter()
            .any(|r| r.number == ROOM_NUMBER));

        gateway.broadcast(&[RoomRemoved {
            number: ROOM_NUMBER,
        }
        .encode()]);
        let alpha_log = gateway.wire_log(alpha_index);
        let beta_log = gateway.wire_log(beta_index);
        assert_eq!(
            count_records(&alpha_log, Direction::ServerToClient, DISBAND_OPCODE),
            1
        );
        assert_eq!(
            count_records(&beta_log, Direction::ServerToClient, DISBAND_OPCODE),
            1,
            "both observer clients must log the disband broadcast"
        );

        let row_gone = |game: &ScreenGame| {
            game.listed_rooms()
                .iter()
                .all(|room| room.number != ROOM_NUMBER)
        };
        paint_until_game(&mut alpha, row_gone);
        paint_until_game(&mut beta, row_gone);
        assert!(changed_pixels(&alpha_before, &paint_frame(&mut alpha)) > 0);
        assert!(changed_pixels(&beta_before, &paint_frame(&mut beta)) > 0);
        assert_eq!(
            find_record(&alpha_log, Direction::ServerToClient, DISBAND_OPCODE).payload,
            ROOM_NUMBER.to_le_bytes()
        );
        assert_eq!(
            find_record(&beta_log, Direction::ServerToClient, DISBAND_OPCODE).payload,
            ROOM_NUMBER.to_le_bytes()
        );
        assert_harness_tag(&[alpha_log, beta_log], guard);
        gateway.finish(vec![alpha, beta]);
    }

    /// OPEN DEVIATION: two-Rust-client whisper fan-out on a fake server,
    /// with two OPEN shell stand-ins. Exe 2019 `FUN_0055c280` (VA `0x55c280`,
    /// file `0x15c280`, ev
    /// `ev_e0ead61b18c72cdaff51499e816978891952035f27ec7f698b90bbada0c681dd`)
    /// reads two strings; when `DAT_00768b6c != 0` it drops the frame unless
    /// sender matches a `0x10c`-stride friend record in `0x7795e8..ec`, then
    /// formats one single string `"[%12s] >> %s"` and posts via `0x479010`
    /// (`0x7e3` -> `0x48f090` ink `0xffff` per ev
    /// `ev_bc0481cf2e9bbac335ffabef07cf9fb348e53861214aa47136581d31953397cd`).
    /// Shell instead stages `row.sender` / `whisper_recipient` (local user
    /// name) and renders `[sender -> recipient] text` from a staged user
    /// sheet name lookup. next evidence step: pin the `0x10c` friend-record
    /// name field and `0x768b6c` filter source in REA and capture two exe
    /// clients receiving one 2019 from Memoryer (plus local `<<` sender
    /// row on sender side) to compare rendered frames (#916). Archives
    /// absent -> skip cleanly.
    #[test]
    fn one_whisper_reaches_both_room_chat_lists() {
        let guard = "one_whisper_reaches_both_room_chat_lists";
        if skip_if_no_archives(guard) {
            return;
        }
        let gateway = DualGateway::spawn(joined_room(MASTER_MEMBER_ID, true));
        gateway.set_harness_tag(guard);
        let (alpha_index, mut alpha) = boot_room_client(&gateway, MASTER_NAME);
        let (beta_index, mut beta) = boot_room_client(&gateway, GUEST_NAME);

        let alpha_list = room_chat_rect(&mut alpha);
        let beta_list = room_chat_rect(&mut beta);
        let alpha_rest = staged_rect_pixels(&mut alpha, alpha_list);
        let beta_rest = staged_rect_pixels(&mut beta, beta_list);
        send_room_whisper(&mut alpha);
        gateway.wait_for_request(alpha_index, WHISPER_SEND_OPCODE);
        let alpha_sent_log = gateway.wire_log(alpha_index);
        let sent = find_record(
            &alpha_sent_log,
            Direction::ClientToServer,
            WHISPER_SEND_OPCODE,
        );
        let whisper = SendWhisper::decode_body(&sent.payload).unwrap();
        assert_eq!(whisper.recipient, WHISPER_TARGET);
        assert_eq!(whisper.content, WHISPER_CONTENT);
        gateway.broadcast(&[ReceiveWhisper {
            sender: WHISPER_SENDER.to_owned(),
            content: WHISPER_CONTENT.to_owned(),
        }
        .encode()]);
        let alpha_log = gateway.wire_log(alpha_index);
        let beta_log = gateway.wire_log(beta_index);
        assert_eq!(
            count_records(
                &alpha_log,
                Direction::ServerToClient,
                WHISPER_RECEIVE_OPCODE
            ),
            1
        );
        assert_eq!(
            count_records(&beta_log, Direction::ServerToClient, WHISPER_RECEIVE_OPCODE),
            1,
            "the whisper must reach both painted clients"
        );

        // Room entry posted the four hint lines first (`FUN_0048e990`
        // clears the list, then posts the literals as opcode-0 system
        // rows, REA `ev_1f0f19b79c0efb1fd51ce28601f5d4b8bb980ef02732b8b7ba175ed33b83b704`),
        // so wait for the whisper row by content below the hints.
        let whisper_staged = |game: &ScreenGame| {
            game.room_chat().iter().any(|row| {
                !row.system_line && row.sender == WHISPER_SENDER && row.text == WHISPER_CONTENT
            })
        };
        paint_until_game(&mut alpha, whisper_staged);
        paint_until_game(&mut beta, whisper_staged);
        let find_whisper = |rows: &[o2jam_shell::screens::paint::ChannelChatMessage]| {
            rows.iter()
                .find(|row| {
                    !row.system_line && row.sender == WHISPER_SENDER && row.text == WHISPER_CONTENT
                })
                .expect("the whisper row is staged below the entry hints")
                .clone()
        };
        let alpha_rows = room_chat(&mut alpha);
        let beta_rows = room_chat(&mut beta);
        assert!(
            alpha_rows[..4].iter().all(|row| row.system_line)
                && beta_rows[..4].iter().all(|row| row.system_line),
            "both lists open with the four entry hints"
        );
        let alpha_row = find_whisper(&alpha_rows);
        let beta_row = find_whisper(&beta_rows);
        assert_eq!(alpha_row.sender, WHISPER_SENDER);
        assert_eq!(beta_row.sender, WHISPER_SENDER);
        let expected_line = format!("[{:>12}] >> {WHISPER_CONTENT}", WHISPER_SENDER);
        assert!(alpha_row.whisper && beta_row.whisper);
        assert_eq!(
            o2jam_shell::screens::paint::channel_chat_row_text(&alpha_row),
            expected_line,
            "2019 formats the wire sender and content as [%12s] >> %s"
        );
        assert_eq!(
            o2jam_shell::screens::paint::channel_chat_row_text(&beta_row),
            expected_line,
            "both clients render the same sender/content line"
        );
        assert!(changed_pixels(&alpha_rest, &staged_rect_pixels(&mut alpha, alpha_list)) > 0);
        assert!(changed_pixels(&beta_rest, &staged_rect_pixels(&mut beta, beta_list)) > 0);
        assert_harness_tag(&[alpha_log, beta_log], guard);
        gateway.finish(vec![alpha, beta]);
    }

    /// OPEN DEVIATION: two Rust clients' frames are compared only to each
    /// other under a scripted gateway, with shell start-gate aggregation.
    /// Exe 4026 `0x560960` writes `playing_state` `+0x2130` and `music_state`
    /// `+0x217c` via `0x541670`/`0x541480` (ev
    /// `ev_2ac3fb46ce3b05bad6773f3df532c66ac242291f2e46c12d5f28faae9821cf97`),
    /// and 4039 (`0x559a10` -> `(0x12,0xfc7,pct,member)`) stores percentage
    /// on control `+0xa4` in `0x4b6620` while 4037 (`0x559990`) writes
    /// `+0x217c` only — 4037 clearing 4039 badge state is a shell mirror
    /// rule, not an exe write (`ev_21d3e5f81e750beafd1ed84e28012dec70873d7d528e890736c5956accc58150`
    /// and `ev_5c9decc1bf56e8bef36b8bb88526af86c5d908936d31896b5012fc9ff3c8beaf`).
    /// next evidence step: capture exe master and guest Waiting screens on
    /// a real server during 4026/4035/4037/4039 sequences (A/B badge crops
    /// and START gate) and pin the exe START-gate reader before treating
    /// Rust-vs-Rust mask equality as parity (#916). Archives absent -> skip.
    #[test]
    fn master_and_guest_agree_on_badge_and_start_gate() {
        let guard = "master_and_guest_agree_on_badge_and_start_gate";
        if skip_if_no_archives(guard) {
            return;
        }
        let gateway = DualGateway::spawn_with_rooms(vec![
            joined_room(MASTER_MEMBER_ID, true),
            joined_room(GUEST_MEMBER_ID, true),
        ]);
        gateway.set_harness_tag(guard);
        let (master_index, mut master) = boot_waiting_client(&gateway, MASTER_NAME);
        let (guest_index, mut guest) = boot_waiting_client(&gateway, GUEST_NAME);

        let master_own_rect = waiting_badge_rect(&mut master, MASTER_MEMBER_ID);
        let guest_own_rect = waiting_badge_rect(&mut guest, GUEST_MEMBER_ID);
        let master_peer_state = MemberStateChanged {
            member_id: MASTER_MEMBER_ID,
            playing_state: 0,
            music_state: MusicState::Downloading.code(),
        };
        let guest_peer_music = SyncMemberMusicStateEvent {
            member_id: GUEST_MEMBER_ID,
            state: MusicState::Downloading,
        };
        let slot = RoomSlotUpdate {
            index: GUEST_MEMBER_ID,
            action_code: RoomSlotAction::SlotUnlocked as u8,
        };
        gateway.broadcast(&[
            master_peer_state.encode(),
            guest_peer_music.encode(),
            slot.encode(),
        ]);

        for (index, log) in [
            gateway.wire_log(master_index),
            gateway.wire_log(guest_index),
        ]
        .iter()
        .enumerate()
        {
            let sequence: Vec<u16> = log
                .iter()
                .filter(|record| record.direction == Direction::ServerToClient)
                .filter(|record| {
                    [MEMBER_STATE_OPCODE, MUSIC_STATE_OPCODE, SLOT_UPDATE_OPCODE]
                        .contains(&record.id)
                })
                .map(|record| record.id)
                .collect();
            assert_eq!(
                sequence,
                vec![MEMBER_STATE_OPCODE, MUSIC_STATE_OPCODE, SLOT_UPDATE_OPCODE],
                "client {index} missed the wire sequence"
            );
        }

        paint_until_game(&mut master, |game| {
            game.member_music_state(GUEST_MEMBER_ID) == Some(MusicState::Downloading.code())
        });
        paint_until_game(&mut guest, |game| {
            game.member_music_state(MASTER_MEMBER_ID) == Some(MusicState::Downloading.code())
        });
        assert_eq!(
            master.slot_action(GUEST_MEMBER_ID),
            Some(RoomSlotAction::SlotUnlocked)
        );
        assert_eq!(
            guest.slot_action(GUEST_MEMBER_ID),
            Some(RoomSlotAction::SlotUnlocked)
        );

        // Rest frames are taken after the wire states stage, before the 4035 arm.
        let master_own_rest = staged_rect_pixels(&mut master, master_own_rect);
        let guest_master_rest = staged_rect_pixels(&mut guest, master_own_rect);
        let guest_own_rest = staged_rect_pixels(&mut guest, guest_own_rect);

        let downloading = AcquireMusic {
            members: vec![MemberMusicState {
                member_id: GUEST_MEMBER_ID,
                state: MusicState::Downloading,
            }],
        };
        gateway.broadcast(&[downloading.encode()]);
        // Paint both clients so each consumes the guest-targeted 4035.
        paint(&mut master);
        paint(&mut guest);
        assert!(
            !master.game_mut().local_download_badge_armed(),
            "a guest-targeted 4035 must not arm the master seat"
        );
        assert!(
            guest.game_mut().local_download_badge_armed(),
            "a guest-targeted 4035 must arm the guest seat"
        );

        for (index, log) in [
            gateway.wire_log(master_index),
            gateway.wire_log(guest_index),
        ]
        .iter()
        .enumerate()
        {
            assert_eq!(
                count_records(log, Direction::ServerToClient, ACQUIRE_MUSIC_OPCODE),
                1,
                "client {index} must receive the guest-only 4035 paint arm"
            );
        }

        assert_eq!(
            staged_rect_pixels(&mut master, master_own_rect),
            master_own_rest
        );
        assert_ne!(
            staged_rect_pixels(&mut guest, guest_own_rect),
            guest_own_rest
        );
        // Two Rust frames agree on the master seat's change mask. Raw pixels
        // differ by role, and comparison to the exe A/B crop stays OPEN.
        assert_eq!(
            changed_mask(&paint_frame(&mut master), &master_own_rest, master_own_rect),
            changed_mask(
                &paint_frame(&mut guest),
                &guest_master_rest,
                master_own_rect
            ),
            "the two Rust frames must agree before the verdict"
        );
        for session in [&mut master, &mut guest] {
            assert_eq!(
                session.game_mut().start_gate_verdict(),
                StartGateVerdict::MusicDownloading
            );
        }

        let ready = AcquireMusic {
            members: vec![
                MemberMusicState {
                    member_id: MASTER_MEMBER_ID,
                    state: MusicState::Ready,
                },
                MemberMusicState {
                    member_id: GUEST_MEMBER_ID,
                    state: MusicState::Ready,
                },
            ],
        };
        let ready_peer_state = MemberStateChanged {
            member_id: GUEST_MEMBER_ID,
            playing_state: 0,
            music_state: MusicState::Ready.code(),
        };
        let ready_peer_music = SyncMemberMusicStateEvent {
            member_id: MASTER_MEMBER_ID,
            state: MusicState::Ready,
        };
        gateway.broadcast(&[
            ready.encode(),
            ready_peer_state.encode(),
            ready_peer_music.encode(),
        ]);
        let cleared = |game: &ScreenGame| {
            !game.local_download_badge_armed()
                && game.start_gate_verdict() == StartGateVerdict::Startable
        };
        paint_until_game(&mut master, cleared);
        paint_until_game(&mut guest, cleared);
        assert_eq!(
            staged_rect_pixels(&mut guest, guest_own_rect),
            guest_own_rest
        );
        assert_eq!(
            staged_rect_pixels(&mut master, master_own_rect),
            master_own_rest
        );
        assert_harness_tag(
            &[
                gateway.wire_log(master_index),
                gateway.wire_log(guest_index),
            ],
            guard,
        );
        gateway.finish(vec![master, guest]);
    }

    /// OPEN DEVIATION: two-Rust-client Loading fan-out against a scripted
    /// fake server with an empty-body 4011 and harness-only labels
    /// (`HARNESS_RUN_ORDINAL`, `harness_tag`). Exe 4011 `FUN_0055f630`
    /// reads an i32 result and on result 0 reads a 4-byte seed, compares
    /// settings word `0x768570` against the room key/speed setting and
    /// posts `0x64dac0` (`0xffe` code) on mismatch, switching UI state 10
    /// only on match (`0x55f630` in batch ev
    /// `ev_f9bcbf8a601ef09b20bfa888c8380a5e19103c14ae430faca6738180c808edc3`);
    /// empty 4011 acceptance is a shell rig stand-in (`#355` in
    /// `OnlineSession::apply_start_game_answer`), and `4012` logging here
    /// comes from local Confirm/menu_key in Loading. next evidence step:
    /// capture a real Memoryer 4011 body and C2S 4012 frames on two exe
    /// clients (with independent server PID/epoch) and verify 4011 body
    /// width, settings-word match gate and 4012 send trigger/body (#916).
    /// Archives absent -> skip cleanly.
    #[test]
    fn both_clients_reach_loading_and_log_4012() {
        let guard = "both_clients_reach_loading_and_log_4012";
        if skip_if_no_archives(guard) {
            return;
        }
        let gateway = DualGateway::spawn_with_rooms(vec![
            joined_room(MASTER_MEMBER_ID, true),
            joined_room(GUEST_MEMBER_ID, true),
        ]);
        gateway.set_harness_tag(LOADING_HARNESS_TAG);
        println!(
            "[{LOADING_HARNESS_TAG}] harness_process_id={} harness_run_ordinal={HARNESS_RUN_ORDINAL} live leg",
            DualGateway::harness_process_id()
        );
        let (master_index, mut master) = boot_waiting_client(&gateway, MASTER_NAME);
        let (guest_index, mut guest) = boot_waiting_client(&gateway, GUEST_NAME);

        master.menu_key(MenuKey::Confirm, true);
        gateway.wait_for_request(master_index, START_REQUEST_OPCODE);
        gateway.broadcast(&[encode_frame(START_ANSWER_OPCODE, &[])]);
        assert_eq!(
            count_records(
                &gateway.wire_log(master_index),
                Direction::ServerToClient,
                START_ANSWER_OPCODE
            ),
            1
        );
        assert_eq!(
            count_records(
                &gateway.wire_log(guest_index),
                Direction::ServerToClient,
                START_ANSWER_OPCODE
            ),
            1
        );
        paint_until(&mut master, |session| session.screen() == Screen::Loading);
        paint_until(&mut guest, |session| session.screen() == Screen::Loading);

        master.menu_key(MenuKey::Confirm, true);
        gateway.wait_for_logged_request(master_index, LOADED_CONFIRM_OPCODE);
        gateway.paint_until_logged_request(&mut guest, guest_index, LOADED_CONFIRM_OPCODE);
        let master_log = gateway.wire_log(master_index);
        let guest_log = gateway.wire_log(guest_index);
        for (index, log) in [&master_log, &guest_log].iter().enumerate() {
            assert_eq!(
                count_records(log, Direction::ClientToServer, LOADED_CONFIRM_OPCODE),
                1,
                "client {index} must log its own 4012"
            );
        }
        assert_harness_tag(&[master_log, guest_log], LOADING_HARNESS_TAG);
        println!(
            "[{LOADING_HARNESS_TAG}] harness_process_id={} harness_run_ordinal={HARNESS_RUN_ORDINAL} live 4012={}/{}",
            DualGateway::harness_process_id(),
            count_records(&gateway.wire_log(master_index), Direction::ClientToServer, LOADED_CONFIRM_OPCODE),
            count_records(&gateway.wire_log(guest_index), Direction::ClientToServer, LOADED_CONFIRM_OPCODE),
        );
        gateway.finish(vec![master, guest]);
    }
}
