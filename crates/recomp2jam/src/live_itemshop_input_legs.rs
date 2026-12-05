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
    use o2jam_shell::screens::side::{
        CheckoutMode, ShopChromeNotice, ShopGender, ShopRefresh, SideScreen, SHOP_BAGSORT_CODE,
        SHOP_BOY_CODE, SHOP_CART_LEFT_CODE, SHOP_CART_PAGE_CUR_ONES_CODE,
        SHOP_CART_PAGE_TOT_ONES_CODE, SHOP_CART_RIGHT_CODE, SHOP_CHARGE_MONEY_CODE,
        SHOP_CHILD_ORIGIN_Y, SHOP_CONFERENCE_CODE, SHOP_GIFTITEM_CODE, SHOP_GIRL_CODE,
        SHOP_ITEMBUY_FIRST_CODE, SHOP_ITEMVACATE_CODE, SHOP_PLANET_DOWN_CODE,
        SHOP_PLANET_LAST_INDEX, SHOP_PLANET_UP_CODE, SHOP_STATIC_BACK_CODE,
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
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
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
            "the staged GIRL tab writes the exe's +0x18 byte as one"
        );
        assert_eq!(
            session.game_mut().shop_hidden_gender_button(),
            Some(SHOP_BOY_CODE),
            "GIRL hides the BOY face"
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
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP, GIRL then BOY rects) ->
    ///   ScreenGame::click_shop -> shop_action_at_on_board ->
    ///   ShopAction::SelectGender(Boy) -> ShopState::apply_action ->
    ///   ShopRefreshContext::resolve.
    /// Exe evidence: `FUN_00499760` VA `0x499760`/file `0x99760`, BOY
    /// immediate VA `0x4998a4`/file `0x998a4`, `FUN_0052f740` VA
    /// `0x52f740`/file `0x12f740`, `FUN_0049ff10` VA `0x49ff10`/file
    /// `0x9ff10`, `FUN_0049ead0` VA `0x49ead0`/file `0x9ead0`;
    /// `ev_9c17ae13…`, `ev_ca470043…`, `ev_3e515c42…`. Archives absent
    /// -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_boy_tab_writes_the_byte_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_boy_tab_writes_the_byte_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        assert!(staged_rect(&mut session, SHOP_GIRL_CODE).w > 0);
        assert!(staged_rect(&mut session, SHOP_BOY_CODE).w > 0);
        while gateway.reports.try_recv().is_ok() {}

        click_staged(&mut session, SHOP_GIRL_CODE, 0);
        assert_eq!(session.game_mut().shop_gender(), Some(ShopGender::Girl));
        click_staged(&mut session, SHOP_BOY_CODE, 0);
        assert_eq!(
            session.game_mut().shop_gender(),
            Some(ShopGender::Boy),
            "the staged BOY tab writes the exe's +0x18 byte as zero"
        );
        assert_eq!(
            session.game_mut().shop_hidden_gender_button(),
            Some(SHOP_GIRL_CODE),
            "BOY hides the GIRL face"
        );
        assert_eq!(
            session.game_mut().shop_gender_refresh(),
            Some(ShopRefresh {
                helper: "FUN_0049ead0",
                argument: 0,
            }),
            "BOY takes the same plain refresher from the live boot state"
        );
        drop(frame_at(&mut session, 20_000));
        assert!(
            observed(&gateway.reports).is_empty(),
            "the BOY tab sends no shop frame"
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
}
