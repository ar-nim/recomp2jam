//! Scripted-gateway guards for the payment/gift wire families (#290 stories
//! 977-984). Declared `#[cfg(test)]` by `session.rs`, so `use super::*;`
//! reaches the crate-private session items the drain paths live on.
//!
//! Tier 2 here means a loopback gateway and the real
//! [`OnlineSession`] frame pump. Every frame is synthetic; no installed
//! archive is read, so the guards are CI-safe. Tier 3 live captures stay
//! OPEN for every story in this family.

use super::*;

use o2jam_net::frame::encode_frame;
use o2jam_net::gift::{GetGiftMessageListResponse, GiftMessage};
use o2jam_net::wallet::SyncFreePassResponse;
use o2jam_net::HEADER_LEN;
use o2jam_render::Rect;
use o2jam_shell::avatar::{PlacementRole, ScenePlacement};
use o2jam_shell::screens::side::{MyRoomNotice, MyRoomPanel, MyRoomPassInfo, SideScreen};
use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::thread;

/// A loopback gateway that pushes the scripted answers before it starts
/// recording what the session sends. The read timeout lets the client
/// drop without leaving a server thread spinning.
fn payment_gateway(incoming: Vec<(u16, Vec<u8>)>) -> (u16, thread::JoinHandle<()>) {
    o2jam_net::testing::fake_gateway(move |mut stream: TcpStream| {
        for (id, body) in incoming {
            stream.write_all(&encode_frame(id, &body)).unwrap();
        }
        stream
            .set_read_timeout(Some(Duration::from_millis(20)))
            .unwrap();
        loop {
            let mut header = [0u8; HEADER_LEN];
            match stream.read_exact(&mut header) {
                Ok(()) => {}
                Err(error)
                    if matches!(error.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock) =>
                {
                    continue;
                }
                Err(_) => break,
            }
            let body_len = usize::from(u16::from_le_bytes([header[0], header[1]]));
            let mut body = vec![0u8; body_len.saturating_sub(HEADER_LEN)];
            if stream.read_exact(&mut body).is_err() {
                break;
            }
        }
    })
}

/// The shell entry the live boot uses to reach the Waiting board.
fn waiting_game() -> ScreenGame {
    let mut game = ScreenGame::new();
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    game.menu_key(MenuKey::Confirm, true);
    game.menu_key(MenuKey::Confirm, true);
    game
}

/// A Waiting board with one synthetic item and no gift in the box.
fn payment_game() -> ScreenGame {
    let mut game = waiting_game();
    game.set_myroom_items(o2jam_file::AvatarItemTable {
        rows: vec![o2jam_file::AvatarItemRow {
            item_id: 1,
            item_type: 2,
            price: 100,
            params: [0; 4],
            flags: (0, 0),
            name: "Gear1".to_owned(),
            description: String::new(),
            sprites: Vec::new(),
        }],
    });
    game.set_myroom_character(o2jam_net::CharacterInfo {
        nickname: "Tester".to_owned(),
        ..o2jam_net::CharacterInfo::default()
    });
    game
}

/// One synthetic hit rect staged by a side-scene code ordinal.
fn scene_area(code: u32, x: i32) -> ScenePlacement {
    ScenePlacement {
        id: String::new(),
        code,
        sprite: None,
        rect: Rect {
            x,
            y: 10,
            w: 40,
            h: 20,
        },
        role: PlacementRole::Single,
    }
}

/// A gift box with one claimable item row, staged like the live MOVE leg.
fn gift_claim_game() -> ScreenGame {
    let mut game = payment_game();
    let mut hero = o2jam_net::CharacterInfo {
        nickname: "Tester".to_owned(),
        ..o2jam_net::CharacterInfo::default()
    };
    hero.item_gifts.push(o2jam_net::GiftItemInfo {
        gift_id: 7,
        item_id: 1,
        sender: "Giver".to_owned(),
    });
    game.set_myroom_character(hero);
    game.load_side_scene(
        vec![
            scene_area(o2jam_shell::screens::side::MYROOM_GIFT_FIRST_CODE, 10),
            scene_area(o2jam_shell::screens::side::MYROOM_MOVE_CODE, 100),
        ],
        std::collections::HashMap::new(),
    );
    assert!(game.visit_side(SideScreen::MyRoom));
    game.click_myroom_side(11, 11);
    game.click_myroom_side(101, 11);
    game
}

/// Join a loopback gateway to a staged game.
fn payment_session(game: ScreenGame, port: u16) -> OnlineSession {
    let gateway = GatewayConnection::connect(format!("127.0.0.1:{port}").as_str()).unwrap();
    OnlineSession::new(game, gateway)
}

/// One full session paint: wire poll first, then the game canvas.
fn paint_payment_frame(session: &mut OnlineSession) {
    let mut buffer = vec![0u32; 800 * 600];
    session.paint(&mut o2jam_render::Frame {
        buf: &mut buffer,
        w: 800,
        h: 600,
    });
}

/// Give the loopback server a few turns to deliver its scripted frames.
/// Generous bounded settle: the payment tests stage many different replies,
/// so no single predicate fits every caller. Paint up to 1000 frames,
/// yielding 1 ms each so the loopback server thread can run (#698).
fn settle_payment(session: &mut OnlineSession) {
    for _ in 0..1000 {
        paint_payment_frame(session);
        thread::sleep(Duration::from_millis(1));
    }
}

/// The game canvas only, with no wire poll, for before/after paint reads.
fn painted_game(game: &mut ScreenGame) -> Vec<u32> {
    let mut buffer = vec![0u32; 800 * 600];
    game.paint(&mut o2jam_render::Frame {
        buf: &mut buffer,
        w: 800,
        h: 600,
    });
    buffer
}

fn painted_payment_frame(session: &mut OnlineSession) -> Vec<u32> {
    painted_game(session.game_mut())
}

/// Compact paint-diff measure so a failure prints a number, not a
/// million-pixel vector dump.
fn changed_pixels(left: &[u32], right: &[u32]) -> usize {
    left.iter().zip(right).filter(|(a, b)| a != b).count()
}

/// Paint one framed session reply and close its gateway thread.
fn payment_frame_after(incoming: Vec<(u16, Vec<u8>)>) -> Vec<u32> {
    let (port, server) = payment_gateway(incoming);
    let mut session = payment_session(payment_game(), port);
    settle_payment(&mut session);
    let frame = painted_payment_frame(&mut session);
    drop(session);
    server.join().unwrap();
    frame
}

/// Paint a 5026 answer over one staged FREEINFO rect and pass word.
fn freeinfo_frame_after(reply: SyncFreePassResponse) -> Vec<u32> {
    let (port, server) = payment_gateway(vec![(5026, reply.encode_body())]);
    let mut game = freeinfo_game();
    // The exe's pass-word writer at `0x768b34` stays OPEN; staging it
    // lets the wire result decide whether the pinned lines ink.
    game.set_myroom_pass(MyRoomPassInfo {
        word: Some(1),
        until: "2026-12-31".to_owned(),
        skills: Vec::new(),
    });
    let mut session = payment_session(game, port);
    settle_payment(&mut session);
    let frame = painted_payment_frame(&mut session);
    drop(session);
    server.join().unwrap();
    frame
}

/// A status face with one staged FREEINFO rect and no pass word.
fn freeinfo_game() -> ScreenGame {
    let mut game = payment_game();
    game.show_myroom_panel(MyRoomPanel::Status);
    game.load_side_scene(
        vec![ScenePlacement {
            id: "FREEINFO".to_owned(),
            code: o2jam_shell::screens::side::MYROOM_FREEINFO_FIRST_CODE,
            sprite: None,
            rect: Rect {
                x: 200,
                y: 100,
                w: 40,
                h: 20,
            },
            role: PlacementRole::Single,
        }],
        std::collections::HashMap::new(),
    );
    assert!(game.visit_side(SideScreen::MyRoom));
    game
}

/// A bag cell picked and BAGSORT pressed, with 5038 still on the wire.
fn bag_sort_game() -> ScreenGame {
    let mut game = payment_game();
    // The exe ignores a bag pick on an empty/default pair (side-social
    // audit, FUN_004a3ee0); stage one owned item so cell 0 resolves.
    game.set_myroom_character(o2jam_net::CharacterInfo {
        nickname: "Tester".to_owned(),
        inventory: vec![1],
        ..o2jam_net::CharacterInfo::default()
    });
    game.load_side_scene(
        vec![
            scene_area(o2jam_shell::screens::side::MYROOM_BAG_FIRST_CODE, 10),
            scene_area(o2jam_shell::screens::side::MYROOM_BAGSORT_CODE, 100),
        ],
        std::collections::HashMap::new(),
    );
    assert!(game.visit_side(SideScreen::MyRoom));
    game.click_myroom_side(11, 11);
    assert_eq!(game.myroom().bag_cell(), Some(0));
    let _ = game.take_equip_send(); // the pick's own 5004 leg
    game.click_myroom_side(101, 11);
    assert!(game.has_pending_myroom_sends(), "BAGSORT queued 5038");
    game
}

/// Paint the bag face that a 5039 reply has just restaged.
fn bag_pixels_after_reply(inventory: Vec<i32>) -> Vec<u32> {
    let mut game = payment_game();
    let rows = [1, 2]
        .into_iter()
        .map(|item_id| o2jam_file::AvatarItemRow {
            item_id,
            item_type: 2,
            price: 100,
            params: [0; 4],
            flags: (0, 0),
            name: format!("Gear{item_id}"),
            description: String::new(),
            sprites: Vec::new(),
        })
        .collect();
    game.set_myroom_items(o2jam_file::AvatarItemTable { rows });
    game.set_myroom_character(o2jam_net::CharacterInfo {
        nickname: "Tester".to_owned(),
        inventory,
        ..o2jam_net::CharacterInfo::default()
    });
    game.show_myroom_panel(MyRoomPanel::Inventory);
    game.load_side_scene(
        vec![scene_area(
            o2jam_shell::screens::side::MYROOM_BAG_FIRST_CODE,
            10,
        )],
        std::collections::HashMap::new(),
    );
    assert!(game.visit_side(SideScreen::MyRoom));
    game.apply_myroom_reply(5039);
    painted_game(&mut game)
}

/// Run one 5024 claim arm through the live session pump and return its
/// staged result. The server checks the claim opcode before answering.
fn claim_with_validity(validity: i32) -> (OnlineSession, thread::JoinHandle<()>) {
    let mut body = validity.to_le_bytes().to_vec();
    body.push(4);
    let (port, server) = payment_gateway(vec![(5024, body)]);
    let mut session = payment_session(gift_claim_game(), port);
    settle_payment(&mut session);
    (session, server)
}

#[test]
fn point_sync_5014_word_repaints_the_wallet_only_with_a_live_session_flag() {
    // Live caller chain (story 977, pin ev_8a79ece0…, VA 0x562e40):
    //   main.rs::run_play -> OnlineSession::paint -> poll_wire_at ->
    //   apply_waiting_frame -> apply_payment_frame ->
    //   ScreenGame::apply_point_sync_word -> wallet repaint.
    // The exe stages the word at 0x768b4c only when its session flag at
    // 0x762b44 is set; the off arm consumes the word without a post.
    let (port, server) = payment_gateway(vec![(5014, 4242i32.to_le_bytes().to_vec())]);
    let mut session = payment_session(payment_game(), port);
    settle_payment(&mut session);

    assert_eq!(
        session.game.wallet().point,
        Some(4242),
        "a live 5014 word must stage into the wallet point row"
    );
    drop(session);
    server.join().unwrap();
}

#[test]
fn point_sync_5014_word_is_consumed_without_a_live_session_flag() {
    // Live caller chain (story 977, pin ev_8a79ece0…, VA 0x562e40):
    //   main.rs::run_play -> OnlineSession::paint -> poll_wire_at ->
    //   apply_waiting_frame -> apply_payment_frame ->
    //   ScreenGame::wallet -> wallet repaint.
    // The exe consumes the word but posts no event with its session
    // flag at 0x762b44 cleared.
    let (port, server) = payment_gateway(vec![(5014, 4242i32.to_le_bytes().to_vec())]);
    let mut session = payment_session(payment_game(), port);
    let before = session.game.wallet().point;
    session.set_session_active(false);
    settle_payment(&mut session);

    assert_eq!(
        session.game.wallet().point,
        before,
        "a stale 5014 word must not repaint the wallet"
    );
    drop(session);
    server.join().unwrap();
}

#[test]
fn start_payment_5016_empty_and_padded_bodies_raise_one_equal_notice() {
    // Live caller chain (story 978, pin ev_6e8a569a…, VA 0x562e90):
    //   main.rs::run_play -> OnlineSession::paint -> poll_wire_at ->
    //   apply_waiting_frame -> apply_payment_frame ->
    //   ScreenGame::note_start_payment_answer -> paint_at notice band.
    // The exe reads no body bytes; the padded arm must not invent ink.
    let baseline = payment_frame_after(Vec::new());
    let empty_frame = payment_frame_after(vec![(5016, Vec::new())]);
    let padded_frame = payment_frame_after(vec![(
        5016,
        vec![0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88],
    )]);

    assert!(
        changed_pixels(&empty_frame, &baseline) > 0,
        "the 5016 answer must raise one visible UI notice"
    );
    assert_eq!(
        changed_pixels(&empty_frame, &padded_frame),
        0,
        "extra server bytes must not change the 5016 notice"
    );
}

#[test]
fn gift_list_5018_zero_flag_rows_stage_the_present_box() {
    // Live caller chain (story 979):
    //   main.rs::run_play -> OnlineSession::paint -> poll_wire_at ->
    //   apply_waiting_frame -> apply_payment_frame ->
    //   ScreenGame::apply_gift_message_list -> MyRoom gift paint.
    // Fresh read of parser FUN_00562eb0 (VA 0x562eb0, file 0x162eb0,
    // `ev_33f3411ffb418b641920afcea5dfa8405968f8cca16ca8b35271e34d657d2380`):
    // it reads i32 validity; a nonzero word returns at once before
    // FUN_00478d50 (no row loop, no list notice). On zero it reads a u16
    // count and per-row i32 id + u8 type + four strings into the
    // 0x168-stride run, appends each row in wire order through
    // FUN_00564390 (`ev_d2a31ae883a7717d10fc3a0fe8373ab6bbd0586c4891f7f8fc9a408ff8543c01`),
    // then posts (0x139a, 0, 0). The box must match those rows.
    let messages = vec![
        GiftMessage {
            message_id: 7,
            gift_type: o2jam_net::gift::GiftType::Item,
            write_date: "2026-11-25".to_owned(),
            sender: "SenderA".to_owned(),
            title: "TitleA".to_owned(),
            content: "BodyA".to_owned(),
        },
        GiftMessage {
            message_id: 8,
            gift_type: o2jam_net::gift::GiftType::Music,
            write_date: "2026-11-24".to_owned(),
            sender: "SenderB".to_owned(),
            title: "TitleB".to_owned(),
            content: "BodyB".to_owned(),
        },
    ];
    let reply = GetGiftMessageListResponse {
        invalid: false,
        messages,
    };
    let (port, server) = payment_gateway(vec![(5018, reply.encode_body())]);
    let mut session = payment_session(payment_game(), port);
    settle_payment(&mut session);

    let hero = session.game.myroom_character().expect("staged character");
    assert_eq!(
        hero.item_gifts.len(),
        1,
        "a zero-flag 5018 must stage its gift rows into the box"
    );
    drop(session);
    server.join().unwrap();
}

#[test]
fn zero_validity_5024_with_verdict_four_posts_the_gift_success_caption() {
    // Live caller chain (story 980, pin ev_1160.7a8d…, VA 0x563010):
    //   main.rs::run_play -> OnlineSession::paint -> poll_wire_at ->
    //   poll_gift_claim -> drain_gift_claim -> apply_gift_claim_reply ->
    //   ScreenGame::myroom_notice -> one-OK sheet.
    // Tier 2 counterpart of `valid_5024_with_memoryer_verdict_four_…`
    // (session.rs:6712): the validity word, not the verdict, owns the
    // success caption.
    let (session, server) = claim_with_validity(0);

    let hero = session.game.myroom_character().expect("staged character");
    assert!(hero.inventory.contains(&1), "the claim reaches the bag");
    assert_eq!(
        session.game.myroom_notice(),
        Some(&MyRoomNotice::GiftItemSuccess),
        "verdict 4 cannot suppress the validity-zero success caption"
    );
    drop(session);
    server.join().unwrap();
}

#[test]
fn nonzero_validity_5024_with_verdict_four_posts_the_gift_failure_caption() {
    // Same chain and pin as the validity-zero arm. The nonzero word
    // takes the exe's caption-writer error arm; verdict 4 is never
    // read, so the staged gift stays and the failure sheet opens.
    let (session, server) = claim_with_validity(1);

    let hero = session.game.myroom_character().expect("staged character");
    assert_eq!(hero.item_gifts.len(), 1, "the claim is refused");
    assert_eq!(
        session.game.myroom_notice(),
        Some(&MyRoomNotice::GiftItemFailure),
        "the nonzero validity word posts the pinned failure caption"
    );
    drop(session);
    server.join().unwrap();
}

#[test]
fn free_pass_5026_result_inks_the_staged_freeinfo_lines() {
    // Live caller chain (story 981, pin ev_ffda.e60e…, VA 0x5631b0):
    //   main.rs::run_play -> OnlineSession::paint -> poll_wire_at ->
    //   apply_waiting_frame -> apply_payment_frame ->
    //   ScreenGame::apply_free_pass_answer -> paint_myroom_data.
    // Result -0x5e posts the event with no lines; result zero writes
    // one to four lines from the externally staged pass word; the
    // writer at 0x768b34 itself stays OPEN.
    let pass_reply = SyncFreePassResponse {
        result_code: 0,
        info: Some(o2jam_net::wallet::UserFreePassInfo {
            gem: 0,
            point: 0,
            o2_cash: 0,
            music_cash: 0,
            item_cash: 0,
            free_pass_type: o2jam_net::wallet::FreePassType::AllMusic,
            cash_point: 0,
            duration: "2026-12-31".to_owned(),
            expiry_secs: 3600,
        }),
    };
    let frame = freeinfo_frame_after(pass_reply);
    assert!(
        (100..120).any(|y| (200..240).any(|x| frame[y * 800 + x] != 0)),
        "a zero 5026 result must ink the pass line selected by its pass word"
    );

    let no_pass = freeinfo_frame_after(SyncFreePassResponse {
        result_code: 0xFFFF_FFA2,
        info: None,
    });
    assert!(
        !(100..120).any(|y| (200..240).any(|x| no_pass[y * 800 + x] != 0)),
        "result -0x5e posts the notice without pass lines"
    );
}

#[test]
fn penalty_reset_5035_code_opens_the_pinned_one_ok_sheet() {
    // Live caller chain (story 982, pin ev_6d7f.6b6d…, VA 0x563a20):
    //   main.rs::run_play -> OnlineSession::paint -> poll_wire_at ->
    //   apply_waiting_frame -> apply_payment_frame ->
    //   ScreenGame::apply_myroom_notice -> MyRoomNotice::PenaltyCleared
    //   / PenaltyRetry -> one-OK sheet. The frame also reaches the
    //   payment arm from `drain_myroom_reply` when a short leg stands.
    let (port, server) = payment_gateway(vec![(5035, 0i32.to_le_bytes().to_vec())]);
    let mut game = payment_game();
    assert!(game.visit_side(SideScreen::MyRoom));
    let mut session = payment_session(game, port);
    settle_payment(&mut session);

    assert_eq!(
        session.game.myroom_notice(),
        Some(&MyRoomNotice::PenaltyCleared),
        "the 5035 success code must open its pinned one-OK sheet"
    );
    drop(session);
    server.join().unwrap();
}

#[test]
fn bag_expansion_5037_success_grows_the_bag_and_inks_the_caption() {
    // Live caller chain (story 983, pin ev_52c1.26fb…, VA 0x563a60):
    //   main.rs::run_play -> OnlineSession::paint -> poll_wire_at ->
    //   apply_waiting_frame -> apply_payment_frame ->
    //   ScreenGame::grow_myroom_bag ->
    //   MyRoomNotice::BagExpanded { after } -> one-OK sheet.
    // The exe reads a result word then the slot count; error codes
    // only post the retry caption.
    let body = [0i32.to_le_bytes(), 30i32.to_le_bytes()].concat();
    let (port, server) = payment_gateway(vec![(5037, body)]);
    let mut game = payment_game();
    assert!(game.visit_side(SideScreen::MyRoom));
    let mut session = payment_session(game, port);
    settle_payment(&mut session);

    assert_eq!(
        session.game.myroom_notice(),
        Some(&MyRoomNotice::BagExpanded { after: 30 }),
        "a successful 5037 must show the before/after bag caption"
    );
    drop(session);
    server.join().unwrap();
}

#[test]
fn bag_sort_5039_reply_repaints_the_staged_bag_and_drops_the_cell_cursor() {
    // Live caller chain (story 984, pin ev_5dfe.0e3a…, VA 0x563b20):
    //   main.rs::run_play -> OnlineSession::paint -> poll_wire_at ->
    //   flush_myroom_sends (5038) -> poll_myroom_replies ->
    //   drain_myroom_reply -> ScreenGame::apply_myroom_reply(5039) ->
    //   ScreenGame::paint_myroom.
    // Tier 2 counterpart of the ignored guard at session.rs:6721.
    let gw = GatewayConnection::loopback(vec![o2jam_net::Frame {
        id: 5039,
        payload: Vec::new(),
    }]);
    let mut session = OnlineSession::new(bag_sort_game(), gw);
    for _ in 0..100 {
        paint_payment_frame(&mut session);
        if session.game.myroom().bag_cell().is_none() {
            break;
        }
    }

    assert_eq!(
        session.game.myroom().bag_cell(),
        None,
        "the 5039 answer drops the bag cell cursor"
    );
    drop(session);
}

#[test]
fn staged_bag_slot_words_drive_the_myroom_paint() {
    // Tier 0 paint leg for story 984. Live chain:
    //   main.rs::run_play -> OnlineSession::paint_at_instant ->
    //   poll_wire_at -> poll_myroom_replies -> drain_myroom_reply ->
    //   ScreenGame::apply_myroom_reply -> ScreenGame::paint_myroom.
    // The exe stages the 5039 rows into slots before painting; this
    // guard proves the painter consumes the staged words it is given.
    // The body-driven staging itself stays BLOCKED (see report).
    let empty_bag = bag_pixels_after_reply(Vec::new());
    let stocked_bag = bag_pixels_after_reply(vec![1, 2]);

    assert!(
        changed_pixels(&empty_bag, &stocked_bag) > 0,
        "staged inventory words must ink the MyRoom bag face"
    );
}

#[test]
fn billing_page_names_keep_the_pinned_hosts_and_request_paths() {
    // seam: the URL inventory is a static host/path pin; this client
    // creates no browser object and sends no HTTP request, so the
    // literal request-line join is the whole observable behavior here.
    // `FUN_004f38b0` (VA `0x4f38b0`) puts the parameter in the form body
    // and `FUN_004f4bd0` (VA `0x4f4bd0`) puts it in the URL.
    use o2jam_net::web_pages::billing_page_request;
    use o2jam_shell::screens::messenger::{BillingWebPage, BILLING_HOST, COUPON_HOST};

    assert_eq!(BILLING_HOST, "game1.o2jam.com");
    assert_eq!(COUPON_HOST, "o2jam.nopp.co.kr");
    let payment = billing_page_request(BillingWebPage::Payment, "7");
    assert_eq!(
        payment.target,
        "http://game1.o2jam.com/np/billing/payment/payment_input.aspx?"
    );
    assert_eq!(payment.body.as_deref(), Some("USER_INDEX_ID=7"));
    let gift = billing_page_request(BillingWebPage::GiftInput, "7");
    assert_eq!(
        gift.target,
        "http://game1.o2jam.com/np/billing/gift/gift_input.aspx?"
    );
    assert_eq!(gift.body.as_deref(), Some("USER_INDEX_ID=7"));
    assert_eq!(
        billing_page_request(BillingWebPage::JamCard, "7").target,
        "http://game1.o2jam.com/client/jamcard.asp?USER_INDEX_ID=7"
    );
    assert_eq!(
        billing_page_request(BillingWebPage::Coupon, "7").target,
        "http://o2jam.nopp.co.kr/client/coupon2/coupon.phtml?USER_INDEX_ID=7"
    );
}

#[test]
fn payment_web_rebuild_closes_the_old_window_before_the_new_page_mounts() {
    // Tier 1 window-input seam; live chain:
    //   main.rs::run_play -> window hub 0x5a5190 WM_APP+0x32 ->
    //   billing_window_arm -> BillingWebHandle::rebuild ->
    //   BillingWebEvent::ClosedPrevious then ::Mounted.
    // seam note: no WebCtrl32 window exists in the winit client, so
    // handle close/mount order is the whole host behavior.
    const APP_UI_EVENT: u32 = 0x232;
    use o2jam_shell::screens::messenger::{
        billing_window_arm, BillingWebEvent, BillingWebHandle, BillingWebPage, BillingWindowArm,
        BILLING_PAYMENT_STATE_WORD,
    };

    assert_eq!(
        billing_window_arm(APP_UI_EVENT, BILLING_PAYMENT_STATE_WORD, true),
        BillingWindowArm::RebuildPayment
    );

    let mut handle = BillingWebHandle::new();
    let first = handle.rebuild(BillingWebPage::Payment, "2", 41);
    let expected = o2jam_net::web_pages::PageRequest::form(
        "http://game1.o2jam.com/np/billing/payment/payment_input.aspx?".to_owned(),
        "USER_INDEX_ID=2".to_owned(),
    );
    assert_eq!(
        first,
        vec![BillingWebEvent::Mounted {
            handle: 41,
            request: expected.clone(),
        }]
    );

    let second = handle.rebuild(BillingWebPage::Payment, "2", 42);
    assert_eq!(second.first(), Some(&BillingWebEvent::ClosedPrevious(41)));
    assert_eq!(
        second.get(1),
        Some(&BillingWebEvent::Mounted {
            handle: 42,
            request: expected,
        })
    );
}

#[test]
fn gift_web_rebuild_reuses_the_user_index_id_on_both_gift_branches() {
    // Tier 1 window-input seam; live chain:
    //   main.rs::run_play -> window hub 0x5a5190 WM_APP+0x32 state 13 ->
    //   billing_window_arm -> BillingWebHandle::rebuild (0x4f5020 ->
    //   0x4f4bd0 URL opener) -> jamcard/coupon URL.
    // seam note: the branch condition is unpinned; the explicit page
    // argument keeps both pinned URL branches without inventing a gate.
    const APP_UI_EVENT: u32 = 0x232;
    use o2jam_shell::screens::messenger::{
        billing_window_arm, BillingWebEvent, BillingWebHandle, BillingWebPage, BillingWindowArm,
        BILLING_PAYMENT2_STATE_WORD,
    };

    assert_eq!(
        billing_window_arm(APP_UI_EVENT, BILLING_PAYMENT2_STATE_WORD, true),
        BillingWindowArm::RebuildGift
    );

    let mut handle = BillingWebHandle::with_handle(9);
    let jamcard = handle.rebuild(BillingWebPage::JamCard, "55", 51);
    assert_eq!(jamcard.first(), Some(&BillingWebEvent::ClosedPrevious(9)));
    assert_eq!(
        jamcard.get(1),
        Some(&BillingWebEvent::Mounted {
            handle: 51,
            request: o2jam_net::web_pages::PageRequest::navigation(
                "http://game1.o2jam.com/client/jamcard.asp?USER_INDEX_ID=55".to_owned()
            ),
        })
    );

    let coupon = handle.rebuild(BillingWebPage::Coupon, "55", 52);
    assert_eq!(coupon.first(), Some(&BillingWebEvent::ClosedPrevious(51)));
    assert_eq!(
        coupon.get(1),
        Some(&BillingWebEvent::Mounted {
            handle: 52,
            request: o2jam_net::web_pages::PageRequest::navigation(
                "http://o2jam.nopp.co.kr/client/coupon2/coupon.phtml?USER_INDEX_ID=55".to_owned()
            ),
        })
    );
}

#[test]
fn billing_rebuild_arm_needs_the_app_event_billing_state_and_a_live_handle() {
    // seam: the Win32 hub has no winit message pump; the arm decode
    // is the whole gate the headless client can observe.
    use o2jam_shell::screens::messenger::{
        billing_window_arm, BillingWindowArm, BILLING_PAYMENT_STATE_WORD,
    };

    assert_eq!(
        billing_window_arm(0x100, BILLING_PAYMENT_STATE_WORD, true),
        BillingWindowArm::None
    );
    assert_eq!(
        billing_window_arm(0x232, BILLING_PAYMENT_STATE_WORD, false),
        BillingWindowArm::None
    );
    assert_eq!(billing_window_arm(0x232, 99, true), BillingWindowArm::None);
}

/// seam: exe 0x5a5190 key 0x2c outside states 10/11 -> 0x418dc0 -> 0x42d0a0 writer; 800x600 q80, ScreenShot%03d.jpg and CP949 folder literals (ev_8a4ae6ec1ef7cce1c0e2734d8fc9128a2e714bdcbb90fa6e45c96ba83f4e5b5c; ev_eae0502c75ce16319929926851ff95d96123b29bb88b62b29b58d45322f39aaf; ev_8a30280d3ab8f043cfe9adae75ce178dadb90d6fa10cb6583bbaa4ee7ad6d67b; ev_7a9b0adcaf6adb7cca51b41f348df9c8d53d8deb548fa4b499b4098875bab0c1; ev_5adb9bd9683e511e1875fc51d51d41d11e6740489e7541e9ca16103d5e16a9b2).
#[test]
fn print_screen_names_numbered_jpegs_outside_states_ten_and_eleven() {
    // seam: no player Print Screen writer exists in this client, so
    // the pinned path/name/counter helper is the whole behavior the
    // headless seam can claim; JPEG bytes stay OPEN (Tier 4).
    use o2jam_shell::screens::messenger::{
        print_screen_file_name, print_screen_relative_path, PrintScreenAction, ScreenShotCounter,
        SCREENSHOT_DIMENSIONS, SCREENSHOT_QUALITY,
    };

    assert_eq!(print_screen_file_name(1), "ScreenShot001.jpg");
    assert_eq!(print_screen_file_name(1234), "ScreenShot1234.jpg");
    assert_eq!(
        print_screen_relative_path(7),
        "오투잼_스크린샷\\ScreenShot007.jpg"
    );
    assert_eq!(SCREENSHOT_DIMENSIONS, (800, 600));
    assert_eq!(SCREENSHOT_QUALITY, 80);

    let mut counter = ScreenShotCounter::new(3);
    assert_eq!(
        counter.press(10),
        PrintScreenAction::Suppressed { state: 10 }
    );
    assert_eq!(
        counter.press(11),
        PrintScreenAction::Suppressed { state: 11 }
    );
    let mut names = Vec::new();
    for _ in 0..3 {
        match counter.press(0) {
            PrintScreenAction::Write {
                file_name,
                width,
                height,
                quality,
            } => {
                assert_eq!((width, height, quality), (800, 600, 80));
                names.push(file_name);
            }
            other => panic!("an available shot must be written, got {other:?}"),
        }
    }
    // The counter base (000 or 001 on the first press) is not named
    // by the pin; only the per-press increment is claimed here.
    for (index, name) in names.iter().enumerate().skip(1) {
        let previous = names[index - 1]
            .trim_start_matches("ScreenShot")
            .trim_end_matches(".jpg")
            .parse::<u32>()
            .expect("pinned name shape");
        let current = name
            .trim_start_matches("ScreenShot")
            .trim_end_matches(".jpg")
            .parse::<u32>()
            .expect("pinned name shape");
        assert_eq!(current, previous + 1, "one name per written press");
    }
    assert_eq!(counter.used(), 3);
    assert_eq!(counter.remaining(), 0);
}

/// seam: exe 0x418dc0 posts UI event (0x12,0x67) when remaining counter +0x9c is zero (ev_eae0502c75ce16319929926851ff95d96123b29bb88b62b29b58d45322f39aaf).
#[test]
fn print_screen_with_an_exhausted_counter_posts_a_notice_instead_of_a_file() {
    // seam: the depleted branch calls the UI queue instead of the
    // writer; no notice caption is pinned, so this guard claims only
    // that no numbered file name is produced.
    use o2jam_shell::screens::messenger::{PrintScreenAction, ScreenShotCounter};

    let mut counter = ScreenShotCounter::new(0);
    assert_eq!(counter.press(0), PrintScreenAction::Notice);
    assert_eq!(counter.used(), 0, "no file name is consumed by a notice");
    assert_eq!(counter.remaining(), 0);
}

#[test]
fn cash_bill_host_table_keeps_the_five_publisher_literals() {
    // seam: the host-selection condition is unpinned, so the whole
    // claim here is the pinned host set and shared path; no URL is
    // chosen and no HTTP request line is invented.
    use o2jam_shell::screens::messenger::{CASH_BILL_HOSTS, CASH_BILL_PATH};

    assert_eq!(CASH_BILL_PATH, "client/cash_bill/index.phtml");
    assert_eq!(
        CASH_BILL_HOSTS,
        [
            "o2jam.monawa.com",
            "o2jam.gameangel.com",
            "o2jam.gameon.nate.com",
            "o2jam.pdbox.co.kr",
            "o2jam.nopp.co.kr",
        ]
    );
}

// --- Web-native purchase flow (spec #750, stories #1128/#1129/#1130/
// #1136/#1139/#1140) -----------------------------------------------
//
// The exe's BUYITEM press owns the empty 5015 and posts a body-ignored
// 5016 notice (VA `0x562e90` / file `0x162e90`, ev_6e8a569a…). Its
// web page is gone, so OUR client synthesizes the empty 5010 reply
// probe only after that pinned answer arrives, then consumes the 5011
// verdict. No page request line is invented (#1136 stays OPEN).

use std::sync::mpsc::{self, Receiver};

/// One recorded client frame: opcode plus its byte-exact body.
type WireFrame = (u16, Vec<u8>);
/// Gateway port, recorder, and server thread for one scripted verdict.
type PurchaseGateway = (u16, Receiver<WireFrame>, thread::JoinHandle<()>);
/// Session, recorder, server thread, and per-paint notice samples.
type PurchaseTrace = (
    OnlineSession,
    Receiver<WireFrame>,
    thread::JoinHandle<()>,
    Vec<(bool, bool)>,
);

/// One synthetic one-song catalog in the 7.55 `OJNList.dat` shape.
fn native_purchase_catalog_blob() -> Vec<u8> {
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

/// Waiting with a staged Music Shop board, one priced song and cash.
fn native_purchase_game() -> ScreenGame {
    use o2jam_render::Rect;
    use o2jam_shell::avatar::{PlacementRole, ScenePlacement};
    use o2jam_shell::screens::side::{
        SideScreen, MSHOP_CART_BUY_CODE, MSHOP_EX_FIRST_CODE, MSHOP_GEM_BUY_CODE,
    };
    use std::collections::HashMap;

    let mut game = payment_game();
    game.set_song_catalog(&o2jam_file::parse_ojn_list(&native_purchase_catalog_blob()).unwrap());
    game.stage_music_shop_prices(&[o2jam_file::OjnMidParamEntry {
        song_id: 757,
        param_a: 0,
        param_b: 40,
        anchor: o2jam_file::OJN_MID_TABLE3_ANCHOR,
    }]);
    game.set_myroom_character(CharacterInfo {
        gem: 500,
        o2_cash: 500,
        music_cash: 500,
        item_cash: 500,
        ..CharacterInfo::default()
    });
    let area = |code: u32, rect: Rect| ScenePlacement {
        id: String::new(),
        code,
        sprite: None,
        rect,
        role: PlacementRole::Single,
    };
    game.load_side_scene(
        vec![
            area(
                MSHOP_EX_FIRST_CODE,
                Rect {
                    x: 18,
                    y: 104,
                    w: 353,
                    h: 86,
                },
            ),
            area(
                MSHOP_GEM_BUY_CODE,
                Rect {
                    x: 322,
                    y: 51,
                    w: 25,
                    h: 16,
                },
            ),
            area(
                MSHOP_CART_BUY_CODE,
                Rect {
                    x: 423,
                    y: 528,
                    w: 49,
                    h: 23,
                },
            ),
        ],
        HashMap::new(),
    );
    assert!(game.visit_side(SideScreen::MusicShop));
    game
}

/// The pinned 2885-byte success family, reduced to one owned song.
fn native_purchase_reply() -> o2jam_net::shop::SyncMusicPurchaseResponse {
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
}

/// One frame from the recorded socket, or `None` at a quiet socket.
fn read_purchase_frame(stream: &mut TcpStream) -> Option<Frame> {
    let mut header = [0u8; HEADER_LEN];
    stream.read_exact(&mut header).ok()?;
    let body_len = usize::from(u16::from_le_bytes([header[0], header[1]]));
    let mut bytes = header.to_vec();
    let mut body = vec![0u8; body_len.saturating_sub(HEADER_LEN)];
    stream.read_exact(&mut body).ok()?;
    bytes.extend_from_slice(&body);
    o2jam_net::frame::decode_frame(&bytes).ok()
}

/// Gateway that answers the pinned 5015 with 5016, then the synthesized
/// 5010 with one scripted 5011 verdict, recording each client opcode.
fn native_purchase_gateway(failure: bool) -> PurchaseGateway {
    let (wire_tx, wire_rx) = mpsc::channel();
    let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream: TcpStream| {
        let Some(payment) = read_purchase_frame(&mut stream) else {
            return;
        };
        wire_tx.send((payment.id, payment.payload)).ok();
        if payment.id != 5015 {
            return;
        }
        stream.write_all(&encode_frame(5016, &[])).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let Some(purchase) = read_purchase_frame(&mut stream) else {
            return;
        };
        wire_tx.send((purchase.id, purchase.payload)).ok();
        let answer = if failure {
            encode_frame(5011, &[0x01, 0x00, 0x00, 0x00])
        } else {
            native_purchase_reply().encode()
        };
        stream.write_all(&answer).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_millis(20)))
            .unwrap();
        while let Some(frame) = read_purchase_frame(&mut stream) {
            wire_tx.send((frame.id, frame.payload)).ok();
        }
    });
    (port, wire_rx, server)
}

/// Paints after a staged cart buy: the 5015 answer installs the
/// native 5010 and the next paint drains its 5011 verdict. Bounded
/// paints cover a late loopback frame under a loaded test fleet.
fn drive_native_purchase(failure: bool) -> PurchaseTrace {
    let (port, wire, server) = native_purchase_gateway(failure);
    let mut session = payment_session(native_purchase_game(), port);
    session.ingest_snapshot(&InputSnapshot::click_at(350, 160));
    session.ingest_snapshot(&InputSnapshot::click_at(424, 529));
    let mut feedback = Vec::new();
    for _ in 0..8 {
        paint_payment_frame(&mut session);
        feedback.push((
            session.game.start_payment_answer_notice(),
            session.game.billing_failure_notice_open(),
        ));
        let verdict_landed = if failure {
            session.game.billing_failure_notice_open()
        } else {
            !session.game.music_download().requests().is_empty()
        };
        if verdict_landed {
            break;
        }
    }
    (session, wire, server, feedback)
}

#[test]
fn tier_2_native_purchase_sends_one_empty_5010_after_the_5015_answer() {
    // Live caller chain (story #1128/#1136/#1139, pin ev_6e8a569a…
    // VA `0x562e90`; 5010 empty-send case file `0xa4df0` index 8):
    //   main.rs::run_play -> OnlineSession::paint -> poll_wire_at ->
    //   flush_start_payment -> C2S 5015 -> S2C 5016 ->
    //   apply_payment_frame -> poll_attempts -> flush_music_buy ->
    //   C2S 5010 (empty body). The BUYITEM press itself still sends
    //   only 5015 (`docs/interaction-census.md` row 92).
    let (session, wire, server, _) = drive_native_purchase(false);
    drop(session);
    server.join().unwrap();
    let sent: Vec<(u16, Vec<u8>)> = wire.try_iter().collect();
    let ids: Vec<u16> = sent.iter().map(|(id, _)| *id).collect();

    assert_eq!(
        ids,
        vec![5015, 5010],
        "the native flow sends 5010 only after the 5016 answer: {ids:?}"
    );
    assert!(
        sent.iter().any(|(id, body)| *id == 5010 && body.is_empty()),
        "the 5010 request body must be byte-exact empty: {sent:?}"
    );
}

#[test]
fn tier_2_native_purchase_success_queues_the_owned_song_download() {
    // Live caller chain (story #1130, pin ev_d8644600… / 5011
    // rebuild at VA `0x560d70`):
    //   main.rs::run_play -> OnlineSession::paint -> poll_attempts ->
    //   poll_music_buy -> drain_music_buy ->
    //   ScreenGame::apply_music_purchase_response ->
    //   MusicShopState::fold_purchased_songs + MusicDownload::enqueue.
    let (session, wire, server, _) = drive_native_purchase(false);
    let queued: Vec<u16> = session
        .game
        .music_download()
        .requests()
        .iter()
        .map(|request| request.song_id)
        .collect();
    drop(session);
    server.join().unwrap();
    let sent: Vec<u16> = wire.try_iter().map(|(id, _)| id).collect();

    assert_eq!(
        sent,
        vec![5015, 5010],
        "the success arm needs both pinned sends: {sent:?}"
    );
    assert_eq!(
        queued,
        vec![757],
        "the 5011 success body must queue its owned song for download"
    );
}

#[test]
fn tier_2_native_purchase_failure_posts_the_painted_notice_and_keeps_the_cart() {
    // Live caller chain (story #1129/#1139, scripted four-byte 5011
    // fixture from #405; real server failure body stays E-W-5011 OPEN):
    //   main.rs::run_play -> OnlineSession::paint -> poll_music_buy ->
    //   drain_music_buy -> MusicPurchaseReply::Failure ->
    //   ScreenGame::post_music_purchase_failure_notice ->
    //   paint_side -> paint_billing_failure_notice.
    let (mut session, wire, server, _) = drive_native_purchase(true);
    let band = o2jam_shell::screens::paint::BILLING_FAILURE_NOTICE_RECT;
    let pixel = (band.y + 4) as usize * 800 + (band.x + 4) as usize;
    let painted = painted_game(&mut session.game)[pixel];
    let notice = session.game.billing_failure_notice_open();
    let cart = session.game.music_shop_cart().to_vec();
    drop(session);
    server.join().unwrap();
    let sent: Vec<u16> = wire.try_iter().map(|(id, _)| id).collect();

    assert_eq!(
        sent,
        vec![5015, 5010],
        "the failure arm needs both sends: {sent:?}"
    );
    assert!(notice, "a failed 5011 must post the native notice");
    assert_eq!(
        painted,
        o2jam_render::pack_xrgb(0x67, 0xBA, 0xF0),
        "the notice must ink the pinned flat-blue band"
    );
    assert_eq!(
        cart,
        vec![757],
        "the refused buy keeps its cart for a retry"
    );
}

#[test]
fn tier_2_native_purchase_feedback_waits_for_the_5016_then_5011_notices() {
    // Live caller chain (story #1140):
    //   main.rs::run_play -> OnlineSession::paint -> poll_wire_at ->
    //   apply_payment_frame(5016) -> note_start_payment_answer;
    //   next paint -> poll_music_buy -> drain_music_buy(5011) ->
    //   post_music_purchase_failure_notice.
    // The 5016 body is ignored by the exe; no other timing is pinned.
    let (session, wire, server, feedback) = drive_native_purchase(true);
    drop(session);
    server.join().unwrap();
    let sent: Vec<u16> = wire.try_iter().map(|(id, _)| id).collect();

    assert_eq!(
        sent,
        vec![5015, 5010],
        "timing leg needs both sends: {sent:?}"
    );
    let start_at = feedback
        .iter()
        .position(|(start, _)| *start)
        .expect("the 5016 notice must appear");
    let verdict_at = feedback
        .iter()
        .position(|(_, failure)| *failure)
        .expect("the 5011 notice must appear");
    assert!(
        start_at < verdict_at,
        "the 5016 notice must ink before the 5011 verdict: {feedback:?}"
    );
}

// --- Download-arm regression (#1130, senior review) --------------------
//
// The exe's 5011 handler rebuilds ownership flags; it never re-downloads
// the whole owned catalog. Only a paired buy may queue its own cart ids,
// and even then only ids the reply confirms as owned.

/// One bought song plus two already-owned songs in the same 5011.
fn purchase_reply_with_other_owned_songs() -> o2jam_net::shop::SyncMusicPurchaseResponse {
    use o2jam_net::shop::MusicEntry;
    let mut reply = native_purchase_reply();
    let bought = reply.music_list[0].clone();
    for music_id in [758, 759] {
        reply.music_list.push(MusicEntry { music_id, ..bought });
    }
    reply
}

/// Song ids left queued by one shell, in enqueue order.
fn queued_download_ids(session: &OnlineSession) -> Vec<u16> {
    session
        .game
        .music_download()
        .requests()
        .iter()
        .map(|request| request.song_id)
        .collect()
}

#[test]
fn tier_2_unsolicited_5011_rebuilds_ownership_without_queueing_downloads() {
    // Live caller chain (pin VA `0x560d70`, ev_d8644600…):
    //   main.rs::run_play -> OnlineSession::paint -> poll_wire_at ->
    //   apply_waiting_frame -> 5011 rebuild ->
    //   ScreenGame::apply_music_purchase_response -> owned rows only.
    // Three owned entries arrive with no 5010 attempt; an account sync
    // must not start three transfers.
    let reply = purchase_reply_with_other_owned_songs();
    let (port, server) = payment_gateway(vec![(5011, reply.encode_body())]);
    let mut session = payment_session(native_purchase_game(), port);
    settle_payment(&mut session);
    let queued = queued_download_ids(&session);
    let owned = session
        .game
        .music_shop_visible_rows()
        .iter()
        .any(|row| row.listed && row.song.song_id == 757);
    drop(session);
    server.join().unwrap();

    assert!(owned, "the unsolicited 5011 must still rebuild ownership");
    assert!(
        queued.is_empty(),
        "an account sync must not download its owned catalog: {queued:?}"
    );
}

#[test]
fn tier_2_paired_5011_queues_only_the_bought_id_from_the_cart() {
    // Live caller chain:
    //   OnlineSession::paint -> flush_music_buy -> C2S 5010 ->
    //   drain_music_buy -> Completed -> MusicBuyAttempt::purchased_ids
    //   (captured from the cart before the send) ->
    //   MusicDownload::enqueue for confirmed ids only ->
    //   ScreenGame::apply_music_purchase_response.
    // The reply owns 757, 758 and 759; only 757 was in the cart.
    let reply = purchase_reply_with_other_owned_songs();
    let (port, server) = payment_gateway(vec![(5011, reply.encode_body())]);
    let mut session = payment_session(native_purchase_game(), port);
    session.ingest_snapshot(&InputSnapshot::click_at(350, 160));
    session.game.stage_music_buy_reply_probe();
    settle_payment(&mut session);
    let queued = queued_download_ids(&session);
    drop(session);
    server.join().unwrap();

    assert_eq!(
        queued,
        vec![757],
        "only the bought id may download: {queued:?}"
    );
}

/// A second synthetic song joins the purchase catalog so the 5011
/// guard can tell a preserved song-table row from a rebuilt owned row.
fn two_song_purchase_game() -> ScreenGame {
    let mut game = native_purchase_game();
    let first = native_purchase_catalog_blob();
    let mut second = first[4..].to_vec();
    second[0..4].copy_from_slice(&758u32.to_le_bytes());
    second[108..113].copy_from_slice(b"Secnd");
    let mut blob = 2u32.to_le_bytes().to_vec();
    blob.extend_from_slice(&first[4..]);
    blob.extend_from_slice(&second);
    game.set_song_catalog(&o2jam_file::parse_ojn_list(&blob).unwrap());
    game.stage_music_shop_board(o2jam_net::play::MusicListAnswer {
        entries: [757, 999]
            .into_iter()
            .map(|id| o2jam_net::play::MusicListEntry {
                id,
                notes_ex: 0,
                notes_nx: 0,
                notes_hx: 0,
            })
            .collect(),
        free_music: false,
    });
    game
}

#[test]
fn tier_2_5011_rebuilds_owned_rows_without_clearing_the_song_table() {
    // Live caller chain: `main.rs::run_play` -> `OnlineSession::paint`
    // -> `poll_wire_at` -> `apply_waiting_frame` -> 5011 ->
    // `stage_music_purchase_completion` ->
    // `ScreenGame::apply_music_purchase_response`. The exe's
    // `0x560d70` (ev d864.4600…) resets the owned list once and never
    // clears the catalog: row 999 must vanish, catalog song 758 stays.
    let reply = native_purchase_reply();
    let (port, server) = payment_gateway(vec![(5011, reply.encode_body())]);
    let mut session = payment_session(two_song_purchase_game(), port);
    settle_payment(&mut session);
    let owned: Vec<u16> = session
        .game
        .music_shop_owned_rows()
        .iter()
        .map(|row| row.song_id)
        .collect();
    let catalog: Vec<u32> = session
        .game
        .select_songs()
        .iter()
        .map(|song| song.song_id)
        .collect();
    drop(session);
    server.join().unwrap();

    assert_eq!(owned, vec![757], "the owned list is rebuilt from the reply");
    assert_eq!(catalog, vec![757, 758], "the song table is never cleared");
}

#[test]
fn tier_2_4035_posts_one_ui_event_per_row_and_one_for_an_empty_list() {
    // Live caller chain: `main.rs::run_play` -> `OnlineSession::paint`
    // -> `poll_wire_at` -> `drain_waiting_chat` ->
    // `apply_acquire_music` -> `playing_wire_tests::observe`. The
    // `0x5598b0` pin (ev 6f2d.0208…) posts no caption: each event
    // carries (0x12, 4035, member, original_count); the empty answer
    // carries (0x12, 4035, 0, 0). The shell has no UI-event consumer,
    // so the generic test observation seam is the whole contract.
    use super::playing_wire_tests::{
        clear_observations, take_observations, PlayingWireObservation,
    };
    use o2jam_net::play::{AcquireMusic, MemberMusicState, MusicState};

    clear_observations();
    let acquired = AcquireMusic {
        members: vec![
            MemberMusicState {
                member_id: 0,
                state: MusicState::Ready,
            },
            MemberMusicState {
                member_id: 1,
                state: MusicState::Downloading,
            },
        ],
    };
    let empty = AcquireMusic {
        members: Vec::new(),
    };
    let (port, server) = payment_gateway(vec![
        (4035, acquired.encode_body()),
        (4035, empty.encode_body()),
    ]);
    let mut session = payment_session(waiting_game(), port);
    settle_payment(&mut session);
    let observed = take_observations();
    drop(session);
    server.join().unwrap();

    let events: Vec<(u32, u16, u8, u32)> = observed
        .iter()
        .filter_map(|step| match step {
            PlayingWireObservation::UiEvent(event) => Some(*event),
            _ => None,
        })
        .collect();
    assert_eq!(
        events,
        vec![(0x12, 4035, 0, 2), (0x12, 4035, 1, 2), (0x12, 4035, 0, 0)],
        "one event per acquired row, plus one for the empty answer"
    );
}

/// A gateway that records every C2S frame so a synthesized report-back
/// payload can be compared byte for byte with the exe pin.
type ReportedGateway = (
    u16,
    std::sync::mpsc::Receiver<(u16, Vec<u8>)>,
    thread::JoinHandle<()>,
);

fn recording_gateway() -> ReportedGateway {
    use std::sync::mpsc;

    let (sent, received) = mpsc::channel();
    let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream: TcpStream| {
        stream
            .set_read_timeout(Some(Duration::from_millis(20)))
            .unwrap();
        loop {
            let mut header = [0u8; HEADER_LEN];
            match stream.read_exact(&mut header) {
                Ok(()) => {}
                Err(error)
                    if matches!(error.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock) =>
                {
                    continue;
                }
                Err(_) => break,
            }
            let body_len = usize::from(u16::from_le_bytes([header[0], header[1]]));
            let mut body = vec![0u8; body_len.saturating_sub(HEADER_LEN)];
            if stream.read_exact(&mut body).is_err() {
                break;
            }
            let id = u16::from_le_bytes([header[2], header[3]]);
            sent.send((id, body)).unwrap();
        }
    });
    (port, received, server)
}

/// Live chain: main.rs::run_play -> menu_key(Confirm) -> flush_room_chat_action -> lobby_slash_command -> staged web target -> C2S 2017; exe web bridge SelectedUserNickName (docs/web-surfaces.md) and 2018/2019 codec handlers (ev_811250503815a12fda59fbdbb0f552039498d98008d7100a474e8b7664e88f34); seam.
#[test]
fn web_nickname_report_back_sends_the_staged_2017_body() {
    // #1150. Live caller chain: main.rs::run_play -> menu_key(Confirm)
    // -> OnlineSession::room_chat_took_enter -> flush_room_chat_action ->
    // ScreenGame::lobby_slash_command -> staged SelectedUserNickName ->
    // C2S 2017. Pin: docs/web-surfaces.md EventBridge nickname row.
    use o2jam_shell::screens::game::LobbyChat;

    let (port, received, server) = recording_gateway();
    let mut game = ScreenGame::new();
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    game.menu_key(MenuKey::Confirm, true);
    assert_eq!(game.screen(), Screen::Room);
    assert!(game.stage_web_whisper_target("WebPeer"));
    game.set_lobby_input(LobbyChat::Room, "hello");
    let mut session = payment_session(game, port);
    session.menu_key(MenuKey::Confirm, true);
    let (id, body) = received
        .recv_timeout(Duration::from_secs(2))
        .expect("the staged draft must send one whisper");
    drop(session);
    server.join().unwrap();

    let whisper = o2jam_net::rooms::SendWhisper::decode_body(&body).unwrap();
    assert_eq!(id, 2017);
    assert_eq!(whisper.recipient, "WebPeer");
    assert_eq!(whisper.content, "hello");
}

#[test]
fn web_cart_payload_packs_the_low_mid_and_first_mflag_byte() {
    // seam: the 0x1bbe payload is a pure three-byte codec with no
    // runtime caller beyond the report-back arm; the Tier 3 cart leg
    // walks the boot chain into that arm.
    use o2jam_shell::screens::side::WebCartAdd;

    let cash = WebCartAdd::from_page_properties("65537", "Cash").unwrap();
    let gem = WebCartAdd::from_page_properties("513", "Gem").unwrap();
    assert_eq!((cash.mid, cash.mflag), (1, b'C'));
    assert_eq!(cash.payload(), [1, 0, b'C']);
    assert_eq!(gem.payload(), [1, 2, b'G']);
    assert_eq!(WebCartAdd::from_payload(&gem.payload()), Some(gem));
    assert_eq!(cash.gem_priced(), Some(false));
    assert_eq!(gem.gem_priced(), Some(true));
    assert_eq!(
        WebCartAdd::from_page_properties("513", "X")
            .unwrap()
            .gem_priced(),
        None
    );
}

#[test]
fn web_cart_report_back_stages_only_the_two_pinned_flag_slots() {
    // Live caller chain: the native cart arm is driven from boot in
    // live_web_native_legs.rs; this guard pins the pure staging rule.
    // seam: no wire frame leaves the client on a 0x1bbe cart add.
    let mut game = ScreenGame::new();
    assert_eq!(game.music_shop_bag_count(), 0);
    let cash = game.stage_web_cart_add(&[7, 0, b'C']);
    let gem = game.stage_web_cart_add(&[8, 0, b'G']);
    let other = game.stage_web_cart_add(&[9, 0, b'X']);
    assert!(cash.is_some() && gem.is_some(), "C and G add bag rows");
    assert_eq!(other, None, "an unpinned flag stages nothing");
    assert_eq!(game.music_shop_bag_count(), 2);
}

/// FIXED TEST: exe `FUN_0057f510`/`FUN_0057f6c0` post `(0x12, 0x1bbd,
/// requested)` on every equal completed/requested navigation; the
/// `buttons.asp` literal only clears recognition flags. The Room
/// `0x1bbd` consumer `FUN_00490950` shows/focuses the browser host and
/// never writes the chat list. Evidence:
/// `ev_25965468194672efa326897e9918d363c4fd9374adc591d116ec84959eb236c5`.
#[test]
fn web_document_complete_payload_carries_requested_url_for_any_navigation() {
    // seam: the 0x12 / 0x1bbd notify body is the requested URL bytes;
    // the Tier 3 navigation leg walks the boot chain into the same arm.
    use o2jam_shell::screens::game::{
        WebDocumentNotify, BILLING_BUTTONS_URL_SUFFIX, WEB_NOTIFY_DOCUMENT_COMPLETE,
        WEB_NOTIFY_TYPE,
    };

    let url = "http://game1.o2jam.com/billing/imsi/buttons.asp";
    assert_eq!(BILLING_BUTTONS_URL_SUFFIX, "billing/imsi/buttons.asp");
    let notice = WebDocumentNotify::from_completed_url(url).unwrap();
    assert_eq!(WEB_NOTIFY_TYPE, 0x12);
    assert_eq!(WEB_NOTIFY_DOCUMENT_COMPLETE, 0x1bbd);
    assert_eq!(notice.payload(), url.as_bytes());
    assert!(
        WebDocumentNotify::from_completed_url("http://x/payment_input.aspx").is_some(),
        "non-billing complete navigations still post 0x1bbd"
    );
    assert!(
        WebDocumentNotify::from_navigation(
            "http://game1.o2jam.com/billing/imsi/buttons.asp",
            "http://game1.o2jam.com/billing/imsi/buttons.asp?next=1",
        )
        .is_some(),
        "the completed address is a case-insensitive prefix of the requested one"
    );
    assert!(
        WebDocumentNotify::from_navigation(
            "http://game1.o2jam.com/other.asp",
            "http://game1.o2jam.com/billing/imsi/buttons.asp",
        )
        .is_none(),
        "a different completed address posts nothing"
    );

    game_stages_document_notice(url);
}

fn game_stages_document_notice(url: &str) {
    let mut game = ScreenGame::new();
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    game.menu_key(MenuKey::Confirm, true);
    let rows_before = game.room_chat().len();
    assert_eq!(game.stage_web_document_complete(url).unwrap().url(), url);
    assert_eq!(game.last_web_document_url(), Some(url));
    assert_eq!(
        game.room_chat().len(),
        rows_before,
        "Room 0x1bbd shows the host and never appends a chat row"
    );
}

// --- #1143: one native charge flow for five publisher cash hosts -----
//
// exe pin: `0x45e010` / files `0x2466d0`-`0x2467b8`, ev_c0173d8….
// The host-selection condition is OPEN. Our window arm takes the
// publisher explicitly; no URL is fetched and no wire frame is sent.

use o2jam_shell::screens::messenger::{
    cash_charge_publisher_for_ui_event, BillingWebEvent, BillingWebHandle, CashBillPublisher,
    CASH_BILL_UI_EVENT,
};

/// Hosts named by the story's five URL literals, independent of the
/// merged table so a wrong table order cannot pass this guard.
const PINNED_CASH_HOSTS: [&str; 5] = [
    "o2jam.monawa.com",
    "o2jam.gameangel.com",
    "o2jam.gameon.nate.com",
    "o2jam.pdbox.co.kr",
    "o2jam.nopp.co.kr",
];
/// Shared path of all five cash-bill literals at files `0x2466d0`-`0x2467b8`.
const PINNED_CASH_PATH: &str = "client/cash_bill/index.phtml";
/// Short publisher names named by story #1143.
const PINNED_PUBLISHER_KEYS: [&str; 5] = ["monawa", "gameangel", "gameon.nate", "pdbox", "nopp"];

/// One recorded client-opcode list from a charge gateway arm.
type ChargeWire = (u16, Receiver<Vec<u16>>, thread::JoinHandle<()>);

/// A gateway with no scripted answer: the charge pin (#429) is a
/// negative wire claim, so the arm records and sends nothing.
fn cash_charge_gateway() -> ChargeWire {
    let (wire_tx, wire_rx) = mpsc::channel();
    let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream: TcpStream| {
        stream
            .set_read_timeout(Some(Duration::from_millis(20)))
            .unwrap();
        let mut sent = Vec::new();
        while let Some(frame) = read_purchase_frame(&mut stream) {
            sent.push(frame.id);
        }
        wire_tx.send(sent).unwrap();
    });
    (port, wire_rx, server)
}

/// Drive one recorded charge arm through the pinned `0x12` window
/// event and the explicit publisher the caller supplies.
fn cash_charge_arm(publisher: CashBillPublisher) -> (Vec<BillingWebEvent>, Vec<u16>) {
    let (port, wire, server) = cash_charge_gateway();
    let mut session = payment_session(payment_game(), port);
    let mut handle = BillingWebHandle::with_handle(90);
    let selected = cash_charge_publisher_for_ui_event(CASH_BILL_UI_EVENT, publisher)
        .expect("0x12 arms cash charge");
    let steps = handle.rebuild_cash_bill_charge(selected, "1143", 91);
    paint_payment_frame(&mut session);
    drop(session);
    let sent = wire.recv_timeout(Duration::from_secs(5)).unwrap();
    server.join().unwrap();
    (steps, sent)
}

/// OPEN DEVIATION: `0x45e010` is the entry of `FUN_0045e010`, which
/// switches on `DAT_00768b7c` cases `0..4` to select the five hosts.
/// The unresolved input is the writer/value of `DAT_00768b7c`
/// (`ev_1b9fe2e8509aae71cea62249ba368f88c455fcd92fa6791b462e5e301835bbf8`).
#[test]
fn tier_2_all_five_publisher_cash_bill_charges_share_one_native_flow() {
    // Live caller chain:
    //   main.rs::run_play -> connect::connect_and_login_with_transport
    //   -> window hub 0x5a5190 (`WM_APP+0x32`, UI event 0x12) ->
    //   cash_charge_publisher_for_ui_event(publisher) ->
    //   BillingWebHandle::rebuild_cash_bill_charge -> ClosedPrevious then
    //   Mounted with the publisher host and shared cash-bill path.
    // One scripted-gateway arm runs per publisher; none has a scripted
    // reply because the charge path is wire-quiet (#429).
    for (index, publisher) in CashBillPublisher::ALL.into_iter().enumerate() {
        let expected_host = PINNED_CASH_HOSTS[index];
        assert_eq!(publisher.host(), expected_host);
        assert_eq!(publisher.key(), PINNED_PUBLISHER_KEYS[index]);

        let (steps, sent) = cash_charge_arm(publisher);
        let mounted = steps
            .last()
            .and_then(|step| match step {
                BillingWebEvent::Mounted { request, .. } => Some(request),
                BillingWebEvent::ClosedPrevious(_) => None,
            })
            .expect("a charge arm mounts one page");
        assert_eq!(
            mounted.target,
            format!("http://{expected_host}/{PINNED_CASH_PATH}?"),
            "publisher {publisher:?} must use its pinned host and path literal"
        );
        assert_eq!(
            mounted.body.as_deref(),
            Some("USER_INDEX_ID=1143"),
            "the charge index travels in the form body"
        );
        assert_eq!(steps.first(), Some(&BillingWebEvent::ClosedPrevious(90)));
        assert!(sent.is_empty(), "a charge arm sends no game wire");
    }
}

/// OPEN DEVIATION: the cash-charge selector labels the unresolved
/// `DAT_00768b7c` writer/value open (`FUN_0045e010` switches on it;
/// `ev_1b9fe2e8509aae71cea62249ba368f88c455fcd92fa6791b462e5e301835bbf8`).
#[test]
fn tier_2_native_cash_charge_selector_is_explicit_and_labels_the_exe_gate_open() {
    // seam: `FUN_0045e010` switches on `DAT_00768b7c` cases 0..4, but
    // the writer/value of `DAT_00768b7c` is OPEN (#1143), so the
    // selector contract is the whole claim. The window arm may only
    // pass through a publisher supplied by our flow; no exe gate is
    // inferred from a UI-event code or a host table.
    let nopp = CashBillPublisher::Nopp;
    assert_eq!(
        cash_charge_publisher_for_ui_event(CASH_BILL_UI_EVENT, nopp),
        Some(nopp)
    );
    assert_eq!(cash_charge_publisher_for_ui_event(0x13, nopp), None);

    let provenance = CashBillPublisher::selector_provenance();
    assert!(
        provenance.contains("FUN_0045e010"),
        "the selector must name the recovered exe switch: {provenance}"
    );
    assert!(
        provenance.contains("DAT_00768b7c"),
        "the selector must name the switched global: {provenance}"
    );
    assert!(
        provenance.contains("no default"),
        "another global word adds no host: {provenance}"
    );
}

// --- #1147: native Jamcard purchase/check surface ----------------------
//
// exe pin: `FUN_004f4bd0` (VA `0x4f4bd0`, file `0xf4bd0`) appends the
// shared `USER_INDEX_ID` key and the account index to the
// `client/jamcard.asp` literal (`VA 0x64b87c` / file `0x24b87c`), and
// `FUN_004f4ac0` (VA `0x4f4ac0`) names that page for Payment2 control
// `0x1e20200a`. No `ajax` literal and no `Crypt*` import exists in the
// image, so the page-side purchase/check parameters stay OPEN.

use o2jam_shell::screens::messenger::{jamcard_host_arm, JamcardHostArm, JAMCARD_PAGE_SELECTOR};

/// Opcode list a scripted Jamcard gateway recorded while the arm ran.
type JamcardWire = (Receiver<Vec<u16>>, thread::JoinHandle<()>);

/// A gateway with no scripted answer: the Jamcard arm is wire-quiet,
/// so the recording socket is the whole witness.
fn jamcard_gateway() -> (u16, JamcardWire) {
    let (wire_tx, wire_rx) = mpsc::channel();
    let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream: TcpStream| {
        stream
            .set_read_timeout(Some(Duration::from_millis(20)))
            .unwrap();
        let mut sent = Vec::new();
        while let Some(frame) = read_purchase_frame(&mut stream) {
            sent.push(frame.id);
        }
        wire_tx.send(sent).unwrap();
    });
    (port, (wire_rx, server))
}

/// Drive one Jamcard page arm through the Payment2 control code on a
/// real scripted-gateway session.
fn jamcard_arm_through_session(
    user_index: &str,
) -> (
    Option<o2jam_shell::screens::messenger::BillingWebPage>,
    Option<String>,
    Vec<u16>,
) {
    const APP_UI_EVENT: u32 = 0x232;
    use o2jam_shell::screens::messenger::{CASH_BILL_UI_EVENT, EXE_SCENE_ROOM};
    let (port, (wire, server)) = jamcard_gateway();
    let mut game = ScreenGame::new();
    game.stage_native_web_ui_event(CASH_BILL_UI_EVENT, EXE_SCENE_ROOM)
        .expect("0x12 stores a web host handle");
    let mut session = payment_session(game, port);
    let page = session.game_mut().open_payment2_native_page(
        APP_UI_EVENT,
        o2jam_shell::screens::sheet_controls::payment2::JAMCARD_CODE,
        user_index,
    );
    let url = session
        .game_mut()
        .jamcard_check()
        .map(|check| check.url().to_owned());
    paint_payment_frame(&mut session);
    drop(session);
    let sent = wire.recv_timeout(Duration::from_secs(5)).unwrap();
    server.join().unwrap();
    (page, url, sent)
}

#[test]
fn tier_2_jamcard_page_arm_keeps_the_exe_parameter_shape_and_is_wire_quiet() {
    // Live caller chain:
    //   main.rs::run_play -> connect::connect_and_login_with_transport
    //   -> ScreenGame::stage_native_web_ui_event(0x12) ->
    //   window.rs::jamcard_host_arm (state 13, selector 0) ->
    //   ScreenGame::stage_jamcard_host -> JamcardCheck::new ->
    //   paint_jamcard_check_surface. One scripted gateway arm, no
    //   scripted reply: the exe's Jamcard page open sends no opcode.
    use o2jam_shell::screens::messenger::BillingWebPage;

    let (page, url, sent) = jamcard_arm_through_session("1147");
    assert_eq!(page, Some(BillingWebPage::JamCard));
    assert_eq!(
        jamcard_host_arm(0x232, 13, JAMCARD_PAGE_SELECTOR, true),
        JamcardHostArm::OpenNativeCheck
    );
    assert_eq!(
        url.as_deref(),
        Some("http://game1.o2jam.com/client/jamcard.asp?USER_INDEX_ID=1147"),
        "the navigation must be the page literal, the shared key and the index text"
    );
    assert!(
        sent.is_empty(),
        "the Jamcard page open sends no game wire; got {sent:?}"
    );
}

// --- Purchased song completion (#520) ----------------------------------
//
// The exe send site for 5012 stays OPEN (`docs/music-availability.md` §5:
// no `SetID` ctor store of `0x1394` was found). These guards pin OUR
// local completion contract only: a confirmed cart download is promoted,
// announces its song id once, and comes back selectable/startable.

/// A throwaway local mirror: the source chart is present, the install's
/// `Music` folder starts without it. No archive or network is touched.
fn purchased_chart_dirs(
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
    std::fs::write(source.join("o2ma757.ojn"), b"synthetic chart").expect("synthetic chart file");
    (root, music, source)
}

/// A Room-side Music Shop board: the live cart buy is reached from the
/// Room tab, not from Waiting, so the completion pump must run there.
fn room_purchase_game() -> ScreenGame {
    let donor = native_purchase_game();
    let placements = donor.staged_side_placements().to_vec();
    let mut game = ScreenGame::new();
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    game.menu_key(MenuKey::Confirm, true);
    assert_eq!(game.screen(), Screen::Room);
    game.set_song_catalog(&o2jam_file::parse_ojn_list(&native_purchase_catalog_blob()).unwrap());
    game.stage_music_shop_prices(&[o2jam_file::OjnMidParamEntry {
        song_id: 757,
        param_a: 0,
        param_b: 40,
        anchor: o2jam_file::OJN_MID_TABLE3_ANCHOR,
    }]);
    game.set_myroom_character(CharacterInfo {
        gem: 500,
        o2_cash: 500,
        music_cash: 500,
        item_cash: 500,
        ..CharacterInfo::default()
    });
    game.load_side_scene(placements, std::collections::HashMap::new());
    assert!(game.visit_side(SideScreen::MusicShop));
    game.set_installed_music(Some(o2jam_file::installed_music(["o2ma001.ojn"])));
    game
}

#[test]
fn tier_2_a_purchased_song_promotes_once_and_sends_one_5012_with_its_id() {
    // Live caller chain (scripted-gateway arm of `main.rs::run_play`):
    //   OnlineSession::paint -> poll_wire_at -> flush_music_buy ->
    //   C2S 5010 -> S2C 5011 -> stage_music_purchase_completion ->
    //   ScreenGame::begin_music_download -> MusicDownload::enqueue ->
    //   OnlineSession::poll_music_downloads ->
    //   ScreenGame::pump_music_downloads -> MusicDownload::pump ->
    //   ScreenGame::set_installed_music -> C2S 5012.
    // Exe `FUN_0047d030` (ev_b1f7c796d689ba01eb9a7c277a4e38ca84c0cf5a0f8eea4ffde0abd94b02fb1f)
    // sets catalog row `+0x12c = 1` and `+0x15c |= 8` on completion in mode
    // 0/1, and sends 5012 only in state 5 (Waiting) with `+0x4fc == 0`.
    let (root, music, source) = purchased_chart_dirs("recomp2jam-purchase-complete");
    let (port, wire, server) = native_purchase_gateway(false);
    let mut game = room_purchase_game();
    game.set_music_download_dirs(music.clone(), Some(source.clone()));
    let mut session = payment_session(game, port);
    session.ingest_snapshot(&InputSnapshot::click_at(350, 160));
    session.ingest_snapshot(&InputSnapshot::click_at(424, 529));
    for _ in 0..12 {
        paint_payment_frame(&mut session);
        thread::sleep(Duration::from_millis(2));
        if session
            .game
            .select_songs()
            .iter()
            .any(|song| song.song_id == 757 && song.installed)
        {
            break;
        }
    }
    let installed = session
        .game
        .select_songs()
        .iter()
        .find(|song| song.song_id == 757)
        .map(|song| song.installed);
    let startable = session.game.start_gate_verdict() == StartGateVerdict::Startable;
    let waiting_notice = session.game.waiting_notice();
    let queued = session.game.music_download().requests().len();
    let mark = session
        .game
        .catalog_download_mark(757)
        .expect("catalog row 757 marked on completion");
    assert_eq!(mark.0, 1);
    assert_ne!(mark.1 & 8, 0);
    let sent_a: Vec<(u16, Vec<u8>)> = wire.try_iter().collect();
    drop(session);
    server.join().unwrap();
    let ids_a: Vec<u16> = sent_a.iter().map(|(id, _)| *id).collect();
    assert_eq!(
        ids_a,
        vec![5015, 5010],
        "no 5012 outside state 5: {ids_a:?}"
    );

    // Fresh phase-B session in Waiting (state 5) with open-blocking server
    // reader (`native_purchase_gateway` closes after 20 ms quiet).
    let (b_tx, b_rx) = mpsc::channel();
    let (b_port, b_server) = o2jam_net::testing::fake_gateway(move |mut stream: TcpStream| {
        while let Some(frame) = read_purchase_frame(&mut stream) {
            let _ = b_tx.send((frame.id, frame.payload));
        }
    });
    let mut game_b = room_purchase_game();
    game_b.set_music_download_dirs(music.clone(), Some(source));
    let mut session_b = payment_session(game_b, b_port);
    assert!(session_b.game.enter_screen(o2jam_shell::Screen::Waiting));
    session_b
        .game
        .set_song_catalog(&o2jam_file::parse_ojn_list(&native_purchase_catalog_blob()).unwrap());
    assert!(session_b.game.begin_music_download(757));
    let mut sent_b: Vec<(u16, Vec<u8>)> = Vec::new();
    for _ in 0..40 {
        paint_payment_frame(&mut session_b);
        for item in b_rx.try_iter() {
            sent_b.push(item);
        }
        if sent_b.iter().any(|(id, _)| *id == 5012) && !session_b.game.music_download().is_running()
        {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    drop(session_b);
    b_server.join().unwrap();
    let ids: Vec<u16> = sent_b.iter().map(|(id, _)| *id).collect();
    let completions: Vec<&Vec<u8>> = sent_b
        .iter()
        .filter_map(|(id, body)| (*id == 5012).then_some(body))
        .collect();
    let promoted = music.join("o2ma757.ojn").exists();
    let staged = music.join("Temp").join("o2ma757.ojn").exists();

    assert_eq!(
        ids,
        vec![4038, 5012],
        "Waiting state 5 sends 4038 progress then one 5012 announce: {ids:?}"
    );
    // Exe FUN_0047d030 sends u16(song_id | 0x8000) in 5012.
    assert_eq!(
        completions,
        vec![&vec![0xF5, 0x82]],
        "the 5012 body is the bought u16 song id with 0x8000 set"
    );
    assert!(
        promoted && !staged,
        "the chart must land in Music, not Temp"
    );
    assert_eq!(installed, Some(true), "the bought song must read installed");
    assert!(startable, "a completed download must not block START");
    assert_eq!(
        waiting_notice, None,
        "the wait-for-download caption must clear on completion"
    );
    assert_eq!(queued, 0, "the completed request must leave the queue");
    let _ = std::fs::remove_dir_all(&root);
}
