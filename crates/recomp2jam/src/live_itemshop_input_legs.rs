//! Tier 3 live-input legs for the Item Shop chrome gaps (#916).
//!
//! Every leg boots through `connect::connect_and_login_with_transport`,
//! walks Room -> Item Shop with pointer snapshots, presses a `.bnd`-
//! paired control and asserts the painted or wire outcome. Missing
//! `install-root` skips the leg cleanly (CI has no game data). The
//! static spec is `docs/parity/itemshop-live-input-statics.md`; the
//! second wave adds gift confirm, the theme arrows and static BACK.

#[cfg(test)]
mod live_itemshop_input_tests {
    use crate::live_leg_support::*;

    use std::sync::mpsc::{Receiver, RecvTimeoutError};
    use std::time::Duration;

    use o2jam_net::shop::{EnterShop, RefreshBag, SyncItemPurchasePrefix, SyncItemPurchaseWallets};
    use o2jam_net::{wallet::StartPayment, EmptyMessage, Frame};
    use o2jam_render::{Rect, NATIVE_HEIGHT, NATIVE_WIDTH};
    use o2jam_shell::screens::sheet_controls::shopping_bag_add::{
        SHOPPING_BAG_ADD_CANCEL_CODE, SHOPPING_BAG_ADD_CASH_CODE, SHOPPING_BAG_ADD_GEMPRICE_CODE,
        SHOPPING_BAG_ADD_GEM_CODE, SHOPPING_BAG_ADD_ITEMNAME_CODE,
    };
    use o2jam_shell::screens::side::{
        shop_action_at_on_board, CheckoutMode, CheckoutNotice, ItemPurchaseKind, ShopAction,
        ShopChromeNotice, ShopGender, ShopMessengerNotice, ShopMessengerState, ShopRefresh,
        SideScreen, SHOP_BAGSORT_CODE, SHOP_BOY_CODE, SHOP_CART_LEFT_CODE,
        SHOP_CART_PAGE_CUR_ONES_CODE, SHOP_CART_PAGE_TOT_ONES_CODE, SHOP_CART_RIGHT_CODE,
        SHOP_CART_ROWS, SHOP_CART_TOGGLE_FIRST_CODE, SHOP_CHARGE_MONEY_CODE, SHOP_CHILD_ORIGIN_Y,
        SHOP_CONFERENCE_CODE, SHOP_GIFTITEM_CODE, SHOP_GIRL_CODE, SHOP_ITEMBUY_FIRST_CODE,
        SHOP_ITEMVACATE_CODE, SHOP_MESSENGER_CODE, SHOP_PLANET_DOWN_CODE, SHOP_PLANET_LAST_INDEX,
        SHOP_PLANET_UP_CODE, SHOP_ROWS_PER_SCROLL_VALUE, SHOP_SCROLL_AUTHORED_SPAN,
        SHOP_SCROLL_CODE, SHOP_SCROLL_FORWARD_X_BIAS, SHOP_SCROLL_LEFT_CODE,
        SHOP_SCROLL_RANGE_LEAD, SHOP_SCROLL_RIGHT_CODE, SHOP_SCROLL_THUMB_CODE,
        SHOP_SCROLL_TRACK_CODE, SHOP_SETITEM_CARD_FIRST_CODE, SHOP_STATIC_BACK_CODE,
    };
    use o2jam_shell::{GameLoop, InputSnapshot, Screen};

    use crate::{install_root, session::OnlineSession};

    /// Room top tab `IDC_BUTTON_SROOM_ITEMSHOP` (`0x13200008`).
    const ROOM_ITEMSHOP_CODE: u32 = 0x1320_0008;

    /// Wait for one opcode with a deadline: a missed dispatch must
    /// fail an assertion, never park the test binary on `recv`.
    fn wait_for_live_opcode(reports: &Receiver<Frame>, opcode: u16, name: &str) -> Option<Vec<u8>> {
        loop {
            match reports.recv_timeout(Duration::from_secs(5)) {
                Ok(frame) if frame.id == opcode => return Some(frame.payload),
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => {
                    eprintln!("{name} did not reach the gateway within 5s");
                    return None;
                }
                Err(RecvTimeoutError::Disconnected) => {
                    panic!("gateway closed before {name}")
                }
            }
        }
    }

    /// Wait for the 5006 entry with a deadline: a missed dispatch
    /// must fail the guard, never park the test binary on `recv`.
    fn wait_for_shop_entry(reports: &Receiver<Frame>) {
        loop {
            match reports.recv_timeout(Duration::from_secs(5)) {
                Ok(frame) if frame.id == EnterShop::COMMAND => {
                    assert!(frame.payload.is_empty(), "shop entry sends empty 5006");
                    return;
                }
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => {
                    panic!("Room ITEMSHOP must queue empty 5006 within 5s")
                }
                Err(RecvTimeoutError::Disconnected) => {
                    panic!("gateway closed before the shop entry frame")
                }
            }
        }
    }

    /// Boot through the same gateway and pointer path as `main.rs`,
    /// then mount the Item Shop side with its installed goods.
    fn boot_item_shop() -> (OnlineSession, LiveLegGateway) {
        boot_item_shop_with_record_gender(None)
    }

    /// Same boot with a character record staged before the shop entry,
    /// the way `main.rs::stage_online_identity` hands the fetched 2001
    /// character to `set_myroom_character`. The shop entry copies that
    /// record's gender byte (`FUN_004984d0`, VA `0x4986c4`).
    fn boot_item_shop_with_record_gender(
        record_gender: Option<o2jam_net::Gender>,
    ) -> (OnlineSession, LiveLegGateway) {
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        if let Some(gender) = record_gender {
            let mut hero = o2jam_net::CharacterInfo {
                nickname: "Tester".to_owned(),
                level: 12,
                ..o2jam_net::CharacterInfo::default()
            };
            hero.gender = gender;
            session.game_mut().set_myroom_character(hero);
        }
        if let Some(source) = o2jam_shell::read_installed_avatar(&install_root()) {
            session
                .game_mut()
                .set_decoded_avatar_source(&source)
                .stage_exe_item_shop_catalog(source.table());
        }
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let (x, y) = staged_code_centre(&mut session, Screen::Room, ROOM_ITEMSHOP_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        drop(paint_frame(&mut session));
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "the staged Room ITEMSHOP tab mounts the shop side"
        );
        wait_for_shop_entry(&gateway.reports);
        (session, gateway)
    }

    /// The gender face the next press resolves to (pinned arm rule).
    fn eligible_gender(session: &mut OnlineSession) -> Option<u32> {
        session
            .game_mut()
            .shop_gender()
            .map(ShopGender::eligible_button)
    }

    /// One staged control rect from the mounted side board or dialog.
    fn staged_rect(session: &mut OnlineSession, code: u32) -> Rect {
        session
            .game_mut()
            .staged_side_control_rect(code)
            .unwrap_or_else(|| panic!("the mounted side board has no control {code:#x}"))
    }

    /// Press a staged shop control. Priced row buttons answer at the
    /// exe's child origin; every other control answers at its rect.
    fn click_staged(session: &mut OnlineSession, code: u32, y_offset: i32) {
        let rect = staged_rect(session, code);
        let (x, y) = rect_centre(Rect {
            y: rect.y.saturating_add(y_offset),
            ..rect
        });
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
    }

    /// One native frame at an explicit paint clock, so a loaded
    /// scheduler cannot move the assert between two frames.
    fn frame_at(session: &mut OnlineSession, now_ms: u64) -> Vec<u32> {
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

    /// Count pixels a staged cell rewrote between two frames.
    fn changed_pixels(before: &[u32], after: &[u32], rect: Rect) -> usize {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let top = usize::try_from(rect.y).expect("rect top fits usize");
        let left = usize::try_from(rect.x).expect("rect left fits usize");
        let rows = usize::try_from(rect.h).expect("rect height fits usize");
        let columns = usize::try_from(rect.w).expect("rect width fits usize");
        (top..top + rows)
            .flat_map(|y| (left..left + columns).map(move |x| y * width + x))
            .filter(|index| before[*index] != after[*index])
            .count()
    }

    /// Count bright TEXT ink inside one staged digit cell.
    fn white_ink(frame: &[u32], rect: Rect) -> usize {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let top = usize::try_from(rect.y).expect("rect top fits usize");
        let left = usize::try_from(rect.x).expect("rect left fits usize");
        let rows = usize::try_from(rect.h).expect("rect height fits usize");
        let columns = usize::try_from(rect.w).expect("rect width fits usize");
        (top..top + rows)
            .flat_map(|y| (left..left + columns).map(move |x| y * width + x))
            .filter(|index| {
                let pixel = frame[*index];
                (pixel >> 16) & 0xff >= 180 && (pixel >> 8) & 0xff >= 180 && pixel & 0xff >= 180
            })
            .count()
    }

    /// `0x14200004` CHARGEMONEY. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP) ->
    ///   ScreenGame::click_shop -> shop_action_at_on_board ->
    ///   ShopAction::OpenCashCharge -> visit_side(Payment) ->
    ///   paint_side -> paint_cash_charge_frame.
    /// The staged web client must paint the b8 dark pixels and the
    /// press must add no shop frame. Archives absent -> skip cleanly.
    /// OPEN DEVIATION (capture-pinned): exe `FUN_00499760` case
    /// `0x14200004` only posts the type-`0x12` busy notice on
    /// `FUN_00556680(0) == 0` (`ev_cce9620b94851a0d2473106dec4f6eb062f52eb24d180de57ed1d1cfcc1dd5ec`);
    /// the state switch to Payment and the b8 web-chrome pixels come
    /// from the qualified capture, not a static arm. Next evidence
    /// step: stopped-state read of `FUN_00556680`'s argument and list
    /// at the plate press.
    #[test]
    fn tier3_live_itemshop_charge_plate_paints_the_b8_web_chrome_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_charge_plate_paints_the_b8_web_chrome_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        let charge_rect = staged_rect(&mut session, SHOP_CHARGE_MONEY_CODE);
        assert!(charge_rect.w > 0 && charge_rect.h > 0);
        while gateway.reports.try_recv().is_ok() {}

        let (x, y) = rect_centre(charge_rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Payment),
            "the staged charge rect leaves the shop for the Cash Charge view"
        );
        assert!(
            session.game_mut().cash_charge_art_staged(),
            "the live boot stages the b8 dialog figures before the press"
        );
        let after = frame_at(&mut session, 20_000);
        // Pinned b8 pack: the web client's centre is RGB (25,24,25)
        // and its left neighbour is chrome, not client. The client is
        // staged by the live boot; this guard only reads the paint.
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let client = after[300 * width + 400];
        let channels = [(client >> 16) as u8, (client >> 8) as u8, client as u8];
        for (painted, captured) in channels.into_iter().zip([25, 24, 25]) {
            assert!(
                painted.abs_diff(captured) <= 1,
                "the staged Cash Charge client must ink the b8 pixels: {channels:?}"
            );
        }
        assert_ne!(
            after[300 * width + 180],
            client,
            "the staged frame chrome borders the web client"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the charge plate sends no shop frame"
        );
        finish(session, gateway.server);
    }

    /// `0x14200005` ITEMVACATE. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP) ->
    ///   ScreenGame::click_shop -> shop_action_at_on_board ->
    ///   ShopAction::VacateItem -> ShopState::apply_action ->
    ///   ShopChromeNotice::VacateItem(type 2).
    /// The unconfirmed ordinary item branch must post the notice with
    /// no wire frame. Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_vacate_posts_the_type_two_notice_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_vacate_posts_the_type_two_notice_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        let rect = staged_rect(&mut session, SHOP_ITEMVACATE_CODE);
        assert!(rect.w > 0 && rect.h > 0);
        while gateway.reports.try_recv().is_ok() {}

        let (x, y) = rect_centre(rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        let notice = session.game_mut().shop_chrome_notice();
        assert!(
            matches!(notice, Some(ShopChromeNotice::VacateItem(_))),
            "the vacate rect posts the ordinary item notice: {notice:?}"
        );
        assert_eq!(
            notice.map(|entry| entry.notice_type()),
            Some(2),
            "the ordinary branch uses the exe's type-2 notice"
        );
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "vacate stays on the shop board"
        );
        drop(frame_at(&mut session, 20_000));
        assert!(
            observed(&gateway.reports).is_empty(),
            "the vacate notice sends no wire frame"
        );
        finish(session, gateway.server);
    }

    /// `0x14200072` / `0x14200073` MYCART_LEFT / MYCART_RIGHT.
    /// Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (ITEMBUY rows and both pager rects) ->
    ///   ScreenGame::click_shop -> ShopAction::CartPrev / CartNext ->
    ///   ShopState::apply_action -> ShopState::shop_cart_page ->
    ///   paint_side -> paint_shop_cart -> cart_pager_digits.
    /// Both arrows must step the staged page digit and send nothing.
    /// Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_cart_arrows_step_the_staged_pager_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_cart_arrows_step_the_staged_pager_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        let cur_ones = staged_rect(&mut session, SHOP_CART_PAGE_CUR_ONES_CODE);
        let tot_ones = staged_rect(&mut session, SHOP_CART_PAGE_TOT_ONES_CODE);
        for slot in 0..6 {
            click_staged(
                &mut session,
                SHOP_ITEMBUY_FIRST_CODE + slot,
                SHOP_CHILD_ORIGIN_Y,
            );
        }
        assert_eq!(session.game_mut().shop_cart().len(), 6);
        assert_eq!(session.game_mut().shop_cart_pages(), 2);
        assert_eq!(session.game_mut().shop_cart_page(), 0);
        while gateway.reports.try_recv().is_ok() {}
        let first_page = frame_at(&mut session, 20_000);
        assert!(
            white_ink(&first_page, cur_ones) > 0,
            "the current-page digit must ink before any pager press"
        );

        click_staged(&mut session, SHOP_CART_RIGHT_CODE, 0);
        assert_eq!(
            session.game_mut().shop_cart_page(),
            1,
            "the staged RIGHT rect advances the cart page"
        );
        let second_page = frame_at(&mut session, 40_000);
        assert!(
            changed_pixels(&first_page, &second_page, cur_ones) > 0,
            "RIGHT must re-ink the staged current-page digit"
        );
        assert_eq!(
            white_ink(&second_page, tot_ones),
            white_ink(&first_page, tot_ones),
            "the total-page digit stays two across a page turn"
        );

        click_staged(&mut session, SHOP_CART_LEFT_CODE, 0);
        assert_eq!(
            session.game_mut().shop_cart_page(),
            0,
            "the staged LEFT rect steps the cart page back"
        );
        let back = frame_at(&mut session, 60_000);
        assert!(
            changed_pixels(&second_page, &back, cur_ones) > 0,
            "LEFT must re-ink the staged current-page digit"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "neither pager arrow sends a wire frame"
        );
        finish(session, gateway.server);
    }

    /// `0x14200002` static BACK. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP) ->
    ///   ScreenGame::click_shop -> shop_action_at_on_board ->
    ///   ShopAction::BackToLobby -> ScreenGame::leave_side ->
    ///   PendingOutbox::pending_exit_shop -> OnlineSession::paint ->
    ///   flush_exit_shop -> C2S 5007.
    /// The exe's virtual `0x138f` is the same opcode. Archives absent
    /// -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_static_back_sends_the_empty_5007_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_static_back_sends_the_empty_5007_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        let back_rect = staged_rect(&mut session, SHOP_STATIC_BACK_CODE);
        assert!(back_rect.w > 0 && back_rect.h > 0);
        while gateway.reports.try_recv().is_ok() {}

        let (x, y) = rect_centre(back_rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().side(),
            None,
            "the staged static BACK rect leaves the shop board"
        );
        drop(paint_frame(&mut session));
        let body = wait_for_live_opcode(
            &gateway.reports,
            o2jam_net::shop::ExitShop::COMMAND,
            "C2S 5007 Item Shop BACK",
        );
        assert_eq!(body, Some(Vec::new()), "Item Shop BACK sends an empty 5007");
        finish(session, gateway.server);
    }

    /// `0x14200071` GIFTITEM. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (ITEMBUY row, GIFTITEM) ->
    ///   ScreenGame::click_shop -> ShopAction::GiftCart ->
    ///   ScreenGame::run_checkout(CheckoutMode::Gift) ->
    ///   ShopState::approve_checkout -> PendingOutbox::pending_start_payment
    ///   -> OnlineSession::paint -> flush_start_payment -> C2S 5015.
    /// The staged wallet and price are wire-shaped inputs, not a staged
    /// verdict. Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_gift_confirm_sends_the_empty_5015_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_gift_confirm_sends_the_empty_5015_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        let gift_rect = staged_rect(&mut session, SHOP_GIFTITEM_CODE);
        assert!(gift_rect.w > 0 && gift_rect.h > 0);
        click_staged(&mut session, SHOP_ITEMBUY_FIRST_CODE, SHOP_CHILD_ORIGIN_Y);
        let item_id = *session
            .game_mut()
            .shop_cart()
            .first()
            .expect("the staged row enters the cart");
        session.game_mut().stage_item_gem_price(item_id, 25);
        session.game_mut().stage_checkout_bag_capacity(150);
        session
            .game_mut()
            .apply_shop_purchase_prefix(&SyncItemPurchasePrefix {
                gem: i32::MAX,
                point: 0,
                o2_cash: i32::MAX,
                cash_point: i32::MAX,
            });
        session
            .game_mut()
            .apply_shop_purchase_wallets(&SyncItemPurchaseWallets {
                music_cash: i32::MAX,
                item_cash: i32::MAX,
            });
        assert_eq!(session.game_mut().shop_cart().len(), 1);
        while gateway.reports.try_recv().is_ok() {}

        let (x, y) = rect_centre(gift_rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().shop_payment_mode(),
            Some(CheckoutMode::Gift),
            "the staged GIFTITEM rect takes the gift ladder"
        );
        drop(paint_frame(&mut session));
        let body = wait_for_live_opcode(
            &gateway.reports,
            StartPayment::COMMAND,
            "C2S 5015 Item Shop gift",
        );
        assert_eq!(
            body,
            Some(Vec::new()),
            "the gift ladder sends an empty 5015"
        );
        finish(session, gateway.server);
    }

    /// `0x14200008` / `0x14200009` PLANET_UP / PLANET_DOWN. Live
    /// caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (both planet arrow rects) ->
    ///   ScreenGame::click_shop -> ShopAction::PlanetUp / PlanetDown ->
    ///   ShopState::apply_action -> shop_next_planet_index.
    /// The exe wraps 1 to 12 on UP and 12 to 1 on DOWN. Archives absent
    /// -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_planet_arrows_step_the_staged_theme_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_planet_arrows_step_the_staged_theme_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        assert!(staged_rect(&mut session, SHOP_PLANET_UP_CODE).w > 0);
        assert!(staged_rect(&mut session, SHOP_PLANET_DOWN_CODE).w > 0);
        session.game_mut().stage_shop_planet_grid(3);
        session.game_mut().stage_shop_planet_caption(true);
        assert_eq!(session.game_mut().shop_planet_index(), 1);
        while gateway.reports.try_recv().is_ok() {}

        click_staged(&mut session, SHOP_PLANET_UP_CODE, 0);
        assert_eq!(
            session.game_mut().shop_planet_index(),
            SHOP_PLANET_LAST_INDEX,
            "the staged UP rect wraps the first theme to the last"
        );
        assert_eq!(
            session.game_mut().shop_planet_caption_arg(),
            Some(SHOP_PLANET_LAST_INDEX),
            "the wrapped theme inks the staged caption"
        );
        assert_eq!(session.game_mut().shop_planet_hidden_cells(), 3);
        assert_eq!(session.game_mut().shop_planet_reseeds(), 2);

        click_staged(&mut session, SHOP_PLANET_DOWN_CODE, 0);
        assert_eq!(
            session.game_mut().shop_planet_index(),
            1,
            "the staged DOWN rect wraps the last theme to the first"
        );
        assert_eq!(
            session.game_mut().shop_planet_caption_arg(),
            Some(1),
            "the first theme inks the staged caption after DOWN"
        );
        assert_eq!(session.game_mut().shop_planet_reseeds(), 4);
        assert_eq!(session.game_mut().shop_planet_layout_flags(), [0, 0, 1]);
        assert!(
            observed(&gateway.reports).is_empty(),
            "neither planet arrow sends a wire frame"
        );
        finish(session, gateway.server);
    }

    /// `0x14202006` GIRL. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP, GIRL rect) ->
    ///   ScreenGame::click_shop -> shop_action_at_on_board ->
    ///   ShopAction::SelectGender(Girl) -> ShopState::apply_action ->
    ///   ShopRefreshContext::resolve.
    /// Exe evidence: `FUN_00499760` VA `0x499760`/file `0x99760`, GIRL
    /// immediate VA `0x49981a`/file `0x9981a`, `FUN_0052f740` VA
    /// `0x52f740`/file `0x12f740`, `FUN_0049ff10` VA `0x49ff10`/file
    /// `0x9ff10`, `FUN_0049ead0` VA `0x49ead0`/file `0x9ead0`;
    /// `ev_9c17ae13…`, `ev_c81631cf…`, `ev_3e515c42…`. Archives absent
    /// -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_girl_tab_writes_the_byte_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_girl_tab_writes_the_byte_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        assert!(staged_rect(&mut session, SHOP_GIRL_CODE).w > 0);
        while gateway.reports.try_recv().is_ok() {}

        click_staged(&mut session, SHOP_GIRL_CODE, 0);
        assert_eq!(
            session.game_mut().shop_gender(),
            Some(ShopGender::Girl),
            "the staged GIRL tab writes the exe's +0x60 byte as one"
        );
        assert_eq!(
            eligible_gender(&mut session),
            Some(SHOP_BOY_CODE),
            "GIRL's arm makes the BOY face the clickable one"
        );
        assert_eq!(
            session.game_mut().shop_gender_refresh(),
            Some(ShopRefresh {
                helper: "FUN_0049ead0",
                argument: 0,
            }),
            "the plain refresh context rebuilds the gender-filtered goods"
        );
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "the gender tab stays on the shop board"
        );
        drop(frame_at(&mut session, 20_000));
        assert!(
            observed(&gateway.reports).is_empty(),
            "the gender tab sends no shop frame"
        );
        finish(session, gateway.server);
    }

    /// `0x14202007` BOY. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP) -> shop entry ->
    ///   GameLoop::ingest_snapshot (the shared GIRL/BOY rect) ->
    ///   ScreenGame::click_shop -> shop_action_at_on_board ->
    ///   shop_gender_kept -> ShopAction::SelectGender(Boy) ->
    ///   ShopState::apply_action.
    /// Exe evidence: the two faces pair to one pair of `.bnd` corners
    /// (`State_ItemShop.bnd`), the press walk skips a control whose
    /// `+0x24` is zero (VA `0x5470fe`), the GIRL arm hands the BOY id to
    /// `FUN_0049ff10` (VA `0x49a3f3`), the BOY case runs at VA `0x49a4c4`
    /// and writes byte 0 (VA `0x49a4f5`).
    /// Evidence: `ev_3a5bcefcd2989706e9fa77635031b5db84f7d9f41ba3152a22382c3ee9eb9ba3`
    /// (walk), `ev_4ee9f570dd3054b49a18b5212d455b240486a910b32cc1935b4861c3cb33eb88`
    /// (face helper), `ev_6ac5b3fdc349ae22285a9fe169167365584b7046a27a7ab263752642774303d2`
    /// (entry). Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_boy_face_takes_the_shared_rect_after_the_girl_press() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_boy_face_takes_the_shared_rect_after_the_girl_press: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        let girl_rect = staged_rect(&mut session, SHOP_GIRL_CODE);
        let boy_rect = staged_rect(&mut session, SHOP_BOY_CODE);
        assert_eq!(
            girl_rect, boy_rect,
            "both faces pair to the same staged corners"
        );
        assert!(girl_rect.w > 0 && girl_rect.h > 0);
        while gateway.reports.try_recv().is_ok() {}

        let before = frame_at(&mut session, 20_000);
        click_staged(&mut session, SHOP_GIRL_CODE, 0);
        assert_eq!(
            session.game_mut().shop_gender(),
            Some(ShopGender::Girl),
            "the entry leaves the GIRL face live at record gender zero"
        );
        assert_eq!(
            eligible_gender(&mut session),
            Some(SHOP_BOY_CODE),
            "the GIRL press hands the BOY face the next press"
        );
        let after_girl = frame_at(&mut session, 20_000);
        assert!(
            changed_pixels(&before, &after_girl, girl_rect) > 0,
            "the flip repaints the shared rect"
        );

        click_staged(&mut session, SHOP_BOY_CODE, 0);
        assert_eq!(
            session.game_mut().shop_gender(),
            Some(ShopGender::Boy),
            "the same pixel reaches the BOY arm once GIRL is ineligible"
        );
        assert_eq!(
            eligible_gender(&mut session),
            Some(SHOP_GIRL_CODE),
            "the BOY press hands the GIRL face the next press"
        );
        let after_boy = frame_at(&mut session, 20_000);
        assert!(
            changed_pixels(&after_girl, &after_boy, girl_rect) > 0,
            "the second flip repaints the shared rect"
        );
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "the BOY press stays on the shop board"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "neither gender arm sends a shop frame"
        );
        finish(session, gateway.server);
    }

    /// `0x14202007` BOY with a male character record. Same live chain as
    /// the flip leg; here the entry itself makes the BOY face live:
    /// `FUN_004984d0` reads the record's gender byte (VA `0x4986ad`),
    /// tests it (VA `0x498778`) and calls `FUN_0049ff10(0x14202007)`
    /// (VA `0x498785`) for a nonzero value.
    /// Evidence: `ev_6ac5b3fdc349ae22285a9fe169167365584b7046a27a7ab263752642774303d2`,
    /// `ev_4ee9f570dd3054b49a18b5212d455b240486a910b32cc1935b4861c3cb33eb88`,
    /// `ev_f55e946e3b0cbec6341a615f11e29666b97d6df4ed3ce03eb6bf81a34a824825`
    /// (raw gender-byte store). Archives absent -> skip.
    #[test]
    fn tier3_live_itemshop_boy_face_is_live_for_a_male_record_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_boy_face_is_live_for_a_male_record_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) =
            boot_item_shop_with_record_gender(Some(o2jam_net::Gender::Male));
        let boy_rect = staged_rect(&mut session, SHOP_BOY_CODE);
        assert_eq!(
            boy_rect,
            staged_rect(&mut session, SHOP_GIRL_CODE),
            "both faces pair to the same staged corners"
        );
        assert!(boy_rect.w > 0 && boy_rect.h > 0);
        while gateway.reports.try_recv().is_ok() {}

        click_staged(&mut session, SHOP_BOY_CODE, 0);
        assert_eq!(
            session.game_mut().shop_gender(),
            Some(ShopGender::Boy),
            "a male record makes the BOY face the live one at entry"
        );
        assert_eq!(
            eligible_gender(&mut session),
            Some(SHOP_GIRL_CODE),
            "the BOY press hands the GIRL face the next press"
        );
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "the BOY press stays on the shop board"
        );
        drop(frame_at(&mut session, 20_000));
        assert!(
            observed(&gateway.reports).is_empty(),
            "the BOY arm sends no shop frame"
        );
        finish(session, gateway.server);
    }

    /// `0x142000b8` MESSENGER. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP, MESSENGER rect) ->
    ///   ScreenGame::click_shop -> shop_action_at_on_board ->
    ///   ShopAction::OpenMessenger -> ShopState::apply_action ->
    ///   ShopMessengerNotice::Available (type 0x15).
    /// Exe evidence: `FUN_00499760` VA `0x499760`/file `0x99760`, the
    /// case calling `FUN_004a3060` VA `0x4a3060`/file `0xa3060` then
    /// branching on global `0x7684d8` to post one notice;
    /// `ev_9c17ae13…`, `ev_7fdaea56…`. The notice-word writer stays
    /// OPEN, so the branch is staged from the live boot. Archives absent
    /// -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_messenger_posts_the_available_notice_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_messenger_posts_the_available_notice_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        assert!(staged_rect(&mut session, SHOP_MESSENGER_CODE).w > 0);
        session
            .game_mut()
            .stage_shop_messenger_state(ShopMessengerState::Available);
        while gateway.reports.try_recv().is_ok() {}

        click_staged(&mut session, SHOP_MESSENGER_CODE, 0);
        let notice = session.game_mut().shop_messenger_notice();
        assert_eq!(
            notice,
            Some(ShopMessengerNotice::Available),
            "the staged MESSENGER rect posts the available-session notice"
        );
        assert_eq!(
            notice.map(|entry| entry.notice_type()),
            Some(0x15),
            "the exe's available-session notice type is 0x15"
        );
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "the notice stays on the shop board"
        );
        drop(frame_at(&mut session, 20_000));
        assert!(
            observed(&gateway.reports).is_empty(),
            "MESSENGER sends no wire frame from the shop board"
        );
        finish(session, gateway.server);
    }

    /// `0x142000b6` CONFERENCE. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP, CONFERENCE rect) ->
    ///   ScreenGame::click_shop -> shop_action_at_on_board ->
    ///   ShopAction::Conference -> ShopState::apply_action ->
    ///   ShopChromeNotice::Conference (type 0x14).
    /// Exe evidence: `FUN_00499760` VA `0x499760`/file `0x99760`, the
    /// case calling `FUN_00478c90` VA `0x478c90`/file `0x78450` with
    /// type `0x14` and three zero words; `ev_9c17ae13…`,
    /// `ev_7fdaea56…`. Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_conference_posts_the_type_20_notice_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_conference_posts_the_type_20_notice_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        assert!(staged_rect(&mut session, SHOP_CONFERENCE_CODE).w > 0);
        while gateway.reports.try_recv().is_ok() {}

        click_staged(&mut session, SHOP_CONFERENCE_CODE, 0);
        let notice = session.game_mut().shop_chrome_notice();
        assert!(
            matches!(notice, Some(ShopChromeNotice::Conference)),
            "the staged CONFERENCE rect posts the local notice: {notice:?}"
        );
        assert_eq!(
            notice.map(|entry| entry.notice_type()),
            Some(0x14),
            "the exe's CONFERENCE type is 0x14"
        );
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "the notice stays on the shop board"
        );
        drop(frame_at(&mut session, 20_000));
        assert!(
            observed(&gateway.reports).is_empty(),
            "CONFERENCE sends no wire frame"
        );
        finish(session, gateway.server);
    }

    /// `0x142000b7` BAGSORT. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP, BAGSORT rect) ->
    ///   ScreenGame::click_shop -> shop_action_at_on_board ->
    ///   ShopAction::SortBag -> PendingOutbox::pending_refresh_bag ->
    ///   OnlineSession::flush_refresh_bag -> C2S 5038.
    /// Exe evidence: `FUN_00499760` VA `0x499760`/file `0x99760`, the
    /// case calling virtual slot `+0x5c` with `0x13ae` and a zero body
    /// (static pin `ev_4053c76f…`); fresh dispatch read `ev_9c17ae13…`.
    /// Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_bagsort_sends_the_empty_5038_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_bagsort_sends_the_empty_5038_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        assert!(staged_rect(&mut session, SHOP_BAGSORT_CODE).w > 0);
        while gateway.reports.try_recv().is_ok() {}

        let (x, y) = rect_centre(staged_rect(&mut session, SHOP_BAGSORT_CODE));
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        drop(paint_frame(&mut session));
        let body = wait_for_live_opcode(
            &gateway.reports,
            RefreshBag::COMMAND,
            "C2S 5038 Item Shop BAGSORT",
        );
        assert_eq!(
            body,
            Some(Vec::new()),
            "the live BAGSORT press sends one empty 5038"
        );
        finish(session, gateway.server);
    }

    /// One staged `CART_EX` slot pressed at a point that really
    /// resolves to that row's removal arm, reporting the cart after the
    /// press. Overlapping `.bnd` plates can take a control's centre, so
    /// the leg searches the staged rect for a point the board's own hit
    /// test maps to `RemoveCartRow(slot)`.
    fn press_cart_row(
        session: &mut OnlineSession,
        slot: usize,
        filter_face_open: bool,
    ) -> Vec<u32> {
        let code = SHOP_CART_TOGGLE_FIRST_CODE
            .checked_add(u32::try_from(slot).expect("cart slot fits u32"))
            .expect("cart slot code adds");
        let point = point_answering(
            session,
            code,
            ShopAction::RemoveCartRow(slot),
            filter_face_open,
        );
        session.ingest_snapshot(&InputSnapshot::click_at(point.0, point.1));
        session.game_mut().shop_cart()
    }

    /// A point inside the staged rect of `code` that the board's own hit
    /// test maps to `action`. Overlapping `.bnd` plates can take a
    /// control's centre, so a leg searches the rect instead of trusting
    /// its centre to reach the arm it means to press.
    fn point_answering(
        session: &mut OnlineSession,
        code: u32,
        action: ShopAction,
        filter_face_open: bool,
    ) -> (i32, i32) {
        let placements = session.game_mut().staged_side_placements().to_vec();
        let rect = staged_rect(session, code);
        let rows = i32::try_from(rect.h).expect("rect height fits i32");
        let columns = i32::try_from(rect.w).expect("rect width fits i32");
        (rect.y..rect.y.saturating_add(rows))
            .flat_map(|y| (rect.x..rect.x.saturating_add(columns)).map(move |x| (x, y)))
            .find(|(x, y)| {
                shop_action_at_on_board(&placements, *x, *y, filter_face_open, None) == Some(action)
            })
            .unwrap_or_else(|| panic!("no staged point of {code:#x} answers {action:?}"))
    }

    /// Smallest rect containing every staged cell, so a repaint
    /// assertion reads a whole strip and never one cell whose good
    /// happens to repeat.
    fn cells_bounding_rect(cells: &[Rect]) -> Rect {
        let left = cells.iter().map(|cell| cell.x).min().expect("staged cells");
        let top = cells.iter().map(|cell| cell.y).min().expect("staged cells");
        let right = cells
            .iter()
            .map(|cell| cell.x.saturating_add(i32::try_from(cell.w).unwrap_or(0)))
            .max()
            .expect("staged cells");
        let bottom = cells
            .iter()
            .map(|cell| cell.y.saturating_add(i32::try_from(cell.h).unwrap_or(0)))
            .max()
            .expect("staged cells");
        Rect {
            x: left,
            y: top,
            w: u32::try_from(right.saturating_sub(left)).unwrap_or(0),
            h: u32::try_from(bottom.saturating_sub(top)).unwrap_or(0),
        }
    }

    /// Bounding rect over the five staged cart rows.
    fn cart_strip_rect(session: &mut OnlineSession) -> Rect {
        let rows = (0..SHOP_CART_ROWS)
            .map(|slot| {
                let code = SHOP_CART_TOGGLE_FIRST_CODE
                    .checked_add(u32::try_from(slot).expect("cart slot fits u32"))
                    .expect("cart slot code adds");
                staged_rect(session, code)
            })
            .collect::<Vec<_>>();
        cells_bounding_rect(&rows)
    }

    /// `0x1401b076` / `0x1401b077` CART_EX1 / CART_EX2. Live caller
    /// chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP, three ITEMBUY picks,
    ///   then both cart rows) -> ScreenGame::click_shop ->
    ///   shop_action_at_on_board -> shop_action_for_code ->
    ///   ShopAction::RemoveCartRow -> ShopState::apply_action ->
    ///   ShopState::remove_cart_row -> ShopState::cart_totals ->
    ///   paint_shop_cart.
    /// Exe evidence: `FUN_00499760` VA `0x499760`/file `0x99760`, its
    /// two admittance compares at VA `0x4997ea`/`0x997ea`
    /// (`0x1401b076`) and VA `0x4997fa`/`0x997fa` (`0x1401b07a`); the
    /// arm's `FUN_0053b9b0` call at VA `0x499ed3`/file `0x99ed3`
    /// (`ev_c0d23931…`, `ev_f78cf17d…`). The press must evict the record
    /// the row shows, resum the totals and repaint, with no wire frame.
    /// Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_cart_rows_one_and_two_evict_their_records_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_cart_rows_one_and_two_evict_their_records_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        assert_eq!(
            session.game_mut().shop_extmenu_toggles(),
            0,
            "a fresh boot never opens the ext-menu filter face"
        );
        for slot in 0..3 {
            click_staged(
                &mut session,
                SHOP_ITEMBUY_FIRST_CODE + slot,
                SHOP_CHILD_ORIGIN_Y,
            );
        }
        let picked = session.game_mut().shop_cart();
        assert_eq!(picked.len(), 3, "three row picks check three records");
        assert_eq!(session.game_mut().shop_cart_pages(), 1);
        while gateway.reports.try_recv().is_ok() {}
        let strip = cart_strip_rect(&mut session);
        let before = frame_at(&mut session, 20_000);
        let money_before = session.game_mut().shop_cart_money_total();
        let gem_before = session.game_mut().shop_cart_gem_total();

        let after = press_cart_row(&mut session, 0, false);
        assert_eq!(
            after,
            vec![picked[1], picked[2]],
            "the staged first cart row evicts only the record it shows"
        );
        assert!(
            (
                session.game_mut().shop_cart_money_total(),
                session.game_mut().shop_cart_gem_total()
            ) <= (money_before, gem_before),
            "the evicted record leaves the summed totals"
        );
        assert_ne!(
            (
                session.game_mut().shop_cart_money_total(),
                session.game_mut().shop_cart_gem_total()
            ),
            (money_before, gem_before),
            "at least one total is resummed over the two remaining records"
        );
        let repainted = frame_at(&mut session, 40_000);
        assert!(
            changed_pixels(&before, &repainted, strip) > 0,
            "the press repaints the staged five-row cart strip"
        );

        let after = press_cart_row(&mut session, 1, false);
        assert_eq!(
            after,
            vec![picked[1]],
            "the staged second cart row evicts the record that row shows"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "neither cart-row press sends a wire frame"
        );
        finish(session, gateway.server);
    }

    /// `0x1401b078` / `0x1401b079` / `0x1401b07a` CART_EX3..5. Live
    /// caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP, five ITEMBUY picks,
    ///   then the third, fourth and fifth cart rows) ->
    ///   ScreenGame::click_shop -> shop_action_at_on_board ->
    ///   ShopAction::RemoveCartRow -> ShopState::remove_cart_row.
    /// Exe evidence: the same `FUN_00499760` admittance range
    /// (`0x1401b076..0x1401b07a`) and `FUN_0053b9b0` call site read for
    /// the first two rows; a row whose key the writer cleared evicts
    /// nothing (`FUN_0053f170` finds no record, so `FUN_0053c050` never
    /// resums). Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_cart_rows_three_to_five_evict_their_records_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_cart_rows_three_to_five_evict_their_records_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        assert_eq!(
            session.game_mut().shop_extmenu_toggles(),
            0,
            "a fresh boot never opens the ext-menu filter face"
        );
        for slot in 0..SHOP_CART_ROWS {
            click_staged(
                &mut session,
                SHOP_ITEMBUY_FIRST_CODE + u32::try_from(slot).expect("row slot fits u32"),
                SHOP_CHILD_ORIGIN_Y,
            );
        }
        let picked = session.game_mut().shop_cart();
        assert_eq!(picked.len(), SHOP_CART_ROWS, "five row picks fill one page");
        assert_eq!(session.game_mut().shop_cart_pages(), 1);
        while gateway.reports.try_recv().is_ok() {}

        let after = press_cart_row(&mut session, 2, false);
        assert_eq!(
            after,
            vec![picked[0], picked[1], picked[3], picked[4]],
            "the staged third cart row evicts the record that row shows"
        );

        let after = press_cart_row(&mut session, 3, false);
        assert_eq!(
            after,
            vec![picked[0], picked[1], picked[3]],
            "the staged fourth cart row evicts the record then under it"
        );

        let cleared = press_cart_row(&mut session, 4, false);
        assert_eq!(
            cleared,
            vec![picked[0], picked[1], picked[3]],
            "a cleared fifth row carries no record and evicts nothing"
        );

        for slot in 0..2 {
            click_staged(
                &mut session,
                SHOP_ITEMBUY_FIRST_CODE + slot,
                SHOP_CHILD_ORIGIN_Y,
            );
        }
        let refilled = session.game_mut().shop_cart();
        assert_eq!(
            refilled,
            vec![picked[0], picked[1], picked[3], picked[0], picked[1]],
            "two more picks fill the fifth row again"
        );
        let after = press_cart_row(&mut session, 4, false);
        assert_eq!(
            after,
            vec![picked[0], picked[1], picked[3], picked[0]],
            "the staged fifth cart row evicts the record that row shows"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "no cart-row press sends a wire frame"
        );
        finish(session, gateway.server);
    }

    /// Everything a mode-0 `SETITEM_EX` card press could touch, read as
    /// one comparable record: the cart records, both summed totals, the
    /// cart page, the three local notices the add and wear branches post,
    /// and the mounted side.
    #[derive(Debug, PartialEq, Eq)]
    struct ShopCardFace {
        cart: Vec<u32>,
        money: u32,
        gem: u32,
        cart_page: usize,
        cart_pages: usize,
        chrome: Option<ShopChromeNotice>,
        messenger: Option<ShopMessengerNotice>,
        checkout: Option<CheckoutNotice>,
        side: Option<SideScreen>,
    }

    /// Read one shop face. Called before and after a card press, so a
    /// mutation that gives the arm an effect changes the record.
    fn shop_card_face(session: &mut OnlineSession) -> ShopCardFace {
        let game = session.game_mut();
        ShopCardFace {
            cart: game.shop_cart(),
            money: game.shop_cart_money_total(),
            gem: game.shop_cart_gem_total(),
            cart_page: game.shop_cart_page(),
            cart_pages: game.shop_cart_pages(),
            chrome: game.shop_chrome_notice(),
            messenger: game.shop_messenger_notice(),
            checkout: game.shop_checkout_notice(),
            side: game.side(),
        }
    }

    /// Press one staged `SETITEM_EX` card at a point that really resolves
    /// to that card's slot, then prove the exe's mode-0 default path: the
    /// press changes no shop record and paints no pixel at the same paint
    /// clock. Returns the face the guard read before the press.
    fn press_silent_setitem_card(session: &mut OnlineSession, slot: usize) -> ShopCardFace {
        let code = SHOP_SETITEM_CARD_FIRST_CODE
            .checked_add(u32::try_from(slot).expect("card slot fits u32"))
            .expect("card slot code adds");
        let point = point_answering(session, code, ShopAction::SetItemCard(slot), false);
        let before = shop_card_face(session);
        let pixels_before = frame_at(session, 20_000);
        session.ingest_snapshot(&InputSnapshot::click_at(point.0, point.1));
        let after = shop_card_face(session);
        assert_eq!(
            after, before,
            "the staged card {code:#x} is pressed at its mode-0 default path, which stores nothing"
        );
        let pixels_after = frame_at(session, 20_000);
        let board = Rect {
            x: 0,
            y: 0,
            w: NATIVE_WIDTH,
            h: NATIVE_HEIGHT,
        };
        assert_eq!(
            changed_pixels(&pixels_before, &pixels_after, board),
            0,
            "the mode-0 card press repaints no pixel of the board"
        );
        before
    }

    /// `0x1401d088` SETITEM_EX1 (slot 0 of the card table). Live caller
    /// chain: the same one the two later cards use —
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP, two ITEMBUY picks,
    ///   then the first card) -> ScreenGame::click_shop ->
    ///   shop_action_at_on_board -> shop_action_for_code ->
    ///   shop_setitem_card_slot -> ShopAction::SetItemCard ->
    ///   ShopState::apply_action.
    /// Exe evidence: the arm at VA `0x49b1f7` / file `0x9b1f7`
    /// (`ev_c62e11ad…`) resolves the pressed control, requires its
    /// `+0x6c` data flag, reads mode `+0x70` and item word `+0x74`, and
    /// leaves a mode-0 card through the jump at VA `0x49b866` to the
    /// epilogue at VA `0x49bfc0`. The stopped-state read of 2026-12-06
    /// measured the control in the live entry face (control-array slot
    /// 126, data flag `1`, mode `0`, item word `0x605`), so a press here
    /// reaches the arm exactly as the later cards do
    /// (`~/scratch/rig-stopped-state-2/findings.md`). Archives absent ->
    /// skip cleanly.
    #[test]
    fn tier3_live_itemshop_setitem_ex1_press_is_silent_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_setitem_ex1_press_is_silent_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        for slot in 0_u32..2 {
            click_staged(
                &mut session,
                SHOP_ITEMBUY_FIRST_CODE + slot,
                SHOP_CHILD_ORIGIN_Y,
            );
        }
        let picked = session.game_mut().shop_cart();
        assert_eq!(picked.len(), 2, "two row picks put two records in the cart");
        while gateway.reports.try_recv().is_ok() {}

        let before = press_silent_setitem_card(&mut session, 0);
        assert_eq!(
            before.cart, picked,
            "the card press leaves both records in place"
        );
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "the silent card press keeps the shop board mounted"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the mode-0 card press sends no wire frame"
        );
        finish(session, gateway.server);
    }

    /// `0x1401d089` SETITEM_EX2 (slot 1 of the card table). The same live
    /// caller chain and the same exe arm as the EX1 leg; the stopped-state
    /// read of 2026-12-06 measured this control at control-array slot 127
    /// with data flag `1`, mode `0` and item word `0x604`. Archives
    /// absent -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_setitem_ex2_press_is_silent_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_setitem_ex2_press_is_silent_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        for slot in 0_u32..2 {
            click_staged(
                &mut session,
                SHOP_ITEMBUY_FIRST_CODE + slot,
                SHOP_CHILD_ORIGIN_Y,
            );
        }
        let picked = session.game_mut().shop_cart();
        assert_eq!(picked.len(), 2, "two row picks put two records in the cart");
        while gateway.reports.try_recv().is_ok() {}

        let before = press_silent_setitem_card(&mut session, 1);
        assert_eq!(
            before.cart, picked,
            "the card press leaves both records in place"
        );
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "the silent card press keeps the shop board mounted"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the mode-0 card press sends no wire frame"
        );
        finish(session, gateway.server);
    }

    /// `0x1401d08a` SETITEM_EX3 (slot 2 of the card table). Live caller
    /// chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP, two ITEMBUY picks,
    ///   then the third card) -> ScreenGame::click_shop ->
    ///   shop_action_at_on_board -> shop_action_for_code ->
    ///   shop_setitem_card_slot -> ShopAction::SetItemCard ->
    ///   ShopState::apply_action.
    /// Exe evidence: the arm starts at VA `0x49b1f7` / file `0x9b1f7`
    /// (`ev_c62e11ad…`), reads the control's `+0x70` mode at VA
    /// `0x49b22f` (`ev_384aa6b1…`) and its `+0x74` item word at VA
    /// `0x49b240` (`ev_eb4c8a7e…`), then leaves a mode-0 card through the
    /// jump at VA `0x49b866` / file `0x9b866` (`ev_6a170a12…`) to the
    /// shared epilogue at VA `0x49bfc0` (`ev_86930ff5…`). The rig read of
    /// the entry face measured mode `0` on this card with item word
    /// `0x603` (~/scratch/rig-stopped-state/findings.md). Archives
    /// absent -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_setitem_ex3_press_is_silent_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_setitem_ex3_press_is_silent_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        for slot in 0_u32..2 {
            click_staged(
                &mut session,
                SHOP_ITEMBUY_FIRST_CODE + slot,
                SHOP_CHILD_ORIGIN_Y,
            );
        }
        let picked = session.game_mut().shop_cart();
        assert_eq!(picked.len(), 2, "two row picks put two records in the cart");
        while gateway.reports.try_recv().is_ok() {}

        let before = press_silent_setitem_card(&mut session, 2);
        assert_eq!(
            before.cart, picked,
            "the card press leaves both records in place"
        );
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "the silent card press keeps the shop board mounted"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the mode-0 card press sends no wire frame"
        );
        finish(session, gateway.server);
    }

    /// `0x1401d08b` SETITEM_EX4 (slot 3 of the card table). The same live
    /// caller chain and the same exe arm as the EX3 leg; the rig read of
    /// the entry face measured mode `0` on this card with item word
    /// `0x601`. A card press here must change nothing either, so the two
    /// present cards are guarded separately. Archives absent -> skip
    /// cleanly.
    #[test]
    fn tier3_live_itemshop_setitem_ex4_press_is_silent_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_setitem_ex4_press_is_silent_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        for slot in 0_u32..2 {
            click_staged(
                &mut session,
                SHOP_ITEMBUY_FIRST_CODE + slot,
                SHOP_CHILD_ORIGIN_Y,
            );
        }
        let picked = session.game_mut().shop_cart();
        assert_eq!(picked.len(), 2, "two row picks put two records in the cart");
        while gateway.reports.try_recv().is_ok() {}

        let before = press_silent_setitem_card(&mut session, 3);
        assert_eq!(
            before.cart, picked,
            "the card press leaves both records in place"
        );
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "the silent card press keeps the shop board mounted"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the mode-0 card press sends no wire frame"
        );
        finish(session, gateway.server);
    }

    /// `0x14200018` (ITEMBUY1, cash-only row) and `0x1420001f`
    /// (ITEMBUY8, gem-only row): the row pick stages the cart record
    /// its catalog purchase class allows. Exe arm `FUN_00499760` VA
    /// `0x49aa05` / file `0x9aa05` reads the class byte at VA
    /// `0x49ab0f` / file `0x9ab0f`; class 2 adds currency `0x43`
    /// (VA `0x49ad15` / file `0x9ad15`) and class 1 currency `0x47`
    /// (VA `0x49ad45` / file `0x9ad45`) through the cart helper
    /// `FUN_0053ad10`, which fills the record's won `+0xc` from catalog
    /// `+0x14` and gem `+0x10` from catalog `+0x10`
    /// (`ev_69e97f81ad5218f1d8c7e5a0056dcfd580bd127f4eb93eae6b06d4ff178e9f40`).
    /// Exe featured category-28 board holds six cash-only sub-bucket rows
    /// (`1541, 1540, 1539, 1537, 1536, 1535`); the won pick is asserted
    /// there and the gem-only pick is asserted after staging the full
    /// item table (`set_shop_catalog`).
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport ->
    ///   assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP, ITEMBUY8, ITEMBUY1) ->
    ///   ScreenGame::click_shop -> shop_action_at_on_board ->
    ///   ShopAction::ToggleRow -> ShopState::toggle_row ->
    ///   ScreenGame::shop_cart_gem_total / shop_cart_money_total ->
    ///   paint_side -> paint_shop_cart_rows.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_itemshop_row_pick_stages_the_class_currency_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_row_pick_stages_the_class_currency_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        let board = session.game_mut().shop_visible_goods();
        assert_eq!(board.len(), 6, "category-28 entry board stages six rows");
        let kinds = board
            .iter()
            .map(|good| good.purchase_kind)
            .collect::<Vec<_>>();
        assert_eq!(
            kinds,
            vec![Some(o2jam_shell::screens::side::ItemPurchaseKind::CashOnly); 6],
            "category-28 entry rows all sell for won"
        );

        let strip = cart_strip_rect(&mut session);
        let empty = frame_at(&mut session, 20_000);

        // ITEMBUY1: cash-only category-28 row 0 (4500 won).
        click_staged(&mut session, SHOP_ITEMBUY_FIRST_CODE, SHOP_CHILD_ORIGIN_Y);
        assert_eq!(
            (
                session.game_mut().shop_cart_gem_total(),
                session.game_mut().shop_cart_money_total()
            ),
            (0, 4_500),
            "a cash-only row adds a won record"
        );
        assert_eq!(session.game_mut().shop_cart().len(), 1);

        // Switch to full raw catalog to pick one gem-only row beside it.
        stage_full_item_catalog(&mut session);
        let gem_price = click_first_kind_row(&mut session, ItemPurchaseKind::GemOnly);
        assert_eq!(
            (
                session.game_mut().shop_cart_gem_total(),
                session.game_mut().shop_cart_money_total()
            ),
            (gem_price, 4_500),
            "gem-only pick adds gem record beside the kept won record"
        );
        assert_eq!(session.game_mut().shop_cart().len(), 2);
        let painted = frame_at(&mut session, 20_000);
        assert!(
            changed_pixels(&empty, &painted, strip) > 0,
            "the two cart records ink the staged cart strip"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a row pick sends no wire frame"
        );
        finish(session, gateway.server);
    }

    /// One sheet rect from the staged `Dialog_Shopping_Add.bnd`
    /// placements, or a panic naming the code.
    fn add_sheet_rect(session: &mut OnlineSession, code: u32) -> Rect {
        session
            .game_mut()
            .shopping_bag_add_placements()
            .iter()
            .find(|placed| placed.code == code)
            .map(|placed| placed.rect)
            .unwrap_or_else(|| panic!("Dialog_Shopping_Add.bnd stages no {code:#x}"))
    }

    /// Press one staged cart-add sheet control.
    fn click_add_sheet(session: &mut OnlineSession, code: u32) {
        let rect = add_sheet_rect(session, code);
        let (x, y) = rect_centre(rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
    }

    /// Stage the raw full item table on the shop board for tests that
    /// need a scrollable list or a class outside category-28 entry rows.
    fn stage_full_item_catalog(session: &mut OnlineSession) {
        if let Some(source) = o2jam_shell::read_installed_avatar(&install_root()) {
            session.game_mut().set_shop_catalog(source.table());
        }
    }

    /// Stage the full item table, then page until a row of `kind` shows
    /// and press it. Returns the gem price word of the picked row.
    fn click_first_kind_row(session: &mut OnlineSession, kind: ItemPurchaseKind) -> u32 {
        stage_full_item_catalog(session);
        let pages = session.game_mut().shop_list_pages();
        for _ in 0..pages {
            let board = session.game_mut().shop_visible_goods();
            if let Some(slot) = board
                .iter()
                .position(|good| good.purchase_kind == Some(kind))
            {
                let gem_price = board[slot].gem_price_word;
                let code = SHOP_ITEMBUY_FIRST_CODE
                    .checked_add(u32::try_from(slot).expect("row slot fits u32"))
                    .expect("row code adds");
                click_staged(session, code, SHOP_CHILD_ORIGIN_Y);
                return gem_price;
            }
            click_staged(session, SHOP_SCROLL_RIGHT_CODE, 0);
        }
        panic!("the full staged item table holds no row of class {kind:?}");
    }

    /// Press the first visible class-3 row from the full staged table.
    /// Returns the item id the row carries.
    fn click_first_class3_row(session: &mut OnlineSession) -> u32 {
        stage_full_item_catalog(session);
        let pages = session.game_mut().shop_list_pages();
        for _ in 0..pages {
            let board = session.game_mut().shop_visible_goods();
            if let Some(slot) = board
                .iter()
                .position(|good| good.purchase_kind == Some(ItemPurchaseKind::GemOrCash))
            {
                let item_id = board[slot].item_id;
                let code = SHOP_ITEMBUY_FIRST_CODE
                    .checked_add(u32::try_from(slot).expect("row slot fits u32"))
                    .expect("row code adds");
                click_staged(session, code, SHOP_CHILD_ORIGIN_Y);
                return item_id;
            }
            click_staged(session, SHOP_SCROLL_RIGHT_CODE, 0);
        }
        panic!("the full staged item table holds no class-3 row");
    }

    /// `0x14200018` ITEMBUY1..8 on a class-3 row (both price words
    /// set): the pick mounts the cart-add sheet instead of adding a
    /// record.
    ///
    /// Exe: the row-buy arm `FUN_00499760` reads the catalog class at VA
    /// `0x49ab0f` / file `0x9ab0f`; class 3 formats literal `0x646550`
    /// for host `0x14200018` at VA `0x49ab16` / file `0x9ab16` and
    /// returns above the wallet and ceiling gates. The modal pump
    /// `FUN_00476330` (VA `0x476330`) walks the notice queue at
    /// `manager + 0x168`, takes `(type << 16) | (host & 0xfff)`, and
    /// dispatches only when that code differs from the mounted one at
    /// `manager + 0x178` (VA `0x4766a2`); the type word minus one
    /// indexes the case map at VA `0x477928`, whose value `0x10` selects
    /// case 16 at VA `0x476d5c` — `new(0x184)` and the `CDShoppingBagAdd`
    /// constructor at VA `0x476d8e`. The show arm `FUN_0045d890` inks
    /// `0x82400005`/`0x82400006`/`0x82400007` from the catalog row's
    /// name `+0x1c` and its two price words. Evidence
    /// `ev_a74f34a10ff90cf40b10fff179e5d943efa0229fcc7e63368a7a82bf2ec3d75d`,
    /// `ev_9264052a8ecedc72184bd8cef9643d69e5de0ed7799935727cff36eba945320e`,
    /// `ev_08427f7b400ad277d9586d7050843dcccb268a73e36e0901a035d824f2f0058a`,
    /// `ev_ee51fc4d7380e20be06273aaf3c2777198ed1b3be2f94dccd695681d71953287`,
    /// `ev_6f0dac4a91a5d0591d3294e609941eb9d7d972d0e204868dfea3fa3353fa0a5e`,
    /// `ev_ce0df505d9bce22934c9262017f59ae37c7df6f2c8392c7791cbb3576b47e203`.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport ->
    ///   assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP, list pager, ITEMBUY row) ->
    ///   ScreenGame::click_shop -> shop_action_at_on_board ->
    ///   ShopAction::ToggleRow -> ShopState::toggle_row ->
    ///   ShopChromeNotice::AddSheet -> OnlineSession::paint -> poll_wire ->
    ///   ScreenGame::pump_shop_add_sheet -> ShopState::pump_add_sheet ->
    ///   ScreenGame::paint_side -> paint_shop_add_sheet.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_itemshop_class3_row_pick_mounts_the_add_sheet_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_class3_row_pick_mounts_the_add_sheet_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        assert_eq!(
            session.game_mut().shop_add_sheet_item(),
            None,
            "no sheet at entry"
        );
        let before = paint_frame(&mut session);

        let item_id = click_first_class3_row(&mut session);
        assert!(
            session.game_mut().shop_cart().is_empty(),
            "the class-3 return sits above the add call: the pick adds no record"
        );
        assert_eq!(
            session.game_mut().shop_chrome_notice(),
            Some(ShopChromeNotice::AddSheet(item_id)),
            "the pick posts the type-0x11/host-0x18 notice for that row"
        );

        // The pump runs on the session's per-frame poll, so the first
        // painted frame after the pick is what mounts the sheet.
        let painted = paint_frame(&mut session);
        assert_eq!(
            session.game_mut().shop_add_sheet_item(),
            Some(item_id),
            "the notice mounts the cart-add sheet for the picked item"
        );

        let good = session
            .game_mut()
            .shop_visible_goods()
            .into_iter()
            .find(|good| good.item_id == item_id)
            .expect("the picked row is still on the visible page");
        assert!(
            good.won_price_word > 0 && good.gem_price_word > 0,
            "a class-3 row carries both price words: {good:?}"
        );
        let name_cell = add_sheet_rect(&mut session, SHOPPING_BAG_ADD_ITEMNAME_CODE);
        let gem_cell = add_sheet_rect(&mut session, SHOPPING_BAG_ADD_GEMPRICE_CODE);
        assert!(
            white_ink(&painted, name_cell) > 0,
            "the sheet inks the item name the notice named"
        );
        assert!(
            white_ink(&painted, gem_cell) > 0,
            "the sheet inks the row's gem word"
        );
        let frame_rect = add_sheet_rect(&mut session, 0x8210_0001);
        assert!(
            changed_pixels(&before, &painted, frame_rect) > 0,
            "the sheet paints over the shop board it owns"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the mount sends no wire frame"
        );
        finish(session, gateway.server);
    }

    /// The sheet's GEM button (`0x82200002`) adds one gem-currency
    /// record for the sheet's item and closes the sheet.
    ///
    /// Exe: the handler `FUN_0045da70` (VA `0x45da70`) posts a textless
    /// type-`0x64` notice — the close, pump case 27 at VA `0x47748f` —
    /// and forwards `(0xf, code, 2, 0)`; the drained task entry
    /// `FUN_0049c960` (VA `0x49c960`) takes its mode-2 arm: the gem
    /// wallet gate, then the ten-record ceiling, then
    /// `FUN_0053ad10(0, item, 'G')`, which fills the 0x118-byte record's
    /// won word `+0xc` from catalog `+0x14` and gem word `+0x10` from
    /// `+0x10`. Evidence `ev_13d4a69d2ede31c45002cb4600194318472cdd5416fb22355c891a0bde900558`,
    /// `ev_ce0df505d9bce22934c9262017f59ae37c7df6f2c8392c7791cbb3576b47e203`.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport ->
    ///   assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP, ITEMBUY row, sheet GEM) ->
    ///   ScreenGame::click_dispatch -> click_side_screen ->
    ///   click_shop_add_sheet -> add_sheet_button_at ->
    ///   ShopState::press_add_sheet -> paint_side -> paint_shop_cart_rows.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_itemshop_add_sheet_gem_button_adds_a_gem_record_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_add_sheet_gem_button_adds_a_gem_record_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        let item_id = click_first_class3_row(&mut session);
        drop(paint_frame(&mut session));
        assert_eq!(session.game_mut().shop_add_sheet_item(), Some(item_id));

        let good = session
            .game_mut()
            .shop_visible_goods()
            .into_iter()
            .find(|good| good.item_id == item_id)
            .expect("the picked row is still visible");
        let strip = cart_strip_rect(&mut session);
        let empty = paint_frame(&mut session);

        click_add_sheet(&mut session, SHOPPING_BAG_ADD_GEM_CODE);
        assert_eq!(
            session.game_mut().shop_cart(),
            vec![item_id],
            "the GEM button adds the sheet's item"
        );
        assert_eq!(
            (
                session.game_mut().shop_cart_gem_total(),
                session.game_mut().shop_cart_money_total()
            ),
            (good.gem_price_word, 0),
            "mode 2 adds the gem word into the G total, never the won cell"
        );
        assert_eq!(
            session.game_mut().shop_add_sheet_item(),
            None,
            "the handler's type-0x64 notice closes the sheet"
        );
        let painted = paint_frame(&mut session);
        assert!(
            changed_pixels(&empty, &painted, strip) > 0,
            "the gem record inks the cart strip"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the add is local: no opcode leaves"
        );
        finish(session, gateway.server);
    }

    /// The sheet's CASH button (`0x82200003`) adds one won-currency
    /// record for the sheet's item and closes the sheet.
    ///
    /// Exe: the same handler forwards mode `3`; `FUN_0049c960`'s mode-3
    /// arm runs the ten-record ceiling and the kind-2 set-component walk
    /// and then calls `FUN_0053ad10(0, item, 'C')` — no gem-wallet
    /// gate. Evidence
    /// `ev_13d4a69d2ede31c45002cb4600194318472cdd5416fb22355c891a0bde900558`.
    ///
    /// Live caller chain: the gem guard's chain with the CASH control in
    /// place of GEM. Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_add_sheet_cash_button_adds_a_won_record_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_add_sheet_cash_button_adds_a_won_record_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        let item_id = click_first_class3_row(&mut session);
        drop(paint_frame(&mut session));
        assert_eq!(session.game_mut().shop_add_sheet_item(), Some(item_id));

        let good = session
            .game_mut()
            .shop_visible_goods()
            .into_iter()
            .find(|good| good.item_id == item_id)
            .expect("the picked row is still visible");

        click_add_sheet(&mut session, SHOPPING_BAG_ADD_CASH_CODE);
        assert_eq!(
            session.game_mut().shop_cart(),
            vec![item_id],
            "the CASH button adds the sheet's item"
        );
        assert_eq!(
            (
                session.game_mut().shop_cart_gem_total(),
                session.game_mut().shop_cart_money_total()
            ),
            (0, good.won_price_word),
            "mode 3 adds the won word into the W total, never the gem cell"
        );
        assert_eq!(
            session.game_mut().shop_add_sheet_item(),
            None,
            "the handler's type-0x64 notice closes the sheet"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the add is local: no opcode leaves"
        );
        finish(session, gateway.server);
    }

    /// The sheet's CANCEL button (`0x82200004`) adds nothing: its mode
    /// `0` matches neither add branch of `FUN_0049c960` and the generic
    /// arm returns at once for any mode but `1`.
    ///
    /// Exe: `FUN_0045da70` (VA `0x45da70`) forwards mode `0`;
    /// `FUN_0049c960` takes the `param_3 == 3` and `param_3 == 2` arms
    /// only, so the cart vector is untouched. The remaining effect is
    /// the close. Evidence
    /// `ev_13d4a69d2ede31c45002cb4600194318472cdd5416fb22355c891a0bde900558`,
    /// `ev_ce0df505d9bce22934c9262017f59ae37c7df6f2c8392c7791cbb3576b47e203`.
    ///
    /// Live caller chain: the gem guard's chain with the CANCEL control.
    /// Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_add_sheet_cancel_adds_nothing_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_add_sheet_cancel_adds_nothing_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        let item_id = click_first_class3_row(&mut session);
        drop(paint_frame(&mut session));
        assert_eq!(session.game_mut().shop_add_sheet_item(), Some(item_id));

        click_add_sheet(&mut session, SHOPPING_BAG_ADD_CANCEL_CODE);
        assert!(
            session.game_mut().shop_cart().is_empty(),
            "cancel adds no cart record"
        );
        assert_eq!(
            (
                session.game_mut().shop_cart_gem_total(),
                session.game_mut().shop_cart_money_total()
            ),
            (0, 0),
            "both totals stay zero after cancel"
        );
        assert_eq!(
            session.game_mut().shop_add_sheet_item(),
            None,
            "the handler's type-0x64 notice is the only effect: it closes the sheet"
        );
        // The board answers again once the sheet is gone: the same
        // class-3 row re-mounts it instead of being swallowed.
        click_first_class3_row(&mut session);
        drop(paint_frame(&mut session));
        assert_eq!(
            session.game_mut().shop_add_sheet_item(),
            Some(item_id),
            "the closed sheet hands the board back"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "cancel sends no wire frame"
        );
        finish(session, gateway.server);
    }

    /// Screen-space containment (right/bottom edges exclusive), the same
    /// rule `InputSnapshot::click_at` reaches through `rect_hit`.
    fn rect_holds(rect: Rect, point: (i32, i32)) -> bool {
        let right = rect
            .x
            .saturating_add(i32::try_from(rect.w).unwrap_or(i32::MAX));
        let bottom = rect
            .y
            .saturating_add(i32::try_from(rect.h).unwrap_or(i32::MAX));
        (rect.x..right).contains(&point.0) && (rect.y..bottom).contains(&point.1)
    }

    /// The three staged rects that make up the item-list scroll: the
    /// parent strip (`0x14022047`) and its two `.bnd` faces, the thumb
    /// (`0x1420004A`, `IDC_BUTTON_SSHOP_SITEMBAR`) and the track
    /// (`0x1420004B`, `IDC_BUTTON_SSHOP_SITEMRANGE`).
    struct ScrollFaces {
        strip: Rect,
        thumb: Rect,
        track: Rect,
    }

    fn scroll_faces(session: &mut OnlineSession) -> ScrollFaces {
        ScrollFaces {
            strip: staged_rect(session, SHOP_SCROLL_CODE),
            thumb: staged_rect(session, SHOP_SCROLL_THUMB_CODE),
            track: staged_rect(session, SHOP_SCROLL_TRACK_CODE),
        }
    }

    impl ScrollFaces {
        fn thumb_centre(&self) -> (i32, i32) {
            rect_centre(self.thumb)
        }

        /// The track child's canvas origin: the strip origin plus the
        /// staged relative rect, the coordinate the motion tick
        /// subtracts from the cursor.
        fn track_origin(&self) -> (i32, i32) {
            (self.strip.x + self.track.x, self.strip.y + self.track.y)
        }

        /// Canvas point inside the staged track child at `numerator /
        /// denominator` of its width. `Interface1.opi` stages the track
        /// rect relative to the scroll parent, not on the canvas, so the
        /// point adds the parent origin.
        fn track_point(&self, numerator: i32, denominator: i32) -> (i32, i32) {
            let span = i32::try_from(self.track.w).expect("track width fits i32");
            let height = i32::try_from(self.track.h).expect("track height fits i32");
            (
                self.strip.x + self.track.x + span * numerator / denominator,
                self.strip.y + self.track.y + height / 2,
            )
        }

        fn holds(&self, point: (i32, i32)) -> bool {
            rect_holds(self.strip, point)
        }

        fn thumb_holds(&self, point: (i32, i32)) -> bool {
            rect_holds(self.thumb, point)
        }
    }

    fn press_board(session: &mut OnlineSession, point: (i32, i32)) {
        session.ingest_snapshot(&InputSnapshot::click_at(point.0, point.1));
    }

    /// One cursor-motion snapshot at `point` with no edges: what the
    /// window freezes while the button stays held.
    fn drag_to(session: &mut OnlineSession, x: i32, y: i32) {
        let mut snapshot = InputSnapshot::new();
        snapshot.set_pointer(Some((x, y)));
        snapshot.set_left_held(true);
        session.ingest_snapshot(&snapshot);
    }

    /// Centre of one staged scroll arrow child.
    fn arrow_centre(session: &mut OnlineSession, code: u32) -> (i32, i32) {
        rect_centre(staged_rect(session, code))
    }

    /// `0x1420004A` thumb (`IDC_BUTTON_SSHOP_SITEMBAR`) and `0x1420004B`
    /// track (`IDC_BUTTON_SSHOP_SITEMRANGE`). Neither code carries an
    /// Item Shop dispatch case: the press answers through the staged
    /// scroll strip. The composite's pump sets the held word `+0xc4`,
    /// captures the control, and forwards `(x + 1, y)` to the manager's
    /// controls (`FUN_0050e8d0`, VA `0x50e8d0`); the composite's tick
    /// `FUN_0050e7c0` runs from that forward and hands the track-relative
    /// pixel to the absolute setter `FUN_0050ed00`, which divides by the
    /// step double `+0xc8` and clamps the value to `0..+0xbc - +0xc0`
    /// (`FUN_0050ee50`). The shop's two arms spend the change as
    /// `2 * delta` rows on offset `+0x78` (`FUN_0049c640` / `FUN_0049c840`).
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP) -> visit_side(Shop) ->
    ///   GameLoop::ingest_snapshot (strip press, motion, release) ->
    ///   ScreenGame::arm_shop_scroll_drag / drag_shop_scroll /
    ///   end_shop_scroll_drag -> ShopState::arm_goods_drag /
    ///   drag_goods_to / end_goods_drag -> GoodsScroll::set_value ->
    ///   GoodsScroll::spend -> ScreenGame::paint_side -> paint_shop_board.
    /// Evidence `ev_e0a5454f99997e520ad7621ef4e8e9898b14f918e0f6175648b57b6cf7bfc991`,
    /// `ev_c167fbf01d2b11e0cc4db37c0b1ac1e1bc1a9f0a8c09b93c5107333f9064d3e0`,
    /// `ev_3a2a9d26a8dc13f47e694f54aa93b91921cd1964dde3848b4e8ad70cef98ef71`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_itemshop_scroll_strip_press_arms_a_drag_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_scroll_strip_press_arms_a_drag_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        stage_full_item_catalog(&mut session);
        let faces = scroll_faces(&mut session);
        for (name, rect) in [("thumb", faces.thumb), ("track", faces.track)] {
            assert!(
                rect.w > 0 && rect.h > 0,
                "the mounted board stages the scroll {name} face: {rect:?}"
            );
        }
        assert!(
            faces.holds(faces.thumb_centre()),
            "the staged thumb sits inside the scroll strip: thumb {:?} strip {:?}",
            faces.thumb,
            faces.strip
        );
        // The first bare-track pixel right of the staged thumb, so the
        // grab is a known small track pixel and the entry catalog's
        // range holds it.
        let lane = faces.strip.y + faces.track.y + i32::try_from(faces.track.h).unwrap() / 2;
        let bare_track = (
            faces.thumb.x + i32::try_from(faces.thumb.w).unwrap() + 2,
            lane,
        );
        assert!(
            faces.holds(bare_track),
            "the track point lands inside the strip: {bare_track:?} strip {:?}",
            faces.strip
        );
        assert!(
            !faces.thumb_holds(bare_track),
            "the track point is bare track, not thumb: {bare_track:?} thumb {:?}",
            faces.thumb
        );
        let rows = session.game_mut().shop_scroll().rows;
        let span = usize::try_from(SHOP_SCROLL_AUTHORED_SPAN).expect("span fits usize");
        assert!(
            rows > span * 2,
            "the staged entry catalog runs past the authored span: {rows} rows"
        );
        let track_origin = faces.track_origin();
        let press_pixel = bare_track.0 - track_origin.0;
        assert!(
            press_pixel > 0,
            "the press point sits right of the track origin: {bare_track:?} origin {track_origin:?}"
        );
        let grab_range =
            i32::try_from(rows / 2).unwrap() + SHOP_SCROLL_RANGE_LEAD - SHOP_SCROLL_AUTHORED_SPAN;
        assert!(
            press_pixel + SHOP_SCROLL_FORWARD_X_BIAS < grab_range,
            "the entry catalog's range holds the grab: press {press_pixel} range {grab_range}"
        );
        let ppu = f64::from(faces.track.w.saturating_sub(faces.thumb.w)) / f64::from(grab_range);
        assert!(ppu > 0.0, "staged face widths give a positive step double");
        let expected_value = |canvas_x: i32| -> i32 {
            let pixel = (canvas_x + SHOP_SCROLL_FORWARD_X_BIAS - track_origin.0) as f64;
            (pixel / ppu).trunc() as i32
        };
        let entry_goods = session.game_mut().shop_visible_goods();
        assert_eq!(
            session.game_mut().shop_scroll().row_offset,
            0,
            "the shop enters on the first goods row"
        );
        while gateway.reports.try_recv().is_ok() {}

        // 1. A bare-track press grabs the thumb to the cursor: the pump
        //    sets the held word and forwards the press to its children
        //    as `(x + 1, y)`, and the composite's own tick runs from
        //    that forward, so the value takes the forwarded pixel over
        //    the step double and the forward arm spends `2 * delta` rows.
        press_board(&mut session, bare_track);
        let grabbed = expected_value(bare_track.0);
        assert!(grabbed > 0, "the forwarded pixel moves the value");
        assert_eq!(
            session.game_mut().shop_scroll().value,
            grabbed,
            "the value takes trunc((press + 1) / step double)"
        );
        assert_eq!(
            session.game_mut().shop_scroll().row_offset,
            SHOP_ROWS_PER_SCROLL_VALUE * grabbed,
            "the grab spends 2 * delta rows"
        );
        assert_ne!(
            session.game_mut().shop_visible_goods(),
            entry_goods,
            "a delivered track press moves the entry window"
        );
        assert!(
            !session.game_mut().shop_scroll().held,
            "the release clears the held word"
        );

        // 2. The staged thumb sticks one pixel out of the track's left
        //    edge, so that column reaches the pump's thumb branch alone:
        //    it holds the drag and forwards no cursor.
        assert!(
            faces.thumb.x < track_origin.0,
            "the staged thumb overhangs the track's left edge: thumb {:?} track origin {track_origin:?}",
            faces.thumb
        );
        let held_rows = session.game_mut().shop_scroll().row_offset;
        press_board(&mut session, (faces.thumb.x, lane));
        assert_eq!(
            session.game_mut().shop_scroll().row_offset,
            held_rows,
            "a thumb-only press forwards no cursor and moves nothing"
        );

        // 3. Press, then move the cursor three track pixels: the absolute
        //    setter divides the cursor pixel by the step double, truncates,
        //    and the forward arm spends the change as `2 * delta` rows.
        session.ingest_snapshot(&InputSnapshot::press_at(bare_track.0, bare_track.1));
        assert!(
            session.game_mut().shop_scroll().held,
            "the track press arms the drag"
        );
        assert_eq!(
            session.game_mut().shop_scroll().value,
            grabbed,
            "the press already grabbed the forwarded pixel"
        );
        drag_to(&mut session, track_origin.0 + 3, lane);
        let three_units = (3.0_f64 / ppu).trunc() as i32;
        assert_eq!(
            session.game_mut().shop_scroll().value,
            three_units,
            "the value is trunc(pixel / step double)"
        );
        assert_eq!(
            session.game_mut().shop_scroll().row_offset,
            SHOP_ROWS_PER_SCROLL_VALUE * three_units,
            "the arm spends 2 * delta rows"
        );

        drag_to(&mut session, track_origin.0 + 5, lane);
        let five_units = (5.0_f64 / ppu).trunc() as i32;
        assert_eq!(
            session.game_mut().shop_scroll().row_offset,
            SHOP_ROWS_PER_SCROLL_VALUE * five_units,
            "each further track pixel moves through the same setter"
        );

        // A cursor outside the track is rejected: the tick returns
        // before the setter, so neither the value nor the rows move.
        drag_to(&mut session, track_origin.0 - 2, lane);
        assert_eq!(
            session.game_mut().shop_scroll().row_offset,
            SHOP_ROWS_PER_SCROLL_VALUE * five_units,
            "a cursor left of the track moves nothing"
        );
        let past_track = track_origin.0 + i32::try_from(faces.track.w).unwrap() + 3;
        drag_to(&mut session, past_track, lane);
        assert_eq!(
            session.game_mut().shop_scroll().row_offset,
            SHOP_ROWS_PER_SCROLL_VALUE * five_units,
            "a cursor right of the track moves nothing"
        );

        // 4. The far end clamps at the staged range
        //    `+0xbc - +0xc0 = rows/2 + 1 + column - 4` value units.
        let range_end =
            i32::try_from(rows / 2).unwrap() + SHOP_SCROLL_RANGE_LEAD - SHOP_SCROLL_AUTHORED_SPAN;
        drag_to(
            &mut session,
            track_origin.0 + i32::try_from(faces.track.w).unwrap() - 1,
            lane,
        );
        assert_eq!(
            session.game_mut().shop_scroll().value,
            range_end,
            "the staged range stops the value at rows/2 + 1 + column - span"
        );
        assert_eq!(
            session.game_mut().shop_scroll().row_offset,
            SHOP_ROWS_PER_SCROLL_VALUE * range_end,
            "the far end of the range is the last window"
        );
        session.ingest_snapshot(&InputSnapshot::release_at(bare_track.0, bare_track.1));
        assert!(
            !session.game_mut().shop_scroll().held,
            "the release ends the drag"
        );
        let released = session.game_mut().shop_scroll().row_offset;
        drag_to(&mut session, track_origin.0 + 2, lane);
        assert_eq!(
            session.game_mut().shop_scroll().row_offset,
            released,
            "a released drag ignores motion"
        );

        // 5. The near end clamps at the first row.
        session.ingest_snapshot(&InputSnapshot::press_at(bare_track.0, bare_track.1));
        drag_to(&mut session, track_origin.0, lane);
        assert_eq!(
            session.game_mut().shop_scroll().row_offset,
            0,
            "the backward arm clamps the offset at the first row"
        );
        assert_eq!(
            session.game_mut().shop_visible_goods(),
            entry_goods,
            "dragging back to the origin restores the entry goods"
        );
        session.ingest_snapshot(&InputSnapshot::release_at(bare_track.0, bare_track.1));

        // 6. The thumb centre is inside the track, so its press takes
        //    the track branch and grabs like any other track pixel.
        let thumb_centre = faces.thumb_centre();
        assert_eq!(
            session.game_mut().shop_scroll().row_offset,
            0,
            "the entry window is still the first row"
        );
        press_board(&mut session, thumb_centre);
        let thumb_grabbed = expected_value(thumb_centre.0);
        assert_eq!(
            session.game_mut().shop_scroll().value,
            thumb_grabbed,
            "the thumb centre press grabs the forwarded track pixel"
        );
        assert_eq!(
            session.game_mut().shop_scroll().row_offset,
            SHOP_ROWS_PER_SCROLL_VALUE * thumb_grabbed,
            "the thumb centre press moves two rows per value unit"
        );

        // 7. The arrow children keep their own one-step press: one
        //    derived value unit (`FUN_0050ebf0`, VA `0x50ebf0`, -> the
        //    relative setter `FUN_0050ec20`, VA `0x50ec20`), spent as
        //    two rows by the notify arm. The arithmetic cancels the
        //    step double `+0xc8`, so a press is one unit at any staged
        //    width, not the double's quotient.
        press_board(&mut session, faces.track_point(1, 4));
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "a scroll press stays on the shop board"
        );
        let after_grabs = session.game_mut().shop_scroll().row_offset;
        let value_before_arrow = session.game_mut().shop_scroll().value;
        let right_arrow = arrow_centre(&mut session, SHOP_SCROLL_RIGHT_CODE);
        press_board(&mut session, right_arrow);
        assert_eq!(
            session.game_mut().shop_scroll().value,
            value_before_arrow + 1,
            "the RIGHT arrow moves one derived unit"
        );
        assert_eq!(
            session.game_mut().shop_scroll().row_offset,
            after_grabs + 2,
            "the arm spends one unit as two rows"
        );
        let left_arrow = arrow_centre(&mut session, SHOP_SCROLL_LEFT_CODE);
        press_board(&mut session, left_arrow);
        assert_eq!(
            session.game_mut().shop_scroll().row_offset,
            after_grabs,
            "the LEFT arrow child steps them back"
        );

        drop(frame_at(&mut session, 20_000));
        assert!(
            observed(&gateway.reports).is_empty(),
            "the scroll faces send no wire frame"
        );
        finish(session, gateway.server);
    }

    #[test]
    fn tier3_live_itemshop_scroll_thumb_rect_slides_after_arrow_presses() {
        // Value->thumb write (FUN_0050ee50, file 0x10ee50): the staged
        // thumb rect slides by trunc(value * step double). The shipped
        // spread is sub-pixel per unit (travel 446 px over 475 value
        // units), so one press truncates to 0 px — the exe crawls too —
        // and two presses land the first visible pixel.
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_scroll_thumb_rect_slides_after_arrow_presses: missing install-root interface archive");
            return;
        }
        let (mut session, _gateway) = boot_item_shop();
        stage_full_item_catalog(&mut session);
        let thumb = scroll_faces(&mut session).thumb;
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let frame_a = frame_at(&mut session, 1_000);
        click_staged(&mut session, SHOP_SCROLL_RIGHT_CODE, 0);
        click_staged(&mut session, SHOP_SCROLL_RIGHT_CODE, 0);
        assert_eq!(
            session.game_mut().shop_scroll().value,
            2,
            "two RIGHT arrows step the scroll value by two units"
        );
        let frame_b = frame_at(&mut session, 1_000);
        let mut diffs = 0usize;
        let mut samples: Vec<(i32, i32, u32, u32)> = Vec::new();
        for dy in 0..thumb.h {
            for dx in 0..thumb.w {
                let x = thumb.x + i32::try_from(dx).unwrap_or(0);
                let y = thumb.y + i32::try_from(dy).unwrap_or(0);
                if x < 0 || y < 0 {
                    continue;
                }
                let at = y as usize * width + x as usize;
                let (a, b) = (frame_a[at], frame_b[at]);
                if a != b {
                    diffs += 1;
                    if samples.len() < 3 {
                        samples.push((x, y, a, b));
                    }
                }
            }
        }
        println!(
            "thumb rect {thumb:?} changed pixels after two RIGHT arrows: {diffs} (samples {samples:?})"
        );
        assert!(
            diffs > 0,
            "the staged thumb rect changed no pixels after two arrow presses — the value->thumb write is not wired"
        );
    }
}
