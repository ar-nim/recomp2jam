//! Tier 3 live legs and the build guard for the native web surfaces
//! (spec #750). Boot/gateway/paint helpers come from
//! `crate::live_leg_support` (#926); every leg skips cleanly when the
//! installed archives are absent (CI has no game data, #0a3ba).

#[cfg(test)]
mod live_web_native_leg_tests {
    use crate::live_leg_support::*;
    use crate::session::OnlineSession;

    use std::collections::HashMap;

    use o2jam_audio::NullBackend;
    use o2jam_net::frame::encode_frame;
    use o2jam_net::rooms::{MusicPlayRankingAnswer, RankDelta, RankEntry, SendMainRoomMessage};
    use o2jam_net::testing::{fake_gateway, read_frame};
    use o2jam_net::{JoinRoomResponse, JoinedRoom, Request, WireMessage};
    use o2jam_render::{Frame, NATIVE_HEIGHT, NATIVE_WIDTH};
    use o2jam_shell::screens::game::LobbyChat;
    use o2jam_shell::screens::messenger::{
        coupon_host_arm, jamcard_host_arm, result_event_page, CouponHostArm, CouponKind,
        CouponReportBack, CouponSubmit, JamcardHostArm, NativeEventPage, WebSheet, WebSheetHost,
        CASH_BILL_UI_EVENT, COUPON_FORM_RECT, COUPON_HOST_STATE_WORD, COUPON_PAGE_SELECTOR,
        COUPON_UI_EVENT, EXE_SCENE_ROOM, JAMCARD_CHECK_RECT, JAMCARD_PAGE_SELECTOR,
        NATIVE_EVENT_NOTICE_RECT, NATIVE_EVENT_NOTICE_TONE, PLAYING_QA_UI_EVENT,
        WM_APP_HIDE_WEB_SHEETS,
    };
    use o2jam_shell::screens::side::{
        music_shop_action_at, music_shop_top100_rects, MusicShopAction, MusicShopFace, SideScreen,
        MSHOP_CART_BUY_CODE, MSHOP_EX_FIRST_CODE, MSHOP_GENRE_FILTER_FIRST_CODE,
        MSHOP_TAB_DELETE_CODE, ROOM_MUSICSHOP_BUTTON_CODE,
    };
    use o2jam_shell::{GameLoop, InputSnapshot, MenuKey, Screen};
    use std::io::Write;
    use std::sync::mpsc;

    /// One synthetic one-song catalog in the 7.55 `OJNList.dat` shape.
    fn purchase_catalog_blob() -> Vec<u8> {
        let mut record = vec![0u8; 300];
        record[0..4].copy_from_slice(&757u32.to_le_bytes());
        record[4..7].copy_from_slice(b"ojn");
        record[16..20].copy_from_slice(&124f32.to_le_bytes());
        record[108..113].copy_from_slice(b"First");
        record[172..176].copy_from_slice(b"Band");
        record[236..247].copy_from_slice(b"o2ma757.ojm");
        let mut blob = 1u32.to_le_bytes().to_vec();
        blob.extend_from_slice(&record);
        blob
    }

    /// The scripted 5011 verdict: a pinned success-family song or the
    /// scripted four-byte refusal from #405. The real failure body
    /// stays OPEN as `E-W-5011`.
    fn purchase_answer(failure: bool) -> Vec<u8> {
        if failure {
            return encode_frame(5011, &[0x01, 0x00, 0x00, 0x00]);
        }
        use o2jam_net::shop::{MusicEntry, SyncMusicPurchaseResponse};
        SyncMusicPurchaseResponse {
            gem: 1000,
            point: 250,
            o2_cash: 5000,
            music_cash: 120,
            item_cash: 340,
            cash_point: 56,
            music_list: vec![MusicEntry {
                music_id: 757,
                day: 14,
                month: 3,
                year: 25,
                hour: 18,
                minute: 45,
            }],
            gift_boxes_raw: Vec::new(),
            free_pass_extension_days: 7,
        }
        .encode()
    }

    /// Boot gateway that answers the pinned 5015 with 5016 and the
    /// synthesized 5010 with one scripted 5011 verdict. Everything is
    /// recorded, so the leg sees the real wire order.
    fn spawn_purchase_gateway(
        joined: JoinedRoom,
        failure: bool,
        inject_read_timeout: bool,
    ) -> LiveLegGateway {
        let (reported, reports) = mpsc::channel();
        let (join_written_tx, join_answer_written) = mpsc::channel();
        let (port, server) = fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            stream
                .write_all(
                    &o2jam_net::AuthResponse {
                        result_code: 0,
                        tail: Vec::new(),
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelList.id());
            stream
                .write_all(
                    &o2jam_net::ChannelList {
                        channels: vec![channel_row()],
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::ChannelLogin.id());
            stream
                .write_all(
                    &o2jam_net::ChannelLoginResponse {
                        result_code: 0,
                        restricted: Some(false),
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelInfo.id());
            stream
                .write_all(
                    &o2jam_net::RoomList {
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
                    join_written_tx.send(()).unwrap();
                }
                if frame.id == 5015 {
                    stream.write_all(&encode_frame(5016, &[])).unwrap();
                }
                if frame.id == 5010 {
                    stream.write_all(&purchase_answer(failure)).unwrap();
                    if inject_read_timeout {
                        inject_next_gateway_read_timeout();
                    }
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

    /// Boot-only gateway for the selector arm. The shared boot helper
    /// records frames only after `GetChannelInfo`, so this one signals
    /// that answer on the join channel. The Tier 2 guard then drains
    /// boot frames before staging the selector and can prove that the
    /// HTTP event page adds no gateway frame.
    fn spawn_armed_selector_gateway() -> LiveLegGateway {
        let (reported, reports) = mpsc::channel();
        let (boot_written_tx, boot_written) = mpsc::channel();
        let (port, server) = fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            stream
                .write_all(
                    &o2jam_net::AuthResponse {
                        result_code: 0,
                        tail: Vec::new(),
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelList.id());
            stream
                .write_all(
                    &o2jam_net::ChannelList {
                        channels: vec![channel_row()],
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::ChannelLogin.id());
            stream
                .write_all(
                    &o2jam_net::ChannelLoginResponse {
                        result_code: 0,
                        restricted: Some(false),
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelInfo.id());
            stream
                .write_all(
                    &o2jam_net::RoomList {
                        rooms: vec![room_row()],
                    }
                    .encode(),
                )
                .unwrap();
            boot_written_tx.send(()).unwrap();
            while let Some(frame) = read_frame_until_eof(&mut stream) {
                reported.send(frame).unwrap();
            }
        });
        LiveLegGateway {
            port,
            reports,
            join_answer_written: boot_written,
            server,
        }
    }

    /// One point in a staged Music Shop control that the shell's own
    /// hit-test resolves to the expected action. Bound rects overlap,
    /// so a control centre is not enough (#886 live-leg precedent).
    fn staged_action_point(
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
                let width = i32::try_from(rect.w).unwrap_or(0);
                let height = i32::try_from(rect.h).unwrap_or(0);
                (rect.y..rect.y + height)
                    .flat_map(move |y| (rect.x..rect.x + width).map(move |x| (x, y)))
            })
            .find(|(x, y)| music_shop_action_at(&placements, *x, *y).is_some_and(&expected))
            .unwrap_or_else(|| panic!("no staged point for {code:#x}"))
    }

    /// Boot -> Room -> Music Shop -> one cart buy. The row buy's price
    /// rect is tiled differently in this `.bnd`, so the bag entry is
    /// staged at the same seam the #886 live leg uses; every wire
    /// frame and verdict below rides the real gateway path.
    fn boot_to_cart_buy(gateway: &LiveLegGateway) -> OnlineSession {
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let (x, y) = staged_code_centre(&mut session, Screen::Room, ROOM_MUSICSHOP_BUTTON_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        paint(&mut session);
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::MusicShop),
            "the staged Room tab must mount the Music Shop"
        );

        let blob = purchase_catalog_blob();
        let catalog = o2jam_file::parse_ojn_list(&blob).unwrap();
        session.game_mut().set_song_catalog(&catalog);
        session
            .game_mut()
            .stage_music_shop_prices(&[o2jam_file::OjnMidParamEntry {
                song_id: 757,
                param_a: 0,
                param_b: 40,
                anchor: o2jam_file::OJN_MID_TABLE3_ANCHOR,
            }]);
        session
            .game_mut()
            .set_myroom_character(o2jam_net::CharacterInfo {
                gem: 500,
                o2_cash: 500,
                music_cash: 500,
                item_cash: 500,
                ..o2jam_net::CharacterInfo::default()
            });

        let (x, y) = staged_action_point(&mut session, MSHOP_GENRE_FILTER_FIRST_CODE + 4, |a| {
            matches!(a, MusicShopAction::Genre(_))
        });
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        paint(&mut session);
        let (x, y) = staged_action_point(&mut session, MSHOP_EX_FIRST_CODE, |a| {
            matches!(a, MusicShopAction::SelectRow(_))
        });
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        paint(&mut session);
        session.game_mut().music_shop_bag_push(757, true);
        let (x, y) = staged_action_point(&mut session, MSHOP_CART_BUY_CODE, |a| {
            a == MusicShopAction::CartBuy
        });
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        session
    }

    /// Paint until the scripted verdict reaches the shell. Feedback is
    /// sampled after every frame so the 5016/5011 order is observable.
    fn settle_purchase(session: &mut OnlineSession, failure: bool) -> Vec<(bool, bool)> {
        let mut feedback = Vec::new();
        for _ in 0..12 {
            paint(session);
            feedback.push((
                session.game_mut().start_payment_answer_notice(),
                session.game_mut().billing_failure_notice_open(),
            ));
            let verdict_landed = if failure {
                session.game_mut().billing_failure_notice_open()
            } else {
                !session.game_mut().music_download().requests().is_empty()
            };
            if verdict_landed {
                break;
            }
        }
        feedback
    }

    /// Package names that embed or drive a browser engine. The 7.55
    /// pages are gone; none may enter the Rust client's dependency
    /// graph (#1137). Exact package names only, never substrings.
    fn browser_engine_names() -> [&'static str; 13] {
        [
            "webkit",
            "webkit2gtk",
            "webkit2gtk-sys",
            "webview",
            "webview2",
            "webview2-com",
            "wry",
            "tao",
            "cef",
            "cef-sys",
            "electron",
            "gecko",
            "mozjs",
        ]
    }

    /// First locked package that would bring in a browser engine.
    fn locked_browser_engine(lock: &str) -> Option<&'static str> {
        let names = browser_engine_names();
        lock.lines()
            .filter_map(|line| line.strip_prefix("name = "))
            .filter_map(|line| line.trim_matches('"').split_whitespace().next())
            .find_map(|package| names.into_iter().find(|engine| *engine == package))
    }

    /// OPEN DEVIATION: #1137 project policy and native-host model check,
    /// not an exe code rule. It pins that no browser engine package
    /// appears in `Cargo.lock` and that `WebSheetHost` stores only
    /// handle/visibility words. The exe embeds IE `WebCtrl32` browser
    /// hosts through `FUN_0057dac0` and drives them from the window hub
    /// `FUN_005a5190` (`0x232`/`0x231` arms) and host closer `0x5a8ba0`.
    /// Evidence: ev_7139c945f523bbd1a2933ac5b4eae1772322fcb082de4b22053dedb8f1e07369,
    /// ev_1ff92862c9bb3137e1e7822d2bf138bcd81e877897a3e4ad253ffca0b8d7db0d.
    /// next evidence step: keep the #1137 dependency-graph policy check
    /// and re-audit against the exe browser-host model under #916 (#1137)
    /// if any native web host lands.
    #[test]
    fn no_browser_engine_dependency_or_rendered_page_in_the_client() {
        let lock_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock");
        let lock =
            std::fs::read_to_string(lock_path).expect("the workspace lock file is committed");
        assert_eq!(
            locked_browser_engine(&lock),
            None,
            "a browser engine must stay out of the client dependency graph"
        );

        let mut host = WebSheetHost::new();
        let transition = host.open(WebSheet::CashBill, EXE_SCENE_ROOM, 11);
        assert!(transition.visible && transition.focused);
        assert_eq!(host.active_sheet(), Some(WebSheet::CashBill));
    }

    /// OPEN DEVIATION: the wire order `[5015, 5010]` and song 757 landing
    /// in the download queue have exe statics behind them — `FUN_00499760`
    /// posts `0x1397` (5015) on an approved buy, `FUN_004a4df0` case
    /// `0x1392` is the bare 5010 send, and the 5011 (`0x1393`) receive
    /// parser `FUN_00560d70` posts `(0x12, 0x1393, 0, flag)` handled by
    /// `FUN_004f40d0` — but this guard also asserts the shell's
    /// `start_payment_answer_notice` flag, which is an art-only stand-in
    /// for the bare 5016 UI event whose exe consumer is OPEN, and stages
    /// an invented one-row catalog blob, invented wallet numbers, and a
    /// staged row-badge pixel delta (`before != after`).
    /// Evidence: ev_233402a81250dd6a9bc6656ba50bc979cc4430ecf18d584c88759a20c27903b3,
    /// ev_6b6581e4a9b933a641b6e3f8bdec70a776241695cd762cf6d849cbe2bf8a66da,
    /// ev_066d8a577deb7ce958770a7a1ed28948f199226445e8932e217c59d55b919dcf.
    /// next evidence step: pin the exe consumer of UI event `(0x12, 5016,
    /// 0, 0)` and the 5011 owned-badge row painter, then assert a live
    /// 5011 state-sync body fold without stand-in notice flags under
    /// #916 (#1128).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier_3_native_music_purchase_from_boot_folds_the_5011_success_body() {
        if !archives_present() {
            println!("SKIP tier_3_native_music_purchase_from_boot_folds_the_5011_success_body: missing install-root interface archive");
            return;
        }
        let gateway = spawn_purchase_gateway(joined_room(0, true), false, false);
        let mut session = boot_to_cart_buy(&gateway);
        let row_rect = session
            .game_mut()
            .staged_side_control_rect(MSHOP_EX_FIRST_CODE)
            .expect("the staged row rect owns the owned badge");
        let before = staged_rect_pixels(&mut session, row_rect);
        let feedback = settle_purchase(&mut session, false);
        let after = staged_rect_pixels(&mut session, row_rect);
        let sent: Vec<u16> = observed(&gateway.reports)
            .into_iter()
            .map(|(id, _)| id)
            .filter(|id| *id == 5015 || *id == 5010)
            .collect();
        let queued: Vec<u16> = session
            .game_mut()
            .music_download()
            .requests()
            .iter()
            .map(|request| request.song_id)
            .collect();
        finish(session, gateway.server);

        assert_eq!(
            sent,
            vec![5015, 5010],
            "boot must send 5015 then 5010: {sent:?}"
        );
        assert_eq!(
            queued,
            vec![757],
            "the bought song must join the transfer queue"
        );
        assert!(
            feedback.iter().any(|(start, _)| *start),
            "the pinned 5016 notice must appear before the verdict"
        );
        assert_ne!(before, after, "the owned badge must re-ink the staged row");
    }

    /// OPEN DEVIATION: the four-byte `5011` body `[1, 0, 0, 0]` is a
    /// scripted-gateway failure fixture whose word stays opaque — the
    /// genuine 7.55 server failure body is OPEN (`E-W-5011`) — and the
    /// asserted `BILLING_FAILURE_NOTICE_RECT` origin pixel
    /// `0x0067BAF0` (`pack_xrgb(0x67, 0xBA, 0xF0)`) is the shell's
    /// stand-in notice band tone, not an exe-pinned notice rect/color.
    /// Only the `5015` then `5010` send order and 5016-before-5011 order
    /// are exe-backed (`0x1397` post, bare `0x1392` send, and `FUN_00560d70`
    /// `0x1393` post to `FUN_004f40d0`, which branches on `param_4`).
    /// Evidence: ev_066d8a577deb7ce958770a7a1ed28948f199226445e8932e217c59d55b919dcf,
    /// ev_6b6581e4a9b933a641b6e3f8bdec70a776241695cd762cf6d849cbe2bf8a66da,
    /// ev_233402a81250dd6a9bc6656ba50bc979cc4430ecf18d584c88759a20c27903b3.
    /// next evidence step: capture a genuine insufficient-funds 5011
    /// body on Memoryer and pin the exe failure notice rect and caption
    /// color under #916 (#405 / E-W-5011).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier_3_native_music_purchase_from_boot_inks_the_5011_refusal_notice() {
        if !archives_present() {
            println!("SKIP tier_3_native_music_purchase_from_boot_inks_the_5011_refusal_notice: missing install-root interface archive");
            return;
        }
        let gateway = spawn_purchase_gateway(joined_room(0, true), true, false);
        let mut session = boot_to_cart_buy(&gateway);
        let feedback = settle_purchase(&mut session, true);
        let frame = paint_frame(&mut session);
        let band = o2jam_shell::screens::paint::BILLING_FAILURE_NOTICE_RECT;
        let pixel = band.y as usize * 800 + band.x as usize;
        let painted = frame[pixel];
        let sent: Vec<u16> = observed(&gateway.reports)
            .into_iter()
            .map(|(id, _)| id)
            .filter(|id| *id == 5015 || *id == 5010)
            .collect();
        let cart = session.game_mut().music_shop_cart().to_vec();
        finish(session, gateway.server);

        assert_eq!(
            sent,
            vec![5015, 5010],
            "boot must send 5015 then 5010: {sent:?}"
        );
        assert_eq!(painted, o2jam_render::pack_xrgb(0x67, 0xBA, 0xF0));
        assert_eq!(cart, vec![757], "the refused buy keeps the cart");
        let start_at = feedback
            .iter()
            .position(|(start, _)| *start)
            .expect("5016 notice");
        let verdict_at = feedback
            .iter()
            .position(|(_, fail)| *fail)
            .expect("5011 notice");
        assert!(
            start_at < verdict_at,
            "5016 must ink before 5011: {feedback:?}"
        );
    }

    /// Exe statics: the IE sink `FUN_0057f770` on event `0x9095` reads DOM
    /// property `SelectedUserNickName` (via `FUN_00580600`) and posts
    /// `FUN_00478d50(0x12, 0x1bbe, name, 0)`. In Room, `FUN_00490950`'s
    /// `0x1bbe` arm runs `FUN_00490750`, which stores the nickname into
    /// the `0x768590` whisper compose struct (`FUN_00408940`), opens the
    /// whisper compose (`FUN_00457bc0`) and sets chat mode `+0x78 = 3`
    /// via `FUN_00492940(3)`. The Room chat key handler `FUN_0048f3a0`
    /// reads `+0x78` through `FUN_00492960`: when mode is `3` it reads
    /// the target from `0x768590` via `FUN_00457600`, suppresses only a
    /// self-whisper (`0x77cd05`), and otherwise posts parent message
    /// `(0x7e1, 0)` (C2S 2017) while leaving mode `+0x78` set. The shell
    /// `room_whisper_target` slot models that mode-3 target.
    /// Evidence: ev_74f4e48979fa1a748af300f6fca924513be4d57e76a38d5110ee6f653c2a6ab2,
    /// ev_9e0a9b4157aba38254199e437245fe36cd619aeac1992c8cccc55f5378651b82,
    /// ev_f3437c218c2adf9694757fecd890865c5524c6450a5d2d80fe65fdbc8a2fd970.
    /// Archives absent -> skip cleanly (CI has no game data).
    /// Live chain: main.rs::run_play -> connect::connect_and_login_with_transport
    /// -> assemble_online_session -> stage_web_whisper_target ->
    /// set_lobby_input -> menu_key(Confirm) -> flush_room_chat_action ->
    /// lobby_slash_command -> C2S 2017 SendWhisper.
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn live_web_nickname_report_back_sends_the_2017_chat_frame() {
        if !archives_present() {
            println!("SKIP live_web_nickname_report_back_sends_the_2017_chat_frame: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);

        let edit_rect = session
            .game_mut()
            .scene_placements(Screen::Room)
            .iter()
            .find(|placed| placed.id == "IDC_EDIT_SROOM_CHAT")
            .unwrap_or_else(|| panic!("no staged Room chat edit rect"))
            .rect;
        let rest = staged_rect_pixels(&mut session, edit_rect);
        assert!(session.game_mut().stage_web_whisper_target("WebPeer"));
        session
            .game_mut()
            .set_lobby_input(LobbyChat::Room, "hello from page");
        let typed = staged_rect_pixels(&mut session, edit_rect);
        session.menu_key(MenuKey::Confirm, true);
        let body = wait_for_opcode(&gateway.reports, 2017);
        let whisper = o2jam_net::rooms::SendWhisper::decode_body(&body).unwrap();
        let target = session.game_mut().web_whisper_target().map(str::to_owned);
        finish(session, gateway.server);

        assert_eq!(whisper.recipient, "WebPeer");
        assert_eq!(whisper.content, "hello from page");
        assert_eq!(target.as_deref(), Some("WebPeer"));
        assert_ne!(
            rest, typed,
            "the staged whisper draft must ink the chat rect"
        );
    }

    /// One synthetic catalog with the id the cart report-back names.
    fn catalog_blob_for(song_id: u32) -> Vec<u8> {
        let mut blob = purchase_catalog_blob();
        blob[4..8].copy_from_slice(&song_id.to_le_bytes());
        blob
    }

    /// Exe statics: `FUN_005816e0` (VA `0x5816e0` / file `0x1816e0`) reads
    /// DOM properties `mid` (`0x64e080`) and `mflag` (`0x64e084`), stores
    /// `(short)_atol(mid)` little-endian at byte 0 and the first byte of
    /// `mflag` at byte 2. IE sink `FUN_00580e40` (event `0x9096`) posts
    /// `FUN_00478d50(0x12, 0x1bbe, buf, 0)`. The Music Shop `0x1bbe` arm
    /// in `FUN_004cb2b0` reads that u16 and byte, checks bag count `< 10`,
    /// and calls `FUN_0053ad10(1, mid, mflag)`, whose mode-1 branch
    /// accepts flag byte `'C'` (cash) or `'G'` (gem). Payload
    /// `[0xDD, 0x02, b'G']` is mid `0x02DD = 733` with gem flag `'G'`, so
    /// `cart == [733]` and the cart frame re-ink.
    /// Evidence: ev_fe0a34e70b4055606e324455cef809baf407bfcc09b953b3b746ae1584291c44,
    /// ev_df50cfc07bdb244da9b044bfd4b8aa125d799d336ddcbc8d9fa757d013193bda,
    /// ev_6f29d64f88dec6be961b36234b06b878a7c600b03e494087e1f2bd96bf91fdac.
    /// Archives absent -> skip cleanly (CI has no game data).
    /// Live chain: main.rs::run_play -> enter_room_by_clicks -> Music Shop
    /// tab -> stage_web_cart_add -> WebCartAdd::from_payload ->
    /// music_shop_bag_push -> stage_bag_song -> paint_at.
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn live_web_cart_report_back_adds_the_packed_mid_to_the_cart_frame() {
        if !archives_present() {
            println!("SKIP live_web_cart_report_back_adds_the_packed_mid_to_the_cart_frame: missing install-root interface archive");
            return;
        }
        let gateway = spawn_purchase_gateway(joined_room(0, true), false, false);
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let (x, y) = staged_code_centre(&mut session, Screen::Room, ROOM_MUSICSHOP_BUTTON_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        paint(&mut session);
        assert_eq!(session.game_mut().side(), Some(SideScreen::MusicShop));
        let (x, y) = staged_action_point(&mut session, MSHOP_TAB_DELETE_CODE, |action| {
            action == MusicShopAction::Face(MusicShopFace::Cart)
        });
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        paint(&mut session);
        assert_eq!(session.game_mut().music_shop_face(), MusicShopFace::Cart);

        let blob = catalog_blob_for(733);
        let catalog = o2jam_file::parse_ojn_list(&blob).unwrap();
        session.game_mut().set_song_catalog(&catalog);
        session
            .game_mut()
            .stage_music_shop_prices(&[o2jam_file::OjnMidParamEntry {
                song_id: 733,
                param_a: 0,
                param_b: 40,
                anchor: o2jam_file::OJN_MID_TABLE3_ANCHOR,
            }]);
        let before = paint_frame(&mut session);
        let payload = [0xDD, 0x02, b'G'];
        let add = session.game_mut().stage_web_cart_add(&payload);
        let after = paint_frame(&mut session);
        let cart = session.game_mut().music_shop_cart().to_vec();
        finish(session, gateway.server);

        assert_eq!(add.unwrap().payload(), payload);
        assert_eq!(cart, vec![733], "packed mid 733 reaches the native cart");
        assert_ne!(before, after, "the added cart row must re-ink the frame");
    }

    /// FIXED CODE: exe `FUN_0057f510` and `FUN_0057f6c0` compare the
    /// completed address at `this+0x1c` with the requested address at
    /// `this+0x81c` (case-insensitive over the completed length) and on
    /// equality post `FUN_00478d50(0x12, 0x1bbd, requested, 0)` with the
    /// requested address; the `buttons.asp` literal only clears the two
    /// recognition flags in `0x57f510`. The Room `0x1bbd` consumer
    /// `FUN_00490950` only shows/focuses the stored browser host. It
    /// never appends a chat row. Evidence:
    /// ev_25965468194672efa326897e9918d363c4fd9374adc591d116ec84959eb236c5,
    /// ev_a7da1c7296d8b13ed7912abcdbcbb008951b13129dba47d373ad5899c93584aa.
    #[test]
    fn live_web_document_complete_reports_navigation_without_inking_room_chat() {
        if !archives_present() {
            println!("SKIP live_web_document_complete_reports_navigation_without_inking_room_chat: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);

        let list_rect = session
            .game_mut()
            .scene_placements(Screen::Room)
            .iter()
            .find(|placed| placed.id == "IDC_LIST_SROOM_CHAT")
            .unwrap_or_else(|| panic!("no staged Room chat list rect"))
            .rect;
        let rest = staged_rect_pixels(&mut session, list_rect);
        let rows_before = session.game_mut().room_chat().len();
        let url = "http://game1.o2jam.com/billing/imsi/buttons.asp";
        let notify = session.game_mut().stage_web_document_complete(url).unwrap();
        let inked = staged_rect_pixels(&mut session, list_rect);
        let rows_after = session.game_mut().room_chat().len();
        let cached = session
            .game_mut()
            .last_web_document_url()
            .map(str::to_owned);
        // The exe posts 0x1bbd on any completed navigation, not only the
        // billing-buttons page; the requested address is the payload.
        let other = "http://game1.o2jam.com/np/billing/payment/payment_input.aspx";
        let other_notify = session
            .game_mut()
            .stage_web_document_complete(other)
            .expect("any completed navigation posts 0x1bbd");
        let other_cached = session
            .game_mut()
            .last_web_document_url()
            .map(str::to_owned);
        finish(session, gateway.server);

        assert_eq!(notify.payload(), url.as_bytes());
        assert_eq!(cached.as_deref(), Some(url));
        assert_eq!(rows_after, rows_before, "Room 0x1bbd never adds a chat row");
        assert_eq!(
            inky(&rest, &inked),
            0,
            "Room 0x1bbd never inks the chat list"
        );
        assert_eq!(other_notify.payload(), other.as_bytes());
        assert_eq!(other_cached.as_deref(), Some(other));
    }

    fn inky(before: &[u32], after: &[u32]) -> usize {
        before
            .iter()
            .zip(after)
            .filter(|(left, right)| left != right)
            .count()
    }

    /// Same boot-to-Result walk as the Result paint leg (#1073), with
    /// the null audio backend so no sound reaches a speaker. The
    /// native event surface is armed by `enter_screen(Result)` at the
    /// end of this walk.
    fn walk_to_live_result(gateway: &LiveLegGateway) -> OnlineSession {
        let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        session
            .game_mut()
            .with_audio(Box::new(NullBackend::new()), HashMap::new());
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
        session.menu_key(MenuKey::Confirm, true);
        paint_until_screen(&mut session, Screen::Loading);
        session.menu_key(MenuKey::Confirm, true);
        assert_eq!(session.screen(), Screen::Playing, "the loaded gate opened");
        session.game_mut().load_chart(vec![(0, 1_000, 7)]);
        session.game_mut().strike_at(0, 1_000);
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let height = usize::try_from(NATIVE_HEIGHT).expect("native height fits usize");
        session.game_mut().paint_at(
            &mut Frame {
                buf: &mut vec![0u32; width * height],
                w: width,
                h: height,
            },
            1_000_000,
        );
        assert_eq!(
            session.screen(),
            Screen::Result,
            "the walk settled in Result"
        );
        session
    }

    /// Exe `FUN_004c1b90` (VA `0x4c1b90` / file `0xc1b90`) skips the Result
    /// web host only when `DAT_0077ee84 == 2`, otherwise loads the
    /// selector word (`DAT_0077ee50` — zero -> `hot_time.php`, nonzero ->
    /// `ticket_add.php?USER_INDEX_ID=...&title=<song title>`). Nonzero
    /// selector therefore names the ticket page (`TicketAdd`), and
    /// staging the selector word writes only memory: the exe page load
    /// is an HTTP browser mount (`FUN_0057dac0`), never a game gateway
    /// packet.
    /// Evidence: ev_6a7e836c1a4fb3e02594b6b17b690eb74a81bfd0da9cb42b0ba6aade0b500cba.
    /// Live chain: main.rs::run_play -> connect::connect_and_login_with_transport
    /// -> boot -> stage_result_event_selector -> result_event_page.
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn tier_2_armed_result_selector_names_the_ticket_page_without_a_gateway_frame() {
        let gateway = spawn_armed_selector_gateway();
        let mut session = boot_live_leg(gateway.port, false);
        gateway
            .join_answer_written
            .recv()
            .expect("the gateway answered the boot reads");
        let _ = observed(&gateway.reports);

        session.game_mut().stage_result_event_selector(1);

        let selector = session.game_mut().result_event_selector();
        let later = observed(&gateway.reports);
        finish(session, gateway.server);

        assert_eq!(
            result_event_page(0, 1),
            Some(NativeEventPage::TicketAdd),
            "the armed selector names the ticket page"
        );
        assert_eq!(selector, 1, "the selector word was staged");
        assert!(
            later.is_empty(),
            "the HTTP event page must never become a gateway frame: {later:?}"
        );
    }

    /// Exe statics: `FUN_004c1b90` takes the `hot_time.php` arm when the
    /// selector word `DAT_0077ee50` is zero and mode `DAT_0077ee84 != 2`,
    /// and the Result UI-message handler `FUN_004c36e0` has no
    /// `ShowWindow` on its `0x1bbd` arm, so the hidden host paints no
    /// event band (and our stand-in band tone `NATIVE_EVENT_NOTICE_TONE`
    /// stays absent). Result tally sends carry `4016` (`0xfb0`) and
    /// `4041` (`0xfc9`). Ticket page HTTP GET and 4018 body stay OPEN
    /// and are not claimed here.
    /// Evidence: ev_6a7e836c1a4fb3e02594b6b17b690eb74a81bfd0da9cb42b0ba6aade0b500cba,
    /// ev_6b0d73c2f0b275db1f6254d6b52191bc1e66a106d3694ab023dffb414b4765ee,
    /// ev_de899d3a5943fe8ec9a12d11c05eb03544943c84e926690f29b65e1aa1a7dad8,
    /// ev_739e1bc6059f6227112336a17e03d3d76d27547a0aae4d4ac48c5d7e3cc14927.
    /// Archives absent -> skip cleanly (CI has no game data).
    /// Live chain: main.rs::run_play -> connect::connect_and_login_with_transport
    /// -> assemble_online_session -> enter_screen(Result) ->
    /// arm_result_event_notice -> result_event_page -> paint_at ->
    /// paint_native_event_surface.
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn tier_3_result_zero_selector_pairs_the_tally_wire_with_the_hot_time_frame() {
        if !archives_present() {
            println!("SKIP tier_3_result_zero_selector_pairs_the_tally_wire_with_the_hot_time_frame: missing install-root interface archive");
            return;
        }
        let gateway = spawn_result_back_gateway(joined_room(0, true));
        let mut session = walk_to_live_result(&gateway);
        let frame = paint_frame(&mut session);
        let band = staged_rect_pixels_from(&frame, NATIVE_EVENT_NOTICE_RECT);
        let page = session.game_mut().native_event_page();
        let sent: Vec<u16> = observed(&gateway.reports)
            .into_iter()
            .map(|(id, _)| id)
            .filter(|id| *id >= 4014)
            .collect();
        finish(session, gateway.server);

        assert_eq!(page, Some(NativeEventPage::HotTime));
        assert!(
            !band.contains(&NATIVE_EVENT_NOTICE_TONE),
            "the exe creates the Result event host hidden and never shows it"
        );
        for opcode in [4016, 4041] {
            assert!(
                sent.contains(&opcode),
                "the qualified Result tally wire must carry {opcode}: {sent:?}"
            );
        }
    }

    /// OPEN DEVIATION: hidden mount on Result and absence of painted
    /// band ink while on Result match the exe — `FUN_004c1b90` creates
    /// the shared host `0x791e68` hidden on the zero-selector (`hot_time`)
    /// arm (`DAT_0077ee50 == 0`, `DAT_0077ee84 != 2`) and `FUN_004c36e0`
    /// has no `ShowWindow` on `0x1bbd`. But the test also asserts
    /// `native_event_page() == None` after leaving Result, which pins
    /// the shell's one-window `release_result_event_notice` rule: in the
    /// exe `CStateResult` exit `FUN_004c1910` does NOT close `0x791e68`
    /// (it leaves the host in the shared slot for the next scene owner
    /// to close). `HotTime` enum identity and `NATIVE_EVENT_NOTICE_TONE`
    /// band pixels are also shell stand-ins.
    /// Evidence: ev_6a7e836c1a4fb3e02594b6b17b690eb74a81bfd0da9cb42b0ba6aade0b500cba,
    /// ev_6b0d73c2f0b275db1f6254d6b52191bc1e66a106d3694ab023dffb414b4765ee,
    /// ev_1faf2a79c0b20db1abfcc19868bc3381bea15df420ad850ab0a0e8951ebf65ff,
    /// ev_7a4e9611f12157e0900e9bcea4f73ad81ef523d215148cf557143466da00fc81,
    /// ev_9a350a4e4c92ff8c87976de975d04a0e8c09b621588bed5e45e0ed70f606e3a9.
    /// next evidence step: trace the next scene owner closing `0x791e68`
    /// after Result exit (Room `0x4f030` / Music Shop `0x4c7240`) and pin
    /// whether any hide runs on Result exit under #916 (#1282).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier_3_result_event_host_stays_hidden_and_leaves_with_the_result_scene() {
        if !archives_present() {
            println!("SKIP tier_3_result_event_host_stays_hidden_and_leaves_with_the_result_scene: missing install-root interface archive");
            return;
        }
        let gateway = spawn_result_back_gateway(joined_room(0, true));
        let mut session = walk_to_live_result(&gateway);
        let at_result = staged_rect_pixels(&mut session, NATIVE_EVENT_NOTICE_RECT);
        let page = session.game_mut().native_event_page();
        settle_result_panel(&mut session);

        session.ingest_snapshot(&InputSnapshot::click_at(
            RESULT_BACK_CLICK.0,
            RESULT_BACK_CLICK.1,
        ));
        paint_until_screen(&mut session, Screen::Waiting);
        let after_back = staged_rect_pixels(&mut session, NATIVE_EVENT_NOTICE_RECT);
        let page_after = session.game_mut().native_event_page();
        finish(session, gateway.server);

        assert_eq!(page, Some(NativeEventPage::HotTime), "the arm still mounts");
        assert!(
            !at_result.contains(&NATIVE_EVENT_NOTICE_TONE),
            "Result must paint no event page band"
        );
        assert_eq!(
            page_after, None,
            "the Result page ends with the Result scene"
        );
        assert!(
            !after_back.contains(&NATIVE_EVENT_NOTICE_TONE),
            "leaving Result must leave no band behind"
        );
    }

    /// Centre of the pinned Result BACK button (`State_Result.bnd` rect
    /// 5, `IDC_BUTTON_SRESULT_BACK`, (711,569)-(794,593)).
    const RESULT_BACK_CLICK: (i32, i32) = (752, 581);

    /// OPEN DEVIATION: the `inked != rest` and `hidden_pixels == rest`
    /// checks inspect the shell's labeled native help stand-in band
    /// (`NATIVE_EVENT_NOTICE_RECT`), not exe Q&A pixels — no page body or
    /// Q&A sheet rect is claimed (#948/#1145). The surrounding constants
    /// ARE exe-pinned: the window hub `FUN_005a5190` routes `0x232`
    /// high word `0x14` to `FUN_0045f480` and message `0x231` to
    /// `FUN_005a8ba0`; `FUN_0045f480` closes the prior `0x791e6c` host and
    /// runs `FUN_0045f190`, which adds `0x32` (50) to dword 0 and dword 2
    /// of control `0x85500002`'s rect only when `FUN_00478a00() == 2`
    /// (scene 2) and mounts `ingame_1n1qna01.phtml` (HTTP, so no game
    /// gateway frame is added); `FUN_005a8ba0` calls `ShowWindow(h, 0)`
    /// on both `0x791e68` and `0x791e6c` and returns 1.
    /// Evidence: ev_c7301edab7778ab5642177efa96d9b43b433db45a9c1b68b1578d3270c4c5b4b,
    /// ev_1ff92862c9bb3137e1e7822d2bf138bcd81e877897a3e4ad253ffca0b8d7db0d,
    /// ev_7139c945f523bbd1a2933ac5b4eae1772322fcb082de4b22053dedb8f1e07369.
    /// next evidence step: capture Q&A host visibility/rect in scene 2
    /// and drop or relabel the stand-in band pixel assertions under #916
    /// (#948/#1145).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier_3_qa_page_open_inks_the_labeled_help_stand_in_from_boot() {
        if !archives_present() {
            println!("SKIP tier_3_qa_page_open_inks_the_labeled_help_stand_in_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let rest = staged_rect_pixels(&mut session, NATIVE_EVENT_NOTICE_RECT);
        let opened = session
            .game_mut()
            .stage_native_web_ui_event(PLAYING_QA_UI_EVENT, EXE_SCENE_ROOM)
            .expect("0x14 names the Q&A page");
        let inked = staged_rect_pixels(&mut session, NATIVE_EVENT_NOTICE_RECT);
        let page = session.game_mut().native_event_page();
        let hidden = session
            .game_mut()
            .hide_native_web_host(WM_APP_HIDE_WEB_SHEETS);
        let hidden_pixels = staged_rect_pixels(&mut session, NATIVE_EVENT_NOTICE_RECT);
        let later = observed(&gateway.reports);
        finish(session, gateway.server);

        assert!(
            opened.visible && opened.focused,
            "the page-open shows/focuses"
        );
        assert_eq!(opened.qa_rect_shift, 50, "scene 2 shifts the Q&A rect");
        assert_eq!(page, Some(NativeEventPage::InGameQa));
        assert_ne!(inked, rest, "the native help stand-in must ink pixels");
        assert!(hidden, "the app hide message hides both handles");
        assert_eq!(hidden_pixels, rest, "the hidden stand-in leaves no ink");
        assert!(later.is_empty(), "a page-open must send no gateway frame");
    }
    fn downloaded_chart_dirs(
        name: &str,
    ) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
        let scratch = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("scratch");
        let root = scratch.join(name);
        let _ = std::fs::remove_dir_all(&root);
        let source = root.join("source");
        let music = root.join("Music");
        std::fs::create_dir_all(&source).expect("synthetic source folder");
        std::fs::create_dir_all(&music).expect("synthetic Music folder");
        std::fs::write(source.join("o2ma757.ojn"), b"synthetic chart")
            .expect("synthetic chart file");
        (root, music, source)
    }

    /// WRONG CODE: pins the exe 5012 download-complete body from
    /// `FUN_0047d030` (VA `0x47d030` / file `0x7d030`), the only exe
    /// builder of opcode `0x1394` (5012, call sites of callers
    /// `0x4fa5b0` download completion and `0x4cb2b0` event `0x10000005`).
    /// Both mode branches OR bit 15 into the song id (`OR EAX, 0x8000`
    /// at VA `0x47d22a` and `OR ECX, 0x8000` at `0x47d4e8`) and append
    /// two bytes, so song 757 (`0x02F5`) must send body `[0xF5, 0x82]`
    /// (`757 | 0x8000 = 0x82F5`). Production now sends that exact body
    /// and obeys the full `0x47d030` gate: mode byte `0x7789e6` in `{0,1}`,
    /// catalog row present (`+0x12c = 1` and `+0x15c |= 8` written BEFORE
    /// the gate), active state `FUN_00478a00() == 5` (Waiting) with scene
    /// pointer non-null, and scene `+0x4fc == 0` (`!music_download.is_running()`).
    /// Outside state 5 the test verifies catalog flags are set and 5012 is
    /// withheld; inside state 5 it verifies one 5012 `[0xF5, 0x82]`.
    /// Evidence: ev_d3c9f625ee6382785d28a667da357ccc83c56a64c57a646e00201963d0f2d0cd,
    /// ev_b1f7c796d689ba01eb9a7c277a4e38ca84c0cf5a0f8eea4ffde0abd94b02fb1f,
    /// ev_1afcbff55f3e714f9fa253ec91ec2f30601af52e7b1687dd33fc897602b89edf,
    /// ev_ccacd9f96e9d363359a5449c33bfb1d99f28d4f85fd1a8c16baad36a63df34be,
    /// ev_8b1aa6989e8e89cb9acacdaf9226e0faa2ae1a7482d1d0f675cf9f69a19cbb30,
    /// ev_0e4632a0f25e0bd38dcacd5f2bded3225d42f45cf913cacf2c2681fa8ce4e9e5.
    /// Live chain: main.rs::run_play -> OnlineSession::paint -> poll_wire
    /// -> poll_wire_at -> poll_music_downloads -> send_frame(5012).
    #[test]
    fn tier_3_purchased_song_completion_sends_one_5012_and_reinks_the_row() {
        if !archives_present() {
            println!("SKIP tier_3_purchased_song_completion_sends_one_5012_and_reinks_the_row: missing install-root interface archive");
            return;
        }
        assert_purchased_song_completion("recomp2jam-tier3-purchase-complete", false);
    }

    /// WRONG CODE: same 5012 body and `0x47d030` gate assertions in
    /// `assert_purchased_song_completion`, with a transient gateway read
    /// timeout injected after 5011. Exe `FUN_0047d030` writes two bytes
    /// `u16(song_id) | 0x8000` (`[0xF5, 0x82]` for 757) only in state 5
    /// with `+0x4fc == 0`, setting `+0x12c = 1` and `+0x15c |= 8` first.
    /// Evidence adds ev_b1f7c796d689ba01eb9a7c277a4e38ca84c0cf5a0f8eea4ffde0abd94b02fb1f.
    /// The transient socket timeout retry is harness transport behavior,
    /// not an exe 5012 format claim.
    /// Evidence: ev_d3c9f625ee6382785d28a667da357ccc83c56a64c57a646e00201963d0f2d0cd,
    /// ev_ccacd9f96e9d363359a5449c33bfb1d99f28d4f85fd1a8c16baad36a63df34be,
    /// ev_0e4632a0f25e0bd38dcacd5f2bded3225d42f45cf913cacf2c2681fa8ce4e9e5.
    /// Live chain: main.rs::run_play -> OnlineSession::paint -> poll_wire
    /// -> poll_wire_at -> poll_music_downloads -> send_frame(5012).
    #[test]
    fn tier_3_purchased_song_completion_survives_a_transient_gateway_read_timeout() {
        if !archives_present() {
            println!("SKIP tier_3_purchased_song_completion_survives_a_transient_gateway_read_timeout: missing install-root interface archive");
            return;
        }
        assert_purchased_song_completion("recomp2jam-tier3-purchase-timeout", true);
    }

    fn assert_purchased_song_completion(scratch_name: &str, inject_read_timeout: bool) {
        let (root, music, source) = downloaded_chart_dirs(scratch_name);
        let gateway = spawn_purchase_gateway(joined_room(0, true), false, inject_read_timeout);
        let mut session = boot_to_cart_buy(&gateway);
        session
            .game_mut()
            .set_installed_music(Some(o2jam_file::installed_music(["o2ma001.ojn"])));

        // The 5011 alone only queues: no source means no transfer.
        let mut queued_before = Vec::new();
        for _ in 0..12 {
            paint(&mut session);
            queued_before = session
                .game_mut()
                .music_download()
                .requests()
                .iter()
                .map(|request| request.song_id)
                .collect();
            if !queued_before.is_empty() {
                break;
            }
        }
        let row_rect = session
            .game_mut()
            .staged_side_control_rect(MSHOP_EX_FIRST_CODE)
            .expect("the staged row rect owns the installed marker");
        let before = staged_rect_pixels(&mut session, row_rect);
        session
            .game_mut()
            .set_music_download_dirs(music.clone(), Some(source));
        for _ in 0..12 {
            paint(&mut session);
            if session.game_mut().catalog_download_mark(757).is_some()
                && !session.game_mut().music_download().is_running()
            {
                break;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
        let after = staged_rect_pixels(&mut session, row_rect);
        let sent_a = observed(&gateway.reports);
        let installed = session
            .game_mut()
            .select_songs()
            .iter()
            .find(|song| song.song_id == 757)
            .is_some_and(|song| song.installed);
        let startable = session.game_mut().start_gate_verdict()
            == o2jam_shell::screens::game::StartGateVerdict::Startable;
        let queued_after: Vec<u16> = session
            .game_mut()
            .music_download()
            .requests()
            .iter()
            .map(|request| request.song_id)
            .collect();

        assert_eq!(queued_before, vec![757], "the 5011 must queue one song");
        assert_eq!(queued_after, Vec::<u16>::new(), "the transfer must finish");
        let mark = session
            .game_mut()
            .catalog_download_mark(757)
            .expect("catalog row 757 marked on completion");
        assert_eq!(mark.0, 1, "+0x12c set to 1");
        assert_ne!(mark.1 & 8, 0, "+0x15c bit 8 set");
        assert!(
            sent_a.iter().all(|(id, _)| *id != 5012),
            "5012 withheld outside state 5"
        );
        assert!(
            music.join("o2ma757.ojn").exists() && !music.join("Temp").join("o2ma757.ojn").exists(),
            "the chart must land in Music, not Temp"
        );
        assert!(installed && startable, "the bought song must be selectable");
        assert_ne!(before, after, "the installed marker must re-ink the row");

        // Now enter Waiting (state 5) and complete one fresh fetch with
        // no remaining queue (`+0x4fc == 0`) -> exactly one 5012 body.
        assert!(session.game_mut().enter_screen(Screen::Waiting));
        assert!(session.game_mut().begin_music_download(757));
        let mut bodies_5012: Vec<Vec<u8>> = Vec::new();
        for _ in 0..40 {
            paint(&mut session);
            for (id, body) in observed(&gateway.reports) {
                if id == 5012 {
                    bodies_5012.push(body);
                }
            }
            if !bodies_5012.is_empty() && !session.game_mut().music_download().is_running() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        finish(session, gateway.server);
        assert_eq!(
            bodies_5012,
            vec![vec![0xF5, 0x82]],
            "state 5 with empty queue sends exactly one 5012 (song_id | 0x8000)"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    fn ranked_row(rank: i32, nickname: &str) -> RankEntry {
        RankEntry {
            rank,
            nickname: nickname.to_owned(),
            battles: 15,
            wins: 9,
            win_rate: 60,
            delta: RankDelta::Down,
            rank_delta: 2,
        }
    }

    fn spawn_top100_gateway(joined: o2jam_net::JoinedRoom) -> LiveLegGateway {
        let (reported, reports) = mpsc::channel();
        let (join_written_tx, join_answer_written) = mpsc::channel();
        let (port, server) = fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            stream
                .write_all(
                    &o2jam_net::AuthResponse {
                        result_code: 0,
                        tail: Vec::new(),
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelList.id());
            stream
                .write_all(
                    &o2jam_net::ChannelList {
                        channels: vec![channel_row()],
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::ChannelLogin.id());
            stream
                .write_all(
                    &o2jam_net::ChannelLoginResponse {
                        result_code: 0,
                        restricted: Some(false),
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelInfo.id());
            stream
                .write_all(
                    &o2jam_net::RoomList {
                        rooms: vec![room_row()],
                    }
                    .encode(),
                )
                .unwrap();

            let mut board_sent = false;
            while let Some(frame) = read_frame_until_eof(&mut stream) {
                reported.send(frame.clone()).unwrap();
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
                if frame.id == SendMainRoomMessage::COMMAND && !board_sent {
                    // No 2027 request exists: the board is an
                    // unsolicited answer, as in the scripted tier-2 leg.
                    let answer = MusicPlayRankingAnswer {
                        self_entry: ranked_row(30, "Viewer"),
                        entries: vec![ranked_row(1, "Champ"), ranked_row(2, "Rival")],
                    };
                    stream.write_all(&answer.encode()).unwrap();
                    board_sent = true;
                }
            }
        });
        LiveLegGateway {
            port,
            reports,
            join_answer_written,
            server,
        }
    }

    /// Exe statics: 2028 (`0x7ec`) receive handler `FUN_0055b230` clears
    /// the prior rank vector, reads the self row as i32 rank/marker (0 ->
    /// default row, else string nickname + three i32 words + one delta
    /// byte + one i32 delta word), then an i32 row count and that many
    /// rows of the same shape (count 0 fills 10 default rows — not
    /// asserted here), and posts `FUN_00478d50(0x12, 0x7ec, 0, 0)`. Our
    /// scripted body carries self `Viewer` and `count = 2` rows `Champ`,
    /// `Rival` (nonzero count branch). `rects.len() == 8` is the staged
    /// `.bnd` run `0x1A20007D..0x1A200084` paired by ordinal
    /// (`FUN_00548640`). Gateway push on 2012 chat is test choreography.
    /// Evidence: ev_53421f2db1f766383e085b0b7f0e54e0b4de22aa8f2a6757f3fc1be2a57f2c89,
    /// ev_1445bceb62c28504fc37b73ae70a1b20bcd72110bf21f64e99c4a7d5fb16f798.
    /// Live chain: main.rs::run_play -> enter_room_by_clicks -> Music Shop
    /// open -> set_lobby_input -> menu_key(Confirm) -> scripted S2C 2028 ->
    /// paint_frame over music_shop_top100_rects.
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn tier_3_scripted_2028_from_boot_inks_the_native_top100_rows() {
        if !archives_present() {
            println!("SKIP tier_3_scripted_2028_from_boot_inks_the_native_top100_rows: missing install-root interface archive");
            return;
        }
        let gateway = spawn_top100_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let (x, y) = staged_code_centre(&mut session, Screen::Room, ROOM_MUSICSHOP_BUTTON_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        paint(&mut session);
        assert_eq!(session.game_mut().side(), Some(SideScreen::MusicShop));

        let placements = session.game_mut().staged_side_placements().to_vec();
        let rects = music_shop_top100_rects(&placements);
        assert_eq!(rects.len(), 8, "the eight TOP100 rects must be staged");
        let before = paint_frame(&mut session);
        assert_eq!(session.game_mut().lanking_self_entry(), None);

        session
            .game_mut()
            .set_lobby_input(LobbyChat::Room, "rank please");
        session.menu_key(MenuKey::Confirm, true);
        for _ in 0..40 {
            paint(&mut session);
            if session.game_mut().lanking_self_entry().is_some() {
                break;
            }
        }
        let after = paint_frame(&mut session);
        let self_entry = session.game_mut().lanking_self_entry();
        let ranks = session.game_mut().lanking_visible_ranks();
        let nicknames: Vec<String> = ranks.iter().map(|row| row.nickname.clone()).collect();
        let sent: Vec<u16> = observed(&gateway.reports)
            .into_iter()
            .map(|(id, _)| id)
            .filter(|id| *id == SendMainRoomMessage::COMMAND)
            .collect();
        finish(session, gateway.server);

        assert_eq!(sent, vec![SendMainRoomMessage::COMMAND]);
        assert_eq!(
            self_entry.as_ref().map(|row| row.nickname.as_str()),
            Some("Viewer")
        );
        assert_eq!(nicknames, ["Champ", "Rival"]);
        let first = rects[0];
        assert_ne!(
            staged_rect_pixels_from(&before, first),
            staged_rect_pixels_from(&after, first),
            "the decoded 2028 self line must ink the staged TOP100 rect"
        );
    }

    /// OPEN DEVIATION: the native coupon form is an explicit stand-in
    /// for the archived coupon web page (presentation is ours by owner
    /// decision, `COUPON_FORM_RECT` is a stand-in band, and the form
    /// pixels `empty_form != rest` / `typed != empty_form` / `reported !=
    /// typed` and the `ABCDE-12345-FGHIJ` uppercase report and `no
    /// acceptance claim` notice are local stand-in rules). Only the
    /// state-13 `0x232` window hub arm and close-before-open host mount
    /// have exe backing: `FUN_005a5190` calls `FUN_004f5020` in state
    /// `0xd` (13), which closes a stored `0x791e68` host with `0x10` and
    /// calls `FUN_004f4bd0`, where global `DAT_0076fc5c == 1` selects
    /// `http://o2jam.nopp.co.kr/client/coupon2/coupon.phtml?` with
    /// `USER_INDEX_ID=` (in the exe `DAT_0076fc5c` is a global set by
    /// command `0x1320000a`, not a `page_selector_word` argument).
    /// Evidence: ev_724dfe4c43aa94deef26b0a8f8c005f79959a07b49a9d5d7b2b830749d6b507c,
    /// ev_1445bceb62c28504fc37b73ae70a1b20bcd72110bf21f64e99c4a7d5fb16f798,
    /// ev_7139c945f523bbd1a2933ac5b4eae1772322fcb082de4b22053dedb8f1e07369.
    /// next evidence step: capture the coupon page form fields, cp_id
    /// select values and submit callback on the real host, or keep this
    /// leg labeled as the native stand-in contract under #916 (#1146).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier_3_coupon_host_form_from_boot_inks_the_archived_fields_and_reports_back() {
        // Archives absent -> skip cleanly (CI has no game data).
        if !archives_present() {
            println!("SKIP tier_3_coupon_host_form_from_boot_inks_the_archived_fields_and_reports_back: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        session
            .game_mut()
            .stage_native_web_ui_event(CASH_BILL_UI_EVENT, EXE_SCENE_ROOM);
        let wire_before = observed(&gateway.reports).len();
        let rest = staged_rect_pixels(&mut session, COUPON_FORM_RECT);

        let opened = session
            .game_mut()
            .stage_coupon_host(COUPON_UI_EVENT, COUPON_PAGE_SELECTOR);
        assert!(opened, "the state-13 coupon arm opens the native form");
        let empty_form = staged_rect_pixels(&mut session, COUPON_FORM_RECT);
        let selected = session.game_mut().select_coupon_kind(CouponKind::Viliv);
        for character in "abcde-12345-fghij".chars() {
            session.game_mut().push_coupon_char(character);
        }
        let typed = staged_rect_pixels(&mut session, COUPON_FORM_RECT);
        let outcome = session
            .game_mut()
            .submit_coupon_form()
            .expect("form is open");
        let notice = session
            .game_mut()
            .coupon_report_back()
            .expect("valid submit stages a report-back")
            .notice()
            .to_owned();
        let reported = staged_rect_pixels(&mut session, COUPON_FORM_RECT);
        let wire_after = observed(&gateway.reports).len();
        finish(session, gateway.server);

        assert_eq!(
            coupon_host_arm(
                COUPON_UI_EVENT,
                COUPON_HOST_STATE_WORD,
                COUPON_PAGE_SELECTOR,
                true
            ),
            CouponHostArm::OpenNativeForm,
            "the pinned hub gate names the coupon branch"
        );
        assert!(selected, "one of the five select values is chosen");
        assert_ne!(empty_form, rest, "the opened form must ink pixels");
        assert_ne!(typed, empty_form, "typed fields must ink pixels");
        assert_ne!(reported, typed, "the report-back notice must ink pixels");
        assert_eq!(
            outcome,
            CouponSubmit::Reported(CouponReportBack {
                kind: CouponKind::Viliv,
                number: "ABCDE-12345-FGHIJ".to_owned(),
            })
        );
        assert!(
            notice.contains("no acceptance claim"),
            "the dead host must never be reported as accepting a coupon"
        );
        assert_eq!(
            wire_after, wire_before,
            "a coupon submit must send no opcode"
        );
    }

    /// OPEN DEVIATION: the Jamcard URL and state-13 hub mount are
    /// exe-pinned, but the painted check surface (`JAMCARD_CHECK_RECT`
    /// band `inked != rest`) and `JamcardCheck` object are native
    /// stand-ins (the test itself asserts `note.starts_with("OPEN:")`),
    /// and `"1147"` is a caller-supplied stand-in for session string
    /// global `DAT_007689c3`. Exe `FUN_005a5190` on `0x232` in state
    /// `0xd` (13) calls `FUN_004f5020` (closes stored `0x791e68` with
    /// `WM_CLOSE` `0x10` then calls `FUN_004f4bd0`); `FUN_004f4bd0`
    /// builds `"http://game1.o2jam.com/client/jamcard.asp?"` when global
    /// `DAT_0076fc5c == 0` (zero-initialised default arm) plus
    /// `"USER_INDEX_ID="` and `DAT_007689c3` and mounts a web host via
    /// `FUN_0057dac0`. That HTTP host mount sends no game TCP opcode.
    /// Evidence: ev_724dfe4c43aa94deef26b0a8f8c005f79959a07b49a9d5d7b2b830749d6b507c,
    /// ev_1445bceb62c28504fc37b73ae70a1b20bcd72110bf21f64e99c4a7d5fb16f798,
    /// ev_7139c945f523bbd1a2933ac5b4eae1772322fcb082de4b22053dedb8f1e07369.
    /// next evidence step: pin `DAT_007689c3` writer timing at page open
    /// and capture the Jamcard page body or drop the stand-in band ink
    /// assertion under #916 (#1147).
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier_3_jamcard_host_page_from_boot_inks_the_exe_page_line_and_stays_wire_quiet() {
        // Archives absent -> skip cleanly (CI has no game data).
        if !archives_present() {
            println!("SKIP tier_3_jamcard_host_page_from_boot_inks_the_exe_page_line_and_stays_wire_quiet: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        session
            .game_mut()
            .stage_native_web_ui_event(CASH_BILL_UI_EVENT, EXE_SCENE_ROOM);
        let rest = staged_rect_pixels(&mut session, JAMCARD_CHECK_RECT);
        let quiet_before = observed(&gateway.reports).is_empty();

        let opened =
            session
                .game_mut()
                .stage_jamcard_host(COUPON_UI_EVENT, JAMCARD_PAGE_SELECTOR, "1147");
        let inked = staged_rect_pixels(&mut session, JAMCARD_CHECK_RECT);
        let url = session
            .game_mut()
            .jamcard_check()
            .map(|check| check.url().to_owned());
        let note = session
            .game_mut()
            .jamcard_check()
            .map(|check| check.open_note());
        let sent_after_open = observed(&gateway.reports);
        finish(session, gateway.server);

        assert!(
            quiet_before,
            "a page-open UI event must send no frame before the arm runs"
        );
        assert!(opened, "the state-13 Jamcard arm opens the native surface");
        assert_eq!(
            jamcard_host_arm(
                COUPON_UI_EVENT,
                COUPON_HOST_STATE_WORD,
                JAMCARD_PAGE_SELECTOR,
                true
            ),
            JamcardHostArm::OpenNativeCheck,
            "the pinned hub gate names the Jamcard branch"
        );
        assert_eq!(
            url.as_deref(),
            Some("http://game1.o2jam.com/client/jamcard.asp?USER_INDEX_ID=1147"),
            "the surface must carry the exe's page literal and its one parameter"
        );
        assert!(
            note.is_some_and(|note| note.starts_with("OPEN:")),
            "the surface must label the uncaptured page body"
        );
        assert_ne!(inked, rest, "the check surface must ink its band");
        assert!(
            sent_after_open.is_empty(),
            "the Jamcard page arm must send no opcode; only the coupon command sends 5015"
        );
    }
}
