//! Avatar-room (MyRoom) scene cluster (#139): control dispatch,
//! selection state, staged rows, and caption helpers. Pure scene data
//! and pure functions; `ScreenGame` keeps the flow and staged art.

use super::super::super::avatar::{avatar_item_by_id, ScenePlacement};
use super::super::paint::rect_hit;
use super::{
    equipped_item_view, next_up_threshold, wallet_amount_caption, SelectMusicSong, ShopItemView,
    WalletState,
};
use o2jam_file::{AvatarItemRow, AvatarItemTable};
use o2jam_net::gift::{GiftMessage, GiftType};
use o2jam_net::{CharacterInfo, GiftItemInfo, GiftMusicInfo};

// --- Avatar-room (MyRoom) interaction ---
//
// Control codes from the shipped `STATE_MYROOM` block dump (file
// order, `docs/myroom.md`): 11 art-less slot selectors
// (`0X15200005..0F`), 10 bag images (`0X15600023..2C`), the bag
// pager pair, the gift pager pair plus 5 gift-box cells, and the
// BACK/GOSHOP/VACATE/INVENTORY buttons. Caption codes are the
// `0X1540xxxx` TEXT controls of the same block.

/// First slot-selector button code (`IDC_BUTTON_SMYROOM_INSTRUMENT`).
pub const MYROOM_SLOT_FIRST_CODE: u32 = 0x1520_0005;
/// Slot-selector button count (instrument through shoes).
pub const MYROOM_SLOT_BUTTONS: usize = 11;
/// Slot count as `u32` for code arithmetic without casts.
pub const MYROOM_SLOT_BUTTONS_U32: u32 = 11;
/// Slot button names in code order (ASCII stand-ins from the IDC
/// ids; the exe's Korean slot comments have no pinned string source).
pub const MYROOM_SLOT_NAMES: [&str; MYROOM_SLOT_BUTTONS] = [
    "INSTRUMENT",
    "HAIR",
    "ARTICLE",
    "GLOVES",
    "NECKLACE",
    "JACKET",
    "PANTS",
    "GLASSES",
    "EARRING",
    "CLOTHINGART",
    "SHOES",
];
/// MY BAG tab anchor (`IDC_IMAGE_SMYROOM_MYBAG_POS`): bnd ordinal
/// `0x45`, rect (6,383)-(94,404). The exe dispatcher (file `0xa3ee0`,
/// EV `ev_a91d2baf…96d6030`) writes tab word `0x779924 = 0` here:
/// the gift rows hide and the bag grid returns. The older
/// `8515a7e5…` reading was backwards (#180).
pub const MYROOM_BAG_TAB_CODE: u32 = 0x1560_0045;
/// PRESENT BOX tab anchor (`IDC_IMAGE_SMYROOM_GIFTBOX_POS`): bnd
/// ordinal `0x46`, rect (98,384)-(186,406). Its press swaps the lower
/// panel to the gift list (exe3 `6e29e51a…`).
pub const MYROOM_GIFT_TAB_CODE: u32 = 0x1560_0046;
/// First bag-cell image code (`IDC_IMAGE_SMYROOM_MYBAGITEM1`).
pub const MYROOM_BAG_FIRST_CODE: u32 = 0x1560_0023;
/// Bag cells per page (10 `MYBAGITEM` images).
pub const MYROOM_BAG_CELLS: usize = 10;
/// Bag pager LEFT button (`Shop_Btn_BagLeft.ojs`).
pub const MYROOM_BAG_LEFT_CODE: u32 = 0x1520_002D;
/// Bag pager RIGHT button (`Shop_Btn_BagRight.ojs`).
pub const MYROOM_BAG_RIGHT_CODE: u32 = 0x1520_002E;
/// First gift-box cell code (`IDC_BUTTON_SMYROOM_GIFTBOX_EX1`).
pub const MYROOM_GIFT_FIRST_CODE: u32 = 0x1501_C04A;
/// Gift-box cells per page (5 `GIFTBOX_EX` buttons).
pub const MYROOM_GIFT_CELLS: usize = 5;
/// Gift pager LEFT button (`Myroom_Btn_GiftLeft.ojs`).
pub const MYROOM_GIFT_LEFT_CODE: u32 = 0x1520_0048;
/// Gift pager RIGHT button (`Myroom_Btn_GiftRight.ojs`).
pub const MYROOM_GIFT_RIGHT_CODE: u32 = 0x1520_0049;
/// GIFTBOX_BACK body (`Myroom_GiftBox.ojs`): tab-owned chrome in
/// `FUN_004a8ba0` (file `0xa8ba0`, EV `ev_c1d8c405…`). Its extra frame
/// call is not decoded by that evidence; only its tab ownership is used.
pub const MYROOM_GIFT_BACK_CODE: u32 = 0x1550_0047;
/// Gift-row type-image clones (`Myroom_Gift_TypeImage.ojs`, `0x15500050`).
/// The exe clears them to frame 0 for missing gifts (`FUN_0051ee60`,
/// file `0x51ee60`) and hides the gift family on the MY BAG tab.
pub const MYROOM_GIFT_TYPE_IMAGE_CODE: u32 = 0x1550_0050;
/// Gift-row move-button clones (`Myroom_Btn_GiftMove.ojs`, `0x15500053`).
/// Same tab family as the type images; its baked `이동` ink must not
/// land on the empty MY BAG face (v4 paired frame).
pub const MYROOM_GIFT_MOVE_CODE: u32 = 0x1550_0053;
/// First gift page-number digit (`Myroom_GiftPageNum.ojs`).
/// `FUN_004a8ba0` hides the family on MY BAG and shows it on the PRESENT
/// BOX tab; `FUN_004a94b0` writes the frames from page/count.
pub const MYROOM_GIFT_PAGE_FIRST_CODE: u32 = 0x1550_0054;
/// Gift page-number digit count (`0x15500054..57`).
pub const MYROOM_GIFT_PAGE_DIGITS: u32 = 4;
/// Inventory slots in the 7.55 bag (the 5003 reply carries 30 item
/// words; the v3 exe pager reads 01/03 with ten cells per page).
pub const MYROOM_BAG_CAPACITY_SLOTS: usize = 30;
/// First bag pager digit (`MShop_PageNumber.ojs`, `0x1550002F..32`).
/// The v3 exe frame reads 01/03; the rust leg stacked all ten digit
/// frames and read 9/9/9/9 (#878).
pub const MYROOM_BAG_PAGE_FIRST_CODE: u32 = 0x1550_002F;
/// Bag pager digit count.
pub const MYROOM_BAG_PAGE_DIGITS: u32 = 4;

/// One digit frame of the bag pager, from the page word and page
/// count. The frame body stores the ten glyphs in order; selecting
/// one keeps the staged geometry and the exe's readout.
#[must_use]
pub fn myroom_bag_page_digit(code: u32, page: usize, pages: usize) -> Option<usize> {
    let slot = code.checked_sub(MYROOM_BAG_PAGE_FIRST_CODE)?;
    if slot >= MYROOM_BAG_PAGE_DIGITS {
        return None;
    }
    let value = if slot < 2 {
        page.saturating_add(1)
    } else {
        pages
    };
    let digit = if slot.is_multiple_of(2) {
        value / 10
    } else {
        value % 10
    };
    Some(digit.min(9))
}
/// Gift claim button (`Myroom_Btn_GiftMove.ojs`: moves the
/// selected gift into the bag). The control choice is
/// ours-by-design — no exe click sequence is pinned — while the
/// queued `ClaimGift` 5023 shape is exe-pinned (`docs/gifts.md`);
/// next step: rig walk of the gift-box claim gesture.
pub const MYROOM_MOVE_CODE: u32 = 0x1550_0053;
/// BACK button (`Myroom_Back.ojs`): returns to the opening lobby and
/// queues the exe's empty 5007 ExitShop send (#802).
pub const MYROOM_BACK_CODE: u32 = 0x1520_0002;
/// GOSHOP button (`Myroom_GoShop.ojs`): opens the item shop.
/// The exe picks the same runtime state as Room ITEMSHOP without a
/// send (file `0xa3ee0` case `0x15200003`); the shell leaves MyRoom
/// before mounting it.
pub const MYROOM_GOSHOP_CODE: u32 = 0x1520_0003;
/// Vacate button (`MyRoom_Btn_Vacate.ojs`): its OK queues the exe 5002
/// sell body (`FUN_004a4c50(2,4,1)` -> `FUN_004a4df0(0x138a,0,0)`) and
/// does not clear or restage the slot; the 5003 reply owns the
/// figure/well update (`docs/myroom.md`).
pub const MYROOM_VACATE_CODE: u32 = 0x1520_0004;
/// Baked STATUS badge / INVENTORY button body
/// (`Myroom_Inventory.ojs`), bnd rect (147,307)-(207,330). The exe's
/// case for this code reads its own face flag and flips the state
/// face word (`FUN_004a3ee0`, file `0xa3ee0`,
/// EV `ev_a91d2baf…96d6030`); it sends no frame. Our equip apply must
/// not silently share this code.
pub const MYROOM_STATUS_BADGE_CODE: u32 = 0x1520_3034;
/// Ours-by-design control for the equip-apply action. The exe's
/// `0x1520_3034` is the STATUS badge face flip, and no exe send site
/// names an apply control (`0xa4af4`/`0xa4bcb`, `docs/equip.md`).
/// This distinct code keeps the pinned 5004 shape and slot
/// derivation reachable without serving two behaviors from one
/// button. Next step: rig walk of the myroom apply gesture.
pub const MYROOM_EQUIP_APPLY_CODE: u32 = 0x1520_3035;
/// Static blue selection frame (`IDC_IMAGE_SMYROOM_MYBAGSELECT`,
/// `Myroom_MybagSelect.oji`): archive slot 1305, 86x69 prefixed
/// body; `.bnd` ordinal `0x33` = (0,0,86,69). The captured faces never
/// show it at that rect (`docs/myroom.md` p305 note), so the painter
/// uses it as the real frame body over a selected cell while its
/// placement geometry still comes from the staged `.bnd` rects.
pub const MYROOM_SELECT_CODE: u32 = 0x1550_0033;
/// Avatar portrait (`0X15700012` AVATAR image, `docs/myroom.md`
/// block walk): the staged worn figure paints here, never text.
/// Keyed by code like the other MyRoom image families (bag, gift,
/// slot covers) — the painter finds the staged `.bnd` rect, never
/// a literal.
pub const MYROOM_AVATAR_CODE: u32 = 0x1570_0012;
/// O2-money caption (`IDC_TEXT_SMYROOM_O2MONEY`): no wire source
/// pinned — stays unpainted, OPEN (`docs/myroom.md` OPEN 4).
pub const MYROOM_O2MONEY_CODE: u32 = 0x1540_0010;
/// Charge-money caption (`IDC_TEXT_SMYROOM_CHARGEMONEY`): no wire
/// source pinned — stays unpainted, OPEN (`docs/myroom.md` OPEN 4).
pub const MYROOM_CHARGEMONEY_CODE: u32 = 0x1540_0011;
/// Nickname caption (`IDC_TEXT_SMYROOM_NICKNAME`).
pub const MYROOM_NICKNAME_CODE: u32 = 0x1540_0037;
/// Level caption (`IDC_TEXT_SMYROOM_LEVEL`).
pub const MYROOM_LEVEL_CODE: u32 = 0x1540_0038;
/// Bonus-point caption (`IDC_TEXT_SMYROOM_BONUSPOINT`). The exe's
/// hash-pinned STATUS cells print `Cash Point` here instead, so the
/// caption paints the 2001 cash-point field as `N PT`.
pub const MYROOM_BONUS_CODE: u32 = 0x1540_0039;
/// Alias for the observed Cash Point cell at `MYROOM_BONUS_CODE`.
pub const MYROOM_CASH_POINT_CODE: u32 = MYROOM_BONUS_CODE;
/// Experience caption (`IDC_TEXT_SMYROOM_EXP`).
pub const MYROOM_EXP_CODE: u32 = 0x1540_003A;
/// Next-up-exp caption (`IDC_TEXT_SMYROOM_NEXTUPEXP`): paints the
/// staged experience, following the room-panel precedent (the 7.55
/// room capture shows `Exp.` there; `docs/myroom.md` OPEN 4).
pub const MYROOM_NEXTUPEXP_CODE: u32 = 0x1540_003B;
/// Win-rate caption (`IDC_TEXT_SMYROOM_WINRATION`, exe spelling):
/// integer percent from staged wins/battles (`docs/myroom.md` OPEN 4).
pub const MYROOM_WINRATE_CODE: u32 = 0x1540_003C;
/// Rank caption (`IDC_TEXT_SMYROOM_RANK`): web-served, no client
/// source — stays unpainted, OPEN (`docs/myroom.md` OPEN 4).
pub const MYROOM_RANK_CODE: u32 = 0x1540_003D;
/// Guild caption (`IDC_TEXT_SMYROOM_GUILD`): no wire source pinned
/// — stays unpainted, OPEN (`docs/myroom.md` OPEN 4).
pub const MYROOM_GUILD_CODE: u32 = 0x1540_003E;
/// MGame-money caption (`IDC_TEXT_SMYROOM_MGAME_MONEY`): the G
/// readout at rect (685,421)-(780,434). The exe's G 15527 / G 626
/// frames pair with the live 5029 gem words `a73c0000` / `72020000`,
/// so this cell inks [`WalletState::gem`].
pub const MYROOM_MGAME_MONEY_CODE: u32 = 0x1540_003F;
/// O2Jam-money caption (`IDC_TEXT_SMYROOM_O2JAM_MONEY`): the W
/// readout inks the second settled 5029 word, the wallet cash slot
/// (`docs/shop-buy.md`, file `0x163900`).
pub const MYROOM_O2JAM_MONEY_CODE: u32 = 0x1540_0040;
/// First free-info caption (`IDC_TEXT_SMYROOM_FREEINFO1`).
pub const MYROOM_FREEINFO_FIRST_CODE: u32 = 0x1540_0041;
/// Free-info caption count (FREEINFO1..4).
pub const MYROOM_FREEINFO_COUNT: usize = 4;
/// First skill-count caption (`IDC_TEXT_SMYROOM_SKILLCOUNT1`): source
/// OPEN — stays unpainted (`docs/myroom.md` OPEN 4).
pub const MYROOM_SKILLCOUNT_FIRST_CODE: u32 = 0x1540_005C;
/// Skill-count caption count (SKILLCOUNT1..10).
pub const MYROOM_SKILLCOUNT_COUNT: usize = 10;
/// Penalty-count caption (`IDC_TEXT_SMYROOM_PENALTYCOUNT`).
pub const MYROOM_PENALTY_COUNT_CODE: u32 = 0x1540_0066;
/// Penalty-level caption (`IDC_TEXT_SMYROOM_PENALTYLEVEL`).
pub const MYROOM_PENALTY_LEVEL_CODE: u32 = 0x1540_0067;
/// O2-cash caption (`IDC_TEXT_SMYROOM_O2CASH`).
pub const MYROOM_O2CASH_CODE: u32 = 0x1540_0059;
/// Music-cash caption (`IDC_TEXT_SMYROOM_MUSICCASH`).
pub const MYROOM_MUSICCASH_CODE: u32 = 0x1540_005A;
/// Item-cash caption (`IDC_TEXT_SMYROOM_ITEMCASH`).
pub const MYROOM_ITEMCASH_CODE: u32 = 0x1540_005B;
/// Notice-text image (`IDC_IMAGE_SMYROOM_NOTICE_TEXT`): content OPEN
/// like the waiting NOTICE (`docs/caption-sources.md`) — paints nothing.
pub const MYROOM_NOTICE_TEXT_CODE: u32 = 0x1550_0068;
/// Notice-board image (`IDC_IMAGE_SMYROOM_NOTICEBOARD`).
pub const MYROOM_NOTICEBOARD_CODE: u32 = 0x1550_0069;
/// PC-room mark (`IDC_IMAGE_SMYROOM_PCROOMMARK`): frame 1 is staged
/// only for the exe's pass words 1 and `0x800` (#811); no wire is sent.
pub const MYROOM_PCROOMMARK_CODE: u32 = 0x1550_006A;
/// Web-avatar button (`IDC_BUTTON_SMYROOM_WEBABATAR`): P0, queues nothing.
pub const MYROOM_WEBAVATAR_CODE: u32 = 0x1520_0058;
/// Conference button (`IDC_BUTTON_SMYROOM_CONFERENCE`): P0, queues nothing.
pub const MYROOM_CONFERENCE_CODE: u32 = 0x1520_006B;
/// Bag-sort button (`IDC_BUTTON_SMYROOM_BAGSORT`): exe case
/// `0x1520006c` queues the empty 5038 RefershBag request (#798).
pub const MYROOM_BAGSORT_CODE: u32 = 0x1520_006C;
/// Messenger button (`IDC_BUTTON_SMYROOM_MESSENGER`): P0, queues nothing.
pub const MYROOM_MESSENGER_CODE: u32 = 0x1520_006D;
/// Messenger alarm (`IDC_IMAGE_SMYROOM_MESSENGER_ALRAM`): P0, paints nothing.
pub const MYROOM_ALARM_CODE: u32 = 0x1550_006E;
/// Messenger alarm popup (`IDC_IMAGE_SMYROOM_MESSENGER_ALRAM1`): P0.
pub const MYROOM_ALARM_POPUP_CODE: u32 = 0x1550_006F;
/// Gift-count caption (`IDC_TEXT_GIFT_NUM`).
pub const MYROOM_GIFT_NUM_CODE: u32 = 0x1540_004F;
/// Gift resource-name caption (`IDC_TEXT_GIFT_ITEMNAME`).
pub const MYROOM_GIFT_ITEMNAME_CODE: u32 = 0x1540_0051;
/// Gift sender caption (`IDC_TEXT_GIFT_SENDER`).
pub const MYROOM_GIFT_SENDER_CODE: u32 = 0x1540_0052;
/// First equipment-well image (`0X15600013..22`, 16 Korean-labelled
/// slot images in the `STATE_MYROOM` block, `docs/myroom.md`).
pub const MYROOM_SLOT_IMAGE_FIRST_CODE: u32 = 0x1560_0013;

/// Worn-well images `0x15600013..22`: the exe press handler walks
/// 16 well codes (`FUN_004a49f0`, file `0xa4a0b` range check `0x19`,
/// with the `0x1e` gap skipped). The first eleven names pair with
/// the slot-selector buttons; the rest stay unnamed in the block.
pub const MYROOM_SLOT_WELLS: usize = 16;

/// Count of bound equipment wells (`0X15600013..22`).
pub const MYROOM_EQUIPMENT_WELLS: usize = 16;
/// Equipment array slots including the skipped slot 11 (`FUN_004a73b0`,
/// VA `0x4a73b0`,
/// `ev_f32d05291d0b31c67564906d8e376c486dfb8e513ebbce8c77a0cac4da276310`).
pub const MYROOM_EQUIP_SLOTS: usize = 17;

/// Equipment slot named by one well control code. The exe skips slot
/// 11: `0x15600013..1d` map to 0..10 and `0x1560001e..22` map to
/// 12..16 (`FUN_004a49f0` VA `0x4a49f0`, `FUN_004a73b0`; fresh batches
/// `ev_90a2ae1e7e5e8fb8ed6e15e7dd14bd47131ff0c0dab458eb7877bd781a5cc891`,
/// `ev_f32d05291d0b31c67564906d8e376c486dfb8e513ebbce8c77a0cac4da276310`).
#[must_use]
pub const fn myroom_well_slot_for_code(code: u32) -> Option<u8> {
    let offset = match code.checked_sub(MYROOM_SLOT_IMAGE_FIRST_CODE) {
        Some(value) if value < MYROOM_SLOT_WELLS as u32 => value,
        _ => return None,
    };
    let slot = if offset < 11 { offset } else { offset + 1 };
    Some(slot as u8)
}

/// Well control code for one equipment slot; slot 11 has no control.
#[must_use]
pub const fn myroom_well_code_for_slot(slot: u8) -> Option<u32> {
    if slot == 11 || slot >= MYROOM_EQUIP_SLOTS as u8 {
        return None;
    }
    let offset = if slot < 11 { slot } else { slot - 1 };
    Some(MYROOM_SLOT_IMAGE_FIRST_CODE + offset as u32)
}
/// Selector buttons that pair with a labelled equipment well (the
/// first eleven wells). Selection is still button-only; the well
/// join itself uses the item record byte, see [`myroom_worn_well_items`].
/// Large upper-right panel: `IDC_IMAGE_SMYROOM_SLOTCOVER`
/// (`Myroom_SlotCover.ojs`, 109x81-derived 494x312 body at `.bnd` rect
/// (240,46)-(734,358)). This is the exe's default Inventory face.
pub const MYROOM_SLOTCOVER_CODE: u32 = 0x1550_0035;
/// Same panel's `IDC_IMAGE_SMYROOM_USERINFO` (`Myroom_Status.ojs`,
/// rect (392,22)-(776,379)). Later in staged order, so it covers the
/// slot grid whenever both bodies paint.
pub const MYROOM_USERINFO_CODE: u32 = 0x1550_0036;

/// Upper-right face shown on MyRoom entry. The exe b8 capture
/// (`1743d36d…fae0`) opens on `Inventory`; the status plate is the other
/// face. The switch gesture is the baked STATUS badge at
/// `0x15203034` (file `0xa3ee0`, `ev_a91d2baf…96d6030`); the
/// observed two-press round trip is pinned by the live-4 pack in
/// `docs/myroom.md`. The writer of the badge's own face flag stays
/// OPEN: next step, a watch on writes to that control's `+0x60`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MyRoomPanel {
    /// Equipment-slot grid plus the background's baked STATUS button.
    #[default]
    Inventory,
    /// `Myroom_Status.ojs` plate plus the INVENTORY button body.
    Status,
}

/// Messenger branch selected by the exe's global words before
/// `FUN_004a3ee0` case `0x1520006d` (file `0xa3ee0`,
/// EV `ev_aa875251…`). The disconnected branch is the B8 pack's one-OK
/// liveness sheet; the other two strings are pinned at files
/// `0x247dc0`/`0x247e08`, and modal 21 has no pinned caption. The wire
/// writer of those globals is OPEN, so callers stage the branch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MyRoomMessengerState {
    /// No messenger server: one-OK connection-lost notice (default).
    #[default]
    Disconnected,
    /// Info loading: one-OK loading notice.
    Loading,
    /// Info available: modal 21, caption unpinned.
    Available,
}

/// Whether one staged MyRoom placement belongs to the visible panel
/// face. The Inventory face hides the status plate and the INVENTORY
/// button body: the latter would cover the background's STATUS label.
/// Every other placement (backdrop, avatar, bag, gift) stays live.
#[must_use]
pub fn myroom_panel_kept(placed: &ScenePlacement, panel: MyRoomPanel) -> bool {
    !matches!(
        (placed.code, panel),
        (
            MYROOM_USERINFO_CODE | MYROOM_STATUS_BADGE_CODE,
            MyRoomPanel::Inventory
        )
    )
}

/// Lower-panel tab whose rows the painter inks. The exe gift-tab
/// frame (`6e29e51a…`) hides the bag grid and shows the gift list;
/// the MY BAG press writes tab word 0 and switches it back
/// (`FUN_004a3ee0`, file `0xa3ee0`, `ev_a91d2baf…96d6030`).
/// This enum is the local image of the exe's tab word `0x779924`:
/// `Bag` is word 0 and `Gifts` is any non-zero word. `FUN_004a8ba0`
/// (file `0xa8ba0`, EV `ev_c1d8c405…`) enables one control set per word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MyRoomLowerTab {
    /// Owned-item grid under the MY BAG tab (default on entry).
    #[default]
    Bag,
    /// Gift rows under the PRESENT BOX tab.
    Gifts,
}

/// Which tab word enables one staged control. The ten bag cells and
/// BAGSORT answer word 0; GIFTBOX_BACK, both gift pagers, the five gift
/// cells and the four gift page digits answer non-zero (`FUN_004a8ba0`,
/// file `0xa8ba0`, EV `ev_c1d8c405…`). Other chrome — tabs, bag pager,
/// avatar, worn wells — stays live on both faces. OPEN: no live frame
/// pair pins the enabled/hidden chrome yet; this is the static pin only.
#[must_use]
pub const fn myroom_control_tab(code: u32) -> Option<MyRoomLowerTab> {
    let in_bag_cells =
        code >= MYROOM_BAG_FIRST_CODE && code < MYROOM_BAG_FIRST_CODE + MYROOM_BAG_CELLS_U32;
    let in_gift_cells =
        code >= MYROOM_GIFT_FIRST_CODE && code < MYROOM_GIFT_FIRST_CODE + MYROOM_GIFT_CELLS_U32;
    let in_gift_digits = code >= MYROOM_GIFT_PAGE_FIRST_CODE
        && code < MYROOM_GIFT_PAGE_FIRST_CODE + MYROOM_GIFT_PAGE_DIGITS;
    if in_bag_cells || code == MYROOM_BAGSORT_CODE {
        Some(MyRoomLowerTab::Bag)
    } else if in_gift_cells
        || in_gift_digits
        || code == MYROOM_GIFT_LEFT_CODE
        || code == MYROOM_GIFT_RIGHT_CODE
        || code == MYROOM_GIFT_BACK_CODE
        || code == MYROOM_GIFT_TYPE_IMAGE_CODE
        || code == MYROOM_GIFT_MOVE_CODE
    {
        Some(MyRoomLowerTab::Gifts)
    } else {
        None
    }
}

/// Whether a staged control paints and dispatches on this tab.
/// Controls owned by the other tab are hidden and inert; untabbed
/// chrome stays live (owner rule `f38f3`: geometry still comes from
/// the staged `.bnd`, only liveness comes from the tab word).
#[must_use]
pub fn myroom_tab_kept(placed: &ScenePlacement, tab: MyRoomLowerTab) -> bool {
    match myroom_control_tab(placed.code) {
        Some(owner) => owner == tab,
        None => true,
    }
}

/// Button-body controls whose dim rest plates are baked into the
/// full-screen backdrop sheet: in the 7.55 pair the backdrop alone
/// matches the exe frame at every one of these rects (ITEM SHOP,
/// BACK, messenger, pager arrows, the nickname plate), while the
/// stored bright bodies diff. The exe mounts a button body only
/// on hover/press — the planet pin (`docs/hover.md` #361: dim rest
/// art baked into the sheet, body mounted on hover) and the room
/// MYROOM button hover pin (frame 0, 100% pixel match) — so the
/// rest stack omits these bodies and the hover pass repaints
/// frame 0 over the baked plate. The single-frame STATUS badge
/// (`MYROOM_STATUS_BADGE_CODE`) is not a hover body: on the Status
/// face its INVENTORY plate paints at rest, exactly as staged.
#[must_use]
pub const fn myroom_button_body_code(code: u32) -> bool {
    matches!(
        code,
        MYROOM_BACK_CODE
            | MYROOM_GOSHOP_CODE
            | MYROOM_VACATE_CODE
            | MYROOM_BAG_LEFT_CODE
            | MYROOM_BAG_RIGHT_CODE
            | MYROOM_GIFT_LEFT_CODE
            | MYROOM_GIFT_RIGHT_CODE
            | MYROOM_WEBAVATAR_CODE
            | MYROOM_CONFERENCE_CODE
            | MYROOM_BAGSORT_CODE
            | MYROOM_MESSENGER_CODE
    )
}

/// One pager step: which end of the row run the press moves toward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MyRoomStep {
    /// LEFT pager button: toward the first rows.
    Previous,
    /// RIGHT pager button: toward the last rows.
    Next,
}

/// One avatar-room control press: the code → action dispatch output.
/// Board input routes here, never through per-button literals at
/// the call site. Geometry never lives here: it rides the staged
/// `.bnd` placements (owner rule `f38f3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MyRoomAction {
    /// Slot-selector button pressed: button ordinal `0..11`.
    /// What the selection filters stays OPEN (`docs/myroom.md`).
    SelectSlot(u8),
    /// Bag pager pressed: turn the owned-item page.
    BagPage(MyRoomStep),
    /// MY BAG tab pressed: restore the bag rows and badge frame 1
    /// (exe tab word 0, no wire).
    ShowBagTab,
    /// PRESENT BOX tab pressed: show the gift list below.
    ShowGiftTab,
    /// Bag cell pressed: cell index within the page `0..10`.
    PickBagCell(usize),
    /// Gift pager pressed: turn the gift-box page.
    GiftPage(MyRoomStep),
    /// Gift cell pressed: cell index within the page `0..5`.
    PickGiftCell(usize),
    /// Worn well pressed: index `0..16` within the well code run
    /// `0x15600013..22` (`FUN_004a49f0`, file `0xa4a26`).
    PressWornWell(u8),
    /// Baked STATUS badge pressed: flip the upper-right face.
    ToggleStatusBadge,
    /// Equip-apply pressed on our separately named control
    /// (`MYROOM_EQUIP_APPLY_CODE`), never on the exe's STATUS badge.
    ApplyEquip,
    /// Vacate pressed: OK queues 5002 for the selected worn slot (button
    /// ordinal = equipment slot, ours-by-design) and does not clear or
    /// restage it; the 5003 reply owns the figure/well update.
    VacateSlot,
    /// BACK pressed: return to the opening lobby.
    BackToLobby,
    /// GOSHOP pressed: switches to the Item Shop state, no wire.
    OpenShop,
    /// Gift MOVE pressed: claim the selected gift cell.
    ClaimGift,

    /// BAGSORT pressed: queue the empty 5038 RefershBag request.
    BagSort,
    /// MESSENGER pressed: open the exe-pinned one-OK liveness sheet.
    /// This is a UI response to the absent backend, not a Messenger
    /// main sheet or a wire send.

    /// MESSENGER pressed: open the branch pinned by the staged
    /// messenger state. No wire send.
    MessengerLiveness,
    /// CONFERENCE pressed: open modal 20. No caption is pinned, so
    /// only the staged sheet art paints. No wire send.
    OpenConference,
    /// WEBAVATAR pressed: show the pinned register notice. Whether
    /// the exe helper also opens a browser stays OPEN; no browser
    /// claim is made here.
    ShowWebAvatar,
}

/// Action for one avatar-room control code (`None` for caption and
/// image codes: text and slot art are not buttons).
#[must_use]
pub fn myroom_action_for_code(code: u32) -> Option<MyRoomAction> {
    if (MYROOM_SLOT_FIRST_CODE..MYROOM_SLOT_FIRST_CODE + MYROOM_SLOT_BUTTONS_U32).contains(&code) {
        let slot = u8::try_from(code - MYROOM_SLOT_FIRST_CODE).ok()?;
        return Some(MyRoomAction::SelectSlot(slot));
    }
    if (MYROOM_SLOT_IMAGE_FIRST_CODE..MYROOM_SLOT_IMAGE_FIRST_CODE + MYROOM_SLOT_WELLS_U32)
        .contains(&code)
    {
        let slot = myroom_well_slot_for_code(code)?;
        return Some(MyRoomAction::PressWornWell(slot));
    }
    if (MYROOM_BAG_FIRST_CODE..MYROOM_BAG_FIRST_CODE + MYROOM_BAG_CELLS_U32).contains(&code) {
        let cell = usize::try_from(code - MYROOM_BAG_FIRST_CODE).ok()?;
        return Some(MyRoomAction::PickBagCell(cell));
    }
    if (MYROOM_GIFT_FIRST_CODE..MYROOM_GIFT_FIRST_CODE + MYROOM_GIFT_CELLS_U32).contains(&code) {
        let cell = usize::try_from(code - MYROOM_GIFT_FIRST_CODE).ok()?;
        return Some(MyRoomAction::PickGiftCell(cell));
    }
    match code {
        MYROOM_BAG_TAB_CODE => Some(MyRoomAction::ShowBagTab),
        MYROOM_GIFT_TAB_CODE => Some(MyRoomAction::ShowGiftTab),
        MYROOM_BAG_LEFT_CODE => Some(MyRoomAction::BagPage(MyRoomStep::Previous)),
        MYROOM_BAG_RIGHT_CODE => Some(MyRoomAction::BagPage(MyRoomStep::Next)),
        MYROOM_GIFT_LEFT_CODE => Some(MyRoomAction::GiftPage(MyRoomStep::Previous)),
        MYROOM_GIFT_RIGHT_CODE => Some(MyRoomAction::GiftPage(MyRoomStep::Next)),
        MYROOM_STATUS_BADGE_CODE => Some(MyRoomAction::ToggleStatusBadge),
        MYROOM_EQUIP_APPLY_CODE => Some(MyRoomAction::ApplyEquip),
        MYROOM_VACATE_CODE => Some(MyRoomAction::VacateSlot),
        MYROOM_BACK_CODE => Some(MyRoomAction::BackToLobby),
        MYROOM_GOSHOP_CODE => Some(MyRoomAction::OpenShop),
        MYROOM_MOVE_CODE => Some(MyRoomAction::ClaimGift),
        MYROOM_BAGSORT_CODE => Some(MyRoomAction::BagSort),
        MYROOM_MESSENGER_CODE => Some(MyRoomAction::MessengerLiveness),
        MYROOM_CONFERENCE_CODE => Some(MyRoomAction::OpenConference),
        MYROOM_WEBAVATAR_CODE => Some(MyRoomAction::ShowWebAvatar),
        _ => None,
    }
}

/// Bag-cell count as `u32` for code arithmetic without casts.
const MYROOM_BAG_CELLS_U32: u32 = 10;
/// Gift-cell count as `u32` for code arithmetic without casts.
const MYROOM_GIFT_CELLS_U32: u32 = 5;
/// Well-image count as `u32` for code arithmetic without casts.
const MYROOM_SLOT_WELLS_U32: u32 = MYROOM_SLOT_WELLS as u32;

/// Avatar-room action under native pixel (`x`, `y`) on one lower tab:
/// the staged `.bnd` placement whose code dispatches and whose rect
/// contains the point. Tab-owned controls from the other face are
/// hidden and inert (`0x779924` tab word, `FUN_004a8ba0`).
/// Cell indices count the hit placement among its own family in
/// staged order (file order on staged art), so the painter and the
/// clicker share the same cells with no literals. `None` outside
/// every dispatching placement — unstaged clicks land nowhere
/// (no fallback literals, ADR-0003).
#[must_use]
pub fn myroom_action_at(
    placements: &[ScenePlacement],
    tab: MyRoomLowerTab,
    x: i32,
    y: i32,
) -> Option<MyRoomAction> {
    let mut bag_seen = 0usize;
    let mut gift_seen = 0usize;
    for placed in placements {
        if !myroom_tab_kept(placed, tab) {
            continue;
        }
        let Some(action) = myroom_action_for_code(placed.code) else {
            continue;
        };
        let indexed = match action {
            MyRoomAction::PickBagCell(_) => {
                let index = bag_seen;
                bag_seen += 1;
                MyRoomAction::PickBagCell(index)
            }
            MyRoomAction::PickGiftCell(_) => {
                let index = gift_seen;
                gift_seen += 1;
                MyRoomAction::PickGiftCell(index)
            }
            _ => action,
        };
        if rect_hit(&placed.rect, x, y) {
            return Some(indexed);
        }
    }
    None
}

/// Equipment slot for one item record (`docs/equip.md` VERIFIED
/// static sites: send-builder file `0xa4ec8`, derivation files
/// `0xa3cc9`/`0xa3cf0`/`0xa3cfd`, range check files
/// `0xa4baa..0xa4bb4`): type 5 forces slot 11, otherwise the record
/// slot byte holds, and the final slot must land below 17.
#[must_use]
pub const fn myroom_equip_slot(item_type: u32, record_slot: u8) -> Option<u8> {
    // FUN_004a49f0 (file 0xa4aec..0xa4bcb): type 5 forces slot 11;
    // types 0x0f..=0x12 force slot 0 (their derived local_1c is
    // cleared); any other type keeps the record byte. The record slot
    // must still land below 17 for the send to fire (local_28 < 0x11).
    let item_type = item_type & 0xFF;
    if item_type == 5 {
        return Some(11);
    }
    if record_slot >= 17 {
        return None;
    }
    if item_type >= 0x0F && item_type <= 0x12 {
        Some(0)
    } else {
        Some(record_slot)
    }
}

/// Record slot byte behind one parsed item row: `Itemdata_Korea.dat`
/// file byte +0x18, the top byte of the third param word (file bytes
/// 21..24 of the 30-byte prefix). The file → in-memory record layout
/// join is ASSUMED — the exe reads come from the looked-up record
/// (`0x52dba0`, `docs/equip.md`) — while the pure rule above is
/// exe-pinned; next step: REA trace of the lookup showing the record
/// layout.
#[must_use]
pub fn myroom_record_slot(row: &AvatarItemRow) -> u8 {
    let word = row.params[2];
    u8::try_from((word >> 24) & 0xFF).unwrap_or(0)
}

/// Well number and item id for each worn 2001 word. The exe's
/// state entry (`FUN_004a3730`, file `0xa3730`, EV `ev_004adf63…`)
/// scans equipment words and stores each at the index named by its
/// item record byte `+0x18` when that byte is below 17; a later word
/// naming the same well wins. This CONTRADICTS the earlier ordinal
/// join (`ee8aa26`, only correct for sequential record bytes): the
/// 7.55 behavior oracle is the record-byte join. OPEN next step: a
/// live non-sequential account with paired wells and 2001 body.
#[must_use]
pub fn myroom_worn_well_items(table: &AvatarItemTable, equipment: &[i32]) -> Vec<(u8, u32)> {
    let mut wells: [Option<u32>; MYROOM_EQUIP_SLOTS] = [None; MYROOM_EQUIP_SLOTS];
    for word in equipment {
        let Some(item_id) = u32::try_from(*word).ok() else {
            continue;
        };
        let Some(row) = avatar_item_by_id(table, item_id) else {
            continue;
        };
        let well = usize::from(myroom_record_slot(row));
        if well != 11 {
            if let Some(well_item) = wells.get_mut(well) {
                *well_item = Some(item_id);
            }
        }
    }
    wells
        .into_iter()
        .enumerate()
        .filter_map(|(well, item)| {
            let well = u8::try_from(well).ok()?;
            item.map(|item_id| (well, item_id))
        })
        .collect()
}

/// Live avatar-room selection: slot pick, bag page/cursor, gift
/// page/cursor. Slot semantics stay OPEN; the state only records
/// and clamps so painter and clicker share one selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MyRoomState {
    /// Selected slot-selector button ordinal `0..11`.
    selected_slot: u8,
    /// Visible bag page (clamped to the staged page count).
    bag_page: usize,
    /// Selected bag cell within the page (`None` until picked).
    bag_cell: Option<usize>,
    /// Visible gift page (clamped to the staged page count).
    gift_page: usize,
    /// Selected gift cell within the page (`None` until picked).
    gift_cell: Option<usize>,
    /// Visible upper-right panel face (exe default: Inventory).
    panel: MyRoomPanel,
    /// Visible lower-panel tab (exe default: MY BAG).
    lower_tab: MyRoomLowerTab,
    /// Branch of the MESSENGER notice (exe globals, staged here).
    messenger_state: MyRoomMessengerState,
}

impl Default for MyRoomState {
    /// Cleared selection (same as [`MyRoomState::new`]).
    fn default() -> Self {
        Self::new()
    }
}

impl MyRoomState {
    /// Cleared selection: first slot, first pages, no cursors.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            selected_slot: 0,
            bag_page: 0,
            bag_cell: None,
            gift_page: 0,
            gift_cell: None,
            panel: MyRoomPanel::Inventory,
            lower_tab: MyRoomLowerTab::Bag,
            messenger_state: MyRoomMessengerState::Disconnected,
        }
    }

    /// Selected slot-selector button ordinal.
    #[must_use]
    pub const fn selected_slot(self) -> u8 {
        self.selected_slot
    }

    /// Visible bag page.
    #[must_use]
    pub const fn bag_page(self) -> usize {
        self.bag_page
    }

    /// Selected bag cell within the page, if any.
    #[must_use]
    pub const fn bag_cell(self) -> Option<usize> {
        self.bag_cell
    }

    /// Visible gift page.
    #[must_use]
    pub const fn gift_page(self) -> usize {
        self.gift_page
    }

    /// Selected gift cell within the page, if any.
    #[must_use]
    pub const fn gift_cell(self) -> Option<usize> {
        self.gift_cell
    }

    /// Visible upper-right panel face.
    #[must_use]
    pub const fn panel(self) -> MyRoomPanel {
        self.panel
    }

    /// Visible lower-panel tab.
    #[must_use]
    pub const fn lower_tab(self) -> MyRoomLowerTab {
        self.lower_tab
    }

    /// Switch the panel face. The live click arm reaches this through
    /// `ScreenGame::click_myroom_side`; the face flag writer in the
    /// exe stays OPEN (next step: watch writes to the control's `+0x60`).
    pub fn show_panel(&mut self, panel: MyRoomPanel) {
        self.panel = panel;
    }

    /// Show one lower-panel tab. Both tab presses reach this through
    /// `ScreenGame::click_myroom_side` (tab word 0 for MY BAG, 1 for
    /// PRESENT BOX).
    pub fn show_lower_tab(&mut self, tab: MyRoomLowerTab) {
        self.lower_tab = tab;
    }

    /// Selected MESSENGER branch.
    #[must_use]
    pub const fn messenger_state(self) -> MyRoomMessengerState {
        self.messenger_state
    }

    /// Stage the MESSENGER branch named by the exe globals. No wire
    /// send is implied: this only selects which sheet answers a press.
    pub fn set_messenger_state(&mut self, state: MyRoomMessengerState) {
        self.messenger_state = state;
    }

    /// Record one slot-selector press as the local cursor. The exe has
    /// no `FUN_004a3ee0` case for `0x15200005..0F` (file `0xa3ee0`), and
    /// the hair-slot frame `25c5997e…` leaves the bag rows and cursor
    /// alone. No bag filter, equip target, or wire body is inferred from
    /// a button name: the other ten codes have no static handler or live
    /// frame. OPEN next step: the #530 per-slot press sweep with bag
    /// frames and a paired 2001 body per press. Past the eleventh button
    /// the press lands nowhere (ordinals are `0..11`).
    pub fn record_slot_press(&mut self, slot: u8) {
        if usize::from(slot) < MYROOM_SLOT_BUTTONS {
            self.selected_slot = slot;
        }
    }

    /// Turn the bag page one step, clamped to `pages` (at least the
    /// first page paints, so an empty count still holds page 0).
    /// Turning clears the cell cursor: rows change under it.
    pub fn turn_bag_page(&mut self, step: MyRoomStep, pages: usize) {
        let last = pages.saturating_sub(1);
        match step {
            MyRoomStep::Previous => {
                self.bag_page = self.bag_page.saturating_sub(1);
            }
            MyRoomStep::Next => {
                self.bag_page = self.bag_page.saturating_add(1).min(last);
            }
        }
        self.bag_cell = None;
    }

    /// Record a bag-cell pick (`None` clears the cursor).
    pub fn pick_bag_cell(&mut self, cell: Option<usize>) {
        if cell.is_none_or(|index| index < MYROOM_BAG_CELLS) {
            self.bag_cell = cell;
        }
    }

    /// Turn the gift page (`FUN_004a3ee0` cases `0x15200048/49`, VA
    /// `0x4a3ee0`,
    /// `ev_90a2ae1e7e5e8fb8ed6e15e7dd14bd47131ff0c0dab458eb7877bd781a5cc891`):
    /// LEFT writes `(page - 1 + count) % count` only while the page is
    /// non-zero, so page 0 holds; RIGHT moves only while `page + 1 <
    /// count`, so the last page clamps. Both require the PRESENT BOX
    /// tab (`DAT_00779924 != 0`). Turning clears the gift cursor. A
    /// one-page box never moves.
    pub fn turn_gift_page(&mut self, step: MyRoomStep, pages: usize) {
        let last = pages.saturating_sub(1);
        match step {
            MyRoomStep::Previous => {
                self.gift_page = self.gift_page.saturating_sub(1);
            }
            MyRoomStep::Next => {
                self.gift_page = self.gift_page.saturating_add(1).min(last);
            }
        }
        self.gift_cell = None;
    }

    /// Record a gift-cell pick (`None` clears the cursor).
    pub fn pick_gift_cell(&mut self, cell: Option<usize>) {
        if cell.is_none_or(|index| index < MYROOM_GIFT_CELLS) {
            self.gift_cell = cell;
        }
    }
}

/// Gift-box rows staged from 5018 messages. The exe reads a 4-byte
/// id, a type byte and four strings per row (`0x562eb0`); no item or
/// song resource id is read, so the resource slots stay zero instead
/// of inventing one. Title and content have no staged cell yet.
#[must_use]
pub fn myroom_gift_rows_from_messages(
    messages: &[GiftMessage],
) -> (Vec<GiftItemInfo>, Vec<GiftMusicInfo>) {
    let mut items = Vec::new();
    let mut songs = Vec::new();
    for message in messages {
        match message.gift_type {
            GiftType::Item => items.push(GiftItemInfo {
                gift_id: message.message_id,
                item_id: 0,
                sender: message.sender.clone(),
            }),
            GiftType::Music => songs.push(GiftMusicInfo {
                gift_id: message.message_id,
                music_id: 0,
                sender: message.sender.clone(),
            }),
        }
    }
    (items, songs)
}

/// Bag pages over owned rows: at least page 0 paints, so an empty
/// bag still holds its first (blank) page.
#[must_use]
pub fn myroom_bag_pages(inventory: &[i32], table: &AvatarItemTable) -> usize {
    myroom_owned_rows(table, inventory)
        .len()
        .div_ceil(MYROOM_BAG_CELLS)
        .max(1)
}

/// Owned bag rows in inventory order, skipping zero and unknown ids
/// exactly like [`super::my_room_equipment`]: one bad id never blanks the bag.
fn myroom_owned_rows<'a>(table: &'a AvatarItemTable, inventory: &[i32]) -> Vec<ShopItemView<'a>> {
    inventory
        .iter()
        .filter_map(|id| equipped_item_view(table, *id))
        .collect()
}

/// Visible bag rows: the owned run sliced to one page of
/// [`MYROOM_BAG_CELLS`] cells. Past the last page paints nothing.
#[must_use]
pub fn myroom_bag_rows<'a>(
    table: &'a AvatarItemTable,
    inventory: &[i32],
    page: usize,
) -> Vec<ShopItemView<'a>> {
    myroom_bag_rows_with_filter(table, inventory, page, MyRoomBagFilter::Unfiltered)
}

/// Optional bag narrowing requested by one slot selector. The exe's
/// hair-slot frame (`25c5997e…`) leaves the bag alone, and `docs/myroom.md`
/// OPEN 1 pins no filter for the other ten selectors. This arm is ours
/// by design: callers must ask for it explicitly, so the default press
/// keeps the pinned cursor-only behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MyRoomBagFilter {
    /// Every owned row in server order.
    Unfiltered,
    /// Rows whose item record byte names this selector ordinal.
    BySlot(u8),
}

impl MyRoomBagFilter {
    /// Build one selector filter, rejecting ordinals past the button run.
    #[must_use]
    pub fn from_slot(slot: u8) -> Option<Self> {
        (usize::from(slot) < MYROOM_SLOT_BUTTONS).then_some(Self::BySlot(slot))
    }
}

/// One fixed bag cell: cell `cell` on `page` reads inventory slot
/// `page * 10 + cell` directly (`FUN_004a7490`, VA `0x4a7490`,
/// `ev_90a2ae1e7e5e8fb8ed6e15e7dd14bd47131ff0c0dab458eb7877bd781a5cc891`).
/// Zero and unknown ids leave their own cell blank instead of shifting
/// later rows left.
#[must_use]
pub fn myroom_bag_cell_row<'a>(
    table: &'a AvatarItemTable,
    inventory: &[i32],
    page: usize,
    cell: usize,
) -> Option<ShopItemView<'a>> {
    let index = page.checked_mul(MYROOM_BAG_CELLS)?.checked_add(cell)?;
    let item_id = *inventory.get(index)?;
    equipped_item_view(table, item_id)
}

/// Visible bag rows when a caller asks for one slot filter. The
/// unfiltered arm is exactly [`myroom_bag_rows`]; the slot arm pairs
/// the selector ordinal with the exe-pinned record byte `+0x18`
/// (`FUN_004a3730`, file `0xa3730`, `docs/myroom.md` #794). No exe
/// filter is claimed: the join and the arm are ours by design.
#[must_use]
pub fn myroom_bag_rows_with_filter<'a>(
    table: &'a AvatarItemTable,
    inventory: &[i32],
    page: usize,
    filter: MyRoomBagFilter,
) -> Vec<ShopItemView<'a>> {
    let mut owned = myroom_owned_rows(table, inventory);
    if let MyRoomBagFilter::BySlot(slot) = filter {
        let wanted = usize::from(slot);
        owned.retain(|view| {
            avatar_item_by_id(table, view.item_id)
                .is_some_and(|row| usize::from(myroom_record_slot(row)) == wanted)
        });
    }
    let start = page.saturating_mul(MYROOM_BAG_CELLS);
    owned
        .into_iter()
        .skip(start)
        .take(MYROOM_BAG_CELLS)
        .collect()
}

/// One gift-box row: item and song gifts share the page run. The exe's
/// 2001 handler `FUN_0055a350` (VA `0x55a350`, batch
/// `ev_8a6a88006188889749fa7e2933f64941f45fe1e1c0f15794fd7ea28393180d7a`)
/// reads one item-gift count and its type-0 rows, then one song-gift
/// count and its type-1 rows, each appended to the `0x24`-stride run by
/// `FUN_005647e0` (`ev_fefecb64456637d9e97cfe80f677ad524822f2180cbd3244a602178ec19c3e86`),
/// so item rows always precede song rows. Names resolve from parsed data
/// (item table record `+0x1c`, song catalog record `+0x6c`; `FUN_0051f1a0`,
/// `ev_bfa8ca832160b7f86b631959b051281af2fcdff2395daf35950e905ff1055573`);
/// unknown ids skip exactly like the equipment rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MyRoomGiftView {
    /// Gift id (`GiftItemInfo`/`GiftMusicInfo`).
    pub gift_id: i32,
    /// Item id or song id being claimed.
    pub resource_id: i32,
    /// Resolved resource name (owned: item table and song catalog
    /// are different sources with different borrows).
    pub name: String,
    /// Gifter nickname.
    pub sender: String,
    /// True for song gifts, false for item gifts.
    pub is_music: bool,
}

/// Gift-box rows in the 2001 run order: item gifts first, then song
/// gifts, matching `FUN_0055a350`'s two consecutive counted loops.
#[must_use]
pub fn myroom_gift_views(
    table: &AvatarItemTable,
    songs: &[SelectMusicSong],
    character: &CharacterInfo,
) -> Vec<MyRoomGiftView> {
    let mut views = Vec::new();
    for gift in &character.item_gifts {
        if let Some(view) = gift_item_view(table, gift) {
            views.push(view);
        }
    }
    for gift in &character.music_gifts {
        if let Some(view) = gift_music_view(songs, gift) {
            views.push(view);
        }
    }
    views
}

/// One item gift resolved against the item table (`None` for
/// unknown ids — one bad id never blanks the box).
fn gift_item_view(table: &AvatarItemTable, gift: &GiftItemInfo) -> Option<MyRoomGiftView> {
    let item_id = u32::try_from(gift.item_id).ok()?;
    if item_id == 0 {
        return None;
    }
    let row = avatar_item_by_id(table, item_id)?;
    Some(MyRoomGiftView {
        gift_id: gift.gift_id,
        resource_id: gift.item_id,
        name: row.name.clone(),
        sender: gift.sender.clone(),
        is_music: false,
    })
}

/// One song gift resolved against the staged song catalog (`None`
/// for unlisted songs).
fn gift_music_view(songs: &[SelectMusicSong], gift: &GiftMusicInfo) -> Option<MyRoomGiftView> {
    let wanted = u32::try_from(gift.music_id).ok()?;
    let song = songs.iter().find(|song| song.song_id == wanted)?;
    Some(MyRoomGiftView {
        gift_id: gift.gift_id,
        resource_id: gift.music_id,
        name: song.title.clone(),
        sender: gift.sender.clone(),
        is_music: true,
    })
}

/// Gift-box pages over the staged box run (`len / 5` rounded up; zero
/// for an empty box, matching `FUN_004a8dc0`,
/// `ev_66d684d8ebb6f8e7f949aee0c0750bd8040ff1ba0d1dc74daf77be678514d10f`).
#[must_use]
pub fn myroom_gift_pages(views: &[MyRoomGiftView]) -> usize {
    views.len().div_ceil(MYROOM_GIFT_CELLS)
}

/// Gift pager digit record index for one of the four `0x15500054..57`
/// digit controls (`FUN_004a94b0`, VA `0x4a94b0`,
/// `ev_4409ec68b644d38b0cfa8769163a8d2fd3f2a94e7ae53c9c999154de0eee81e5`).
/// The exe writes the 1-based frame word (`frame = digit + 1`); this
/// returns the 0-based staged record. Codes are 0x54 current ones,
/// 0x55 current tens, 0x56 count ones, 0x57 count tens.
#[must_use]
pub const fn myroom_gift_page_digit(
    code: u32,
    page: usize,
    pages: usize,
    empty_rows: bool,
) -> Option<usize> {
    let offset = match code.checked_sub(MYROOM_GIFT_PAGE_FIRST_CODE) {
        Some(value) if value < MYROOM_GIFT_PAGE_DIGITS => value,
        _ => return None,
    };
    let digit = match offset {
        0 => {
            if page < 9 && empty_rows {
                0
            } else {
                (page + 1) % 10
            }
        }
        1 => {
            if page < 9 {
                0
            } else {
                (page + 1) / 10
            }
        }
        2 => {
            if pages < 10 {
                pages
            } else {
                pages % 10
            }
        }
        _ => {
            if pages < 10 {
                0
            } else {
                pages / 10
            }
        }
    };
    Some(if digit > 9 { 9 } else { digit })
}

/// Visible gift-box rows: the box run sliced to one page of
/// [`MYROOM_GIFT_CELLS`] cells.
#[must_use]
pub fn myroom_gift_page(views: &[MyRoomGiftView], page: usize) -> &[MyRoomGiftView] {
    let start = page.saturating_mul(MYROOM_GIFT_CELLS);
    let rows = views.get(start..).unwrap_or(&[]);
    rows.get(..rows.len().min(MYROOM_GIFT_CELLS)).unwrap_or(&[])
}

/// Identity captions from fetched character data: nickname, level,
/// cash point (`N PT`), experience, next-up exp (the exe's 99-entry
/// level threshold), win-rate (staged wins/battles percent), and
/// penalties. The numeric formats are exe-pinned at file `0xa7a80`
/// (EV `ev_21ce4a71...`): `" %d"` for level, exp and next-up,
/// `"Lv %d"` for penalty level, `"%d"` for penalty count.
/// Cash wallets live on the
/// single [`WalletState`] now ([`myroom_wallet_captions` paints the
/// O2/MUSIC/ITEM cash controls), so they stay out of this record.
/// Money controls without a pinned source (`MGAME_MONEY`,
/// `O2JAM_MONEY`, `O2MONEY`, `CHARGEMONEY`), rank, guild, free-info,
/// skill counts and notice stay unpainted — their mapping is OPEN
/// (`docs/myroom.md`).
#[must_use]
pub fn myroom_win_rate_text(character: &CharacterInfo) -> String {
    if character.battles <= 0 {
        return "0%".to_owned();
    }
    let wins = i64::from(character.wins.max(0));
    let battles = i64::from(character.battles.max(1));
    let percent = (wins * 100 / battles).clamp(0, 100);
    format!("{percent}%")
}

pub fn myroom_next_up_exp_text(character: &CharacterInfo) -> String {
    next_up_threshold(character.level).map_or_else(String::new, |threshold| format!(" {threshold}"))
}

pub fn myroom_identity_captions(character: &CharacterInfo) -> Vec<(u32, String)> {
    vec![
        (MYROOM_NICKNAME_CODE, character.nickname.clone()),
        (MYROOM_LEVEL_CODE, format!(" {}", character.level)),
        (
            MYROOM_CASH_POINT_CODE,
            format!("{} PT", character.cash_point),
        ),
        (MYROOM_EXP_CODE, format!(" {}", character.experience)),
        (MYROOM_NEXTUPEXP_CODE, myroom_next_up_exp_text(character)),
        (MYROOM_WINRATE_CODE, myroom_win_rate_text(character)),
        (
            MYROOM_PENALTY_COUNT_CODE,
            character.penalty_count.to_string(),
        ),
        (
            MYROOM_PENALTY_LEVEL_CODE,
            format!("Lv {}", character.penalty_level),
        ),
    ]
}

pub const fn myroom_p0_verdict(code: u32) -> Option<&'static str> {
    match code {
        MYROOM_ALARM_CODE | MYROOM_ALARM_POPUP_CODE => {
            Some("MESSENGER_ALARM P0: image only, no wire read - paints nothing new")
        }
        MYROOM_NOTICE_TEXT_CODE | MYROOM_NOTICEBOARD_CODE => {
            Some("NOTICE P0: content OPEN like waiting NOTICE - paints nothing")
        }
        _ => None,
    }
}

/// Money captions from the single wallet: the G and W readouts and
/// the three cash TEXT controls read [`WalletState`], never the
/// character record, so the shop readout and the MyRoom plate stay
/// one source (`--` until the matching wire words arrive; the 2001
/// record and the purchase replies are the only feeds). The 5029
/// body's two words are exe-settled (`docs/shop-buy.md`, file
/// `0x163900`): word 1 feeds the shared gem slot, word 2 the wallet
/// cash slot that inks W.
#[must_use]
pub fn myroom_wallet_captions(state: &WalletState) -> Vec<(u32, String)> {
    vec![
        (MYROOM_MGAME_MONEY_CODE, wallet_amount_caption(state.gem)),
        (
            MYROOM_O2JAM_MONEY_CODE,
            wallet_amount_caption(state.cash_point),
        ),
        (MYROOM_O2CASH_CODE, wallet_amount_caption(state.o2_cash)),
        (
            MYROOM_MUSICCASH_CODE,
            wallet_amount_caption(state.music_cash),
        ),
        (MYROOM_ITEMCASH_CODE, wallet_amount_caption(state.item_cash)),
    ]
}

/// Gift captions for the staged box run: the gift count plus the
/// selected cell's resource name and sender (blank until picked).
/// The cell counts within the visible `page`, matching the painted
/// cells. The count format is ours-by-design (no exe caption bytes
/// pinned).
#[must_use]
pub fn myroom_gift_captions(
    views: &[MyRoomGiftView],
    page: usize,
    cell: Option<usize>,
) -> Vec<(u32, String)> {
    let picked = cell.and_then(|index| myroom_gift_page(views, page).get(index));
    vec![
        (MYROOM_GIFT_NUM_CODE, views.len().to_string()),
        (
            MYROOM_GIFT_ITEMNAME_CODE,
            picked.map_or_else(String::new, |view| view.name.clone()),
        ),
        (
            MYROOM_GIFT_SENDER_CODE,
            picked.map_or_else(String::new, |view| view.sender.clone()),
        ),
    ]
}

#[cfg(test)]
mod myroom_tab_guards {
    use super::*;
    use crate::avatar::PlacementRole;
    use o2jam_render::Rect;

    fn staged(code: u32) -> ScenePlacement {
        ScenePlacement {
            role: PlacementRole::Clone,
            id: String::new(),
            code,
            sprite: None,
            rect: Rect {
                x: 10,
                y: 10,
                w: 20,
                h: 20,
            },
        }
    }

    /// `FUN_004a3ee0` cases `0x1520002d/2e` (VA `0x4a3ee0`,
    /// `ev_90a2ae1e7e5e8fb8ed6e15e7dd14bd47131ff0c0dab458eb7877bd781a5cc891`):
    /// `+0x354` current, `+0x358` count; previous holds at 0, next
    /// clamps at count-1. Seam: pure page clamp.
    #[test]
    fn myroom_bag_page_clamps_at_both_ends() {
        let mut state = MyRoomState::new();
        state.turn_bag_page(MyRoomStep::Previous, 3);
        assert_eq!(state.bag_page(), 0);
        state.turn_bag_page(MyRoomStep::Next, 3);
        assert_eq!(state.bag_page(), 1);
        state.turn_bag_page(MyRoomStep::Next, 3);
        assert_eq!(state.bag_page(), 2);
        state.turn_bag_page(MyRoomStep::Next, 3);
        assert_eq!(state.bag_page(), 2);
        state.turn_bag_page(MyRoomStep::Previous, 3);
        assert_eq!(state.bag_page(), 1);
    }

    /// `FUN_004a49f0` (VA `0x4a49f0`,
    /// `ev_90a2ae1e7e5e8fb8ed6e15e7dd14bd47131ff0c0dab458eb7877bd781a5cc891`):
    /// type 5 forces slot 11, types 0x0f..=0x12 force slot 0, other
    /// types keep the record byte, and the record byte must stay below
    /// 17 before the replace-11 clamp. Seam: pure slot derivation.
    #[test]
    fn myroom_equip_slot_type_range_override() {
        assert_eq!(myroom_equip_slot(1, 3), Some(3));
        assert_eq!(myroom_equip_slot(5, 3), Some(11));
        assert_eq!(myroom_equip_slot(0x0F, 3), Some(0));
        assert_eq!(myroom_equip_slot(0x12, 3), Some(0));
        assert_eq!(myroom_equip_slot(1, 17), None);
        assert_eq!(myroom_equip_slot(0x0F, 17), None);
    }

    /// `FUN_004a8ba0` (VA `0x4a8ba0`,
    /// `ev_40c9febc25d0b5f0865e018b1ff0613e135b84b7e03e699d787af6fb93103a61`)
    /// enables the gift-row family only while `DAT_00779924 != 0`.
    /// Live chain: visit_side(MyRoom) -> ScreenGame::paint_side ->
    /// paint_scene_figures_selected -> myroom_tab_kept.
    #[test]
    fn gift_row_art_stays_hidden_on_the_my_bag_face() {
        // Live caller chain: `visit_side(MyRoom)` stages the bound art
        // -> `ScreenGame::paint_side` -> `paint_scene_figures_selected`
        // -> `myroom_tab_kept`. Oracle: v4 myroom pair
        // (`~/scratch/paired-shots-v4/states/myroom`) has no potion
        // icons or gift `이동` buttons on the empty MY BAG face; the
        // exe's tab painter (`FUN_004a8ba0`, file 0xa8ba0) shows the
        // gift row family only on the PRESENT BOX tab.
        for code in [MYROOM_GIFT_TYPE_IMAGE_CODE, MYROOM_GIFT_MOVE_CODE] {
            assert!(
                !myroom_tab_kept(&staged(code), MyRoomLowerTab::Bag),
                "gift row art {code:#x} must not ink on MY BAG"
            );
            assert!(myroom_tab_kept(&staged(code), MyRoomLowerTab::Gifts));
        }
    }

    /// `FUN_004a49f0`/`FUN_004a73b0` skip equipment slot 11: codes
    /// `0x15600013..1d` map to slots 0..10 and `0x1560001e..22` to
    /// 12..16 (`ev_90a2ae1e7e5e8fb8ed6e15e7dd14bd47131ff0c0dab458eb7877bd781a5cc891`,
    /// `ev_f32d05291d0b31c67564906d8e376c486dfb8e513ebbce8c77a0cac4da276310`).
    /// Seam: pure code-to-well table.
    #[test]
    fn myroom_well_codes_skip_equipment_slot_eleven() {
        assert_eq!(
            myroom_well_slot_for_code(MYROOM_SLOT_IMAGE_FIRST_CODE + 10),
            Some(10)
        );
        assert_eq!(
            myroom_well_slot_for_code(MYROOM_SLOT_IMAGE_FIRST_CODE + 11),
            Some(12)
        );
        assert_eq!(
            myroom_well_slot_for_code(MYROOM_SLOT_IMAGE_FIRST_CODE + 15),
            Some(16)
        );
        assert_eq!(myroom_well_code_for_slot(11), None);
        assert_eq!(
            myroom_well_code_for_slot(12),
            Some(MYROOM_SLOT_IMAGE_FIRST_CODE + 11)
        );
        assert_eq!(
            myroom_well_code_for_slot(16),
            Some(MYROOM_SLOT_IMAGE_FIRST_CODE + 15)
        );
    }
}
