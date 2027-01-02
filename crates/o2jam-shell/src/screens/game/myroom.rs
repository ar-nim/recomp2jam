//! Avatar-room screen behavior moved out of `ScreenGame` (#139).
//!
//! Staging, selection, equip/gift actions, captions, and the room
//! painter live with the other per-screen modules. The methods stay
//! on `ScreenGame`, so every live caller keeps its name and path.

use std::collections::HashMap;

use super::shop::EquippedAvatarBlock;
use super::ui_effect::UiEffectId;
use super::ScreenGame;
use crate::avatar::{avatar_item_by_id, AvatarFigure, ScenePlacement};
use crate::screen::Screen;
use crate::screens::paint::{
    myroom_button_hover_frame, myroom_notice_board_frame, myroom_pc_room_mark_frame,
    myroom_pc_room_mark_kept, paint_gift_view_sheet, paint_myroom_data, paint_myroom_figure,
    paint_myroom_slot_icons, paint_screen, rect_hit, GiftViewPage,
};
use crate::screens::side::{
    myroom_action_at, myroom_bag_cell_row, myroom_bag_page_digit, myroom_button_body_code,
    myroom_equip_slot, myroom_freeinfo_captions, myroom_gift_captions, myroom_gift_page,
    myroom_gift_page_digit, myroom_gift_pages, myroom_gift_views, myroom_identity_captions,
    myroom_panel_kept, myroom_rank_caption, myroom_record_slot, myroom_tab_kept,
    myroom_wallet_captions, myroom_worn_well_items, MyRoomAction, MyRoomLowerTab,
    MyRoomMessengerState, MyRoomNotice, MyRoomPanel, MyRoomState, SideScreen, MYROOM_ALARM_CODE,
    MYROOM_ALARM_POPUP_CODE, MYROOM_BAG_CAPACITY_SLOTS, MYROOM_BAG_CELLS, MYROOM_NOTICE_TEXT_CODE,
    MYROOM_RANK_CODE, MYROOM_SELECT_CODE,
};
use o2jam_file::AvatarItemTable;
use o2jam_net::gift::{ClaimGift, GiftMessage, GiftType, ReadGiftMessage};
use o2jam_net::shop::{EnterShop, EquipItem, EquipItemResponse, ExitShop};
use o2jam_net::{CharacterInfo, WireMessage};
use o2jam_render::Frame;

use crate::screens::sheet_controls::gift_view::{GiftViewPress, GiftViewSheet, CHROME_CODES};

/// Notice posted when a worn well's id has no owned-bag record.
/// Exact bytes read from the oracle at file `0x2491f4` (VA
/// `0x6491f4`, cp949); the ticket's "connection lost" gloss is
/// contradicted by the string, so the exe text wins (EV
/// Ceiling on the MyRoom per-slot count vector after a 5005 reply.
pub(super) const MYROOM_COUNT_CAP: u32 = 999;

/// Nickname-item confirm, exact bytes read at file `0x2487f8`.
pub(super) const NICKNAME_ITEM_CONFIRM: &str = "\n현재 사용중이신 닉네임을 \n변경할 수 있는 아이템입니다.\n\n사용 후 아이템은 사라집니다.\n\n아이템을 사용하시겠습니까?";
/// Penalty-reset-item confirm, exact bytes at file `0x248788`.
pub(super) const PENALTY_ITEM_CONFIRM: &str =
    "\n패널티 레벨을 'O' 으로\n초기화 시켜주는 아이템입니다.\n\n사용 후 아이템은 사라집니다.\n\n아이템을 사용하시겠습니까?";
/// Slot-expansion-item confirm, exact bytes at file `0x248718`.
pub(super) const EXPANSION_ITEM_CONFIRM: &str =
    "\n현재 사용중이신 슬롯을 \n확장할 수 있는 아이템입니다.\n\n사용 후 아이템은 사라집니다.\n\n아이템을 사용하시겠습니까?";

/// Follow-up request the exe sends on the music arm of 5024. The
/// numeric opcode is `0x1392`; our table names 5010 SyncMusicPurchase
/// (the enrichment gloss called it 5026, which is `0x13a2`). The
/// game meaning on this arm stays OPEN with a live gifted-account tap.
pub(super) const GIFT_MUSIC_FOLLOWUP_COMMAND: u16 = 0x1392;

/// Vacate confirm pattern at file `0x248a90` (VA `0x648a90`).
pub(super) const VACATE_CONFIRM_PATTERN: &str =
    "아이템 : {name}\n\n이 아이템을 비우시면 보상 받을 수 없습니다.";

/// Which action an OK on a MyRoom confirm sheet commits. ITEMSELL OK
/// is not local-only: it sends 5002 (`FUN_004a4c50(2,4,1)` ->
/// `FUN_004a4df0(0x138a,0,0)`) and does not clear or restage the slot;
/// the 5003 reply owns the figure/well update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MyRoomConfirmAction {
    /// Queue the 5002 sell request for the named worn item; the worn
    /// slot stays unchanged until the 5003 reply.
    VacateSlot {
        /// Equipment array index
        slot: usize,
        /// Item id the confirm named; a changed slot is left alone.
        item_id: i32,
    },
    /// Spend one special bag item after its confirm sheet.
    UseSpecialItem {
        /// Special item family, from the record's type byte.
        kind: SpecialItemKind,
        /// Selected bag cell, the exe's first request word.
        selection: i32,
        /// Item id, the exe's second request word where present.
        item_id: i32,
    },
}

/// The three special bag-item families the exe's bag-cell dispatch
/// opens confirms for (`FUN_004a3ee0`, file `0xa41d4`..`0xa42ac`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SpecialItemKind {
    /// Record type `0x19`: nickname change (file `0x2487f8`).
    Nickname,
    /// Record type `0x1a`: penalty reset (file `0x248788`).
    PenaltyReset,
    /// Record type `0x1b`: slot expansion (file `0x248718`).
    BagExpansion,
}

impl SpecialItemKind {
    /// Classify one item-record type byte, `None` for ordinary items.
    #[must_use]
    pub(crate) const fn from_item_type(item_type: u32) -> Option<Self> {
        match item_type & 0xFF {
            0x19 => Some(Self::Nickname),
            0x1A => Some(Self::PenaltyReset),
            0x1B => Some(Self::BagExpansion),
            _ => None,
        }
    }

    /// Exact confirm caption read from the oracle's byte tables.
    #[must_use]
    pub(crate) const fn confirm_text(self) -> &'static str {
        match self {
            Self::Nickname => NICKNAME_ITEM_CONFIRM,
            Self::PenaltyReset => PENALTY_ITEM_CONFIRM,
            Self::BagExpansion => EXPANSION_ITEM_CONFIRM,
        }
    }
}

/// One MyRoom confirm sheet: the exe's exact caption plus the local
/// edit its OK commits. CANCEL only closes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MyRoomConfirm {
    /// Caption inked into the staged TEXT rect
    pub(crate) text: String,
    /// Local edit queued behind the OK press
    pub(crate) action: MyRoomConfirmAction,
}

impl ScreenGame {
    /// Stage the avatar-item table (`Itemdata_Korea.dat`): bag, equip
    /// and gift name source. Staging never moves the flow.
    pub fn set_myroom_items(&mut self, table: AvatarItemTable) -> &mut Self {
        self.myroom_items = Some(table);
        self
    }

    /// Stage fetched character data (`GetCharacterInfo` 2001):
    /// equipment, inventory, gifts, identity and cash captions.
    /// Staging never moves the flow.
    pub fn set_myroom_character(&mut self, character: CharacterInfo) -> &mut Self {
        // The character record feeds the single wallet (#202): its
        // cash lands here, and every money caption paints from the
        // wallet afterwards — never from this record again.
        self.wallet.apply_character_cash(&character);
        self.shop
            .stage_player_identity(character.level, &character.nickname);
        self.equipped_block = Some(EquippedAvatarBlock::from_character(&character));
        self.myroom_character = Some(character);
        self.restage_shop_avatar();
        self
    }

    /// Fetched character data (`GetCharacterInfo` 2001), if the live
    /// boot staged it (`None` until the windowed entries fetch on
    /// channel login).
    #[must_use]
    pub fn myroom_character(&self) -> Option<&CharacterInfo> {
        self.myroom_character.as_ref()
    }

    /// Live avatar-room selection (slot pick, bag/gift pages+cursors).
    #[must_use]
    pub const fn myroom(&self) -> MyRoomState {
        self.myroom
    }

    /// Show the other upper-right MyRoom face. The baked STATUS badge
    /// (`0x15203034`) reaches this through `click_myroom_side`;
    /// the exe dispatcher writes no wire frame on that arm.
    pub fn show_myroom_panel(&mut self, panel: MyRoomPanel) -> &mut Self {
        self.myroom.show_panel(panel);
        self
    }

    /// Total pager pages: the exe's pager count word `+0x358` is the
    /// staged bag capacity divided by ten (`FUN_004a3730` / reply
    /// `0x13ad`), not the number of occupied rows (v3 frame 01/03).
    pub(super) fn myroom_bag_pager_pages(&self) -> usize {
        self.staged_bag_capacity
            .max(MYROOM_BAG_CAPACITY_SLOTS)
            .div_ceil(MYROOM_BAG_CELLS)
    }

    /// Gift-box pages over the staged box run (0 without data).
    #[must_use]
    fn myroom_gift_page_count(&self) -> usize {
        match (&self.myroom_items, &self.myroom_character) {
            (Some(table), Some(character)) => {
                let views = myroom_gift_views(table, &self.catalog_songs, character);
                myroom_gift_pages(&views)
            }
            _ => 0,
        }
    }

    /// Staged gift pager inputs for `myroom_gift_page_digit`: page,
    /// page count and whether the box run is empty.
    pub(super) fn myroom_gift_digit_state(&self) -> (usize, usize, bool) {
        match (&self.myroom_items, &self.myroom_character) {
            (Some(table), Some(character)) => {
                let views = myroom_gift_views(table, &self.catalog_songs, character);
                (
                    self.myroom.gift_page(),
                    myroom_gift_pages(&views),
                    views.is_empty(),
                )
            }
            _ => (self.myroom.gift_page(), 0, true),
        }
    }

    /// Avatar-room click over the side overlay: the staged `.bnd`
    /// placement whose code dispatches and whose rect contains the
    /// point drives one [`MyRoomAction`]. BACK returns to the
    /// opening lobby; other clicks land on the selection state.
    /// The flow screen shares no dispatch: the transition map has
    /// no lobby edge into it, so only the overlay routes here.
    pub fn click_myroom_side(&mut self, x: i32, y: i32) {
        if self.side != Some(SideScreen::MyRoom) {
            return;
        }
        let action = myroom_action_at(&self.side_placements, self.myroom.lower_tab(), x, y);
        match action {
            Some(MyRoomAction::BackToLobby) => {
                // The exe's BACK case cues slot 0x23, changes state
                // and sends 5007 (FUN_004a3ee0 case 0x15200002, file
                // 0xa4057); the session bridge owns the wire, the
                // shell the return.
                self.cue_ui_effect(UiEffectId::MyRoomBack);
                if self.leave_side() {
                    self.outbox.pending_exit_shop = Some(ExitShop);
                }
            }
            Some(MyRoomAction::OpenShop) => {
                // GOSHOP picks the same runtime state as Room ITEMSHOP:
                // FUN_004a3ee0 case 0x15200003 (file 0xa3ee0) calls
                // ChangeState(3), the pick FUN_0048fd20 case 0x13200008
                // (file 0x8fd20) makes before sending 5006. This site
                // sends no frame, so a scene change owns the whole arm.
                // The shell rejects nested sides, so leave MyRoom first.
                if self.leave_side() {
                    self.visit_side(SideScreen::Shop);
                }
            }
            Some(MyRoomAction::ToggleStatusBadge) => self.toggle_myroom_status_badge(),
            Some(action) => self.apply_myroom_action(action),
            None => {}
        }
    }

    /// Flip the upper-right face on the exe's baked STATUS badge.
    /// The dispatcher case (`FUN_004a3ee0`, file `0xa3ee0`,
    /// `ev_a91d2baf…96d6030`) writes the state face word from the
    /// badge's own flag and sends no frame. Statics do not pin that
    /// flag's writer; the live-4 pack in `docs/myroom.md` pins the
    /// two-press round trip used here.
    fn toggle_myroom_status_badge(&mut self) {
        let next = if self.myroom.panel() == MyRoomPanel::Inventory {
            MyRoomPanel::Status
        } else {
            MyRoomPanel::Inventory
        };
        self.show_myroom_panel(next);
    }

    /// Apply one avatar-room action to the selection state (BACK
    /// aside: callers own the leave). Equip and claim resolve
    /// against staged data and queue their exe-pinned wire bodies
    /// for the session bridge; without staged rows the press
    /// records nothing. Server-driven proofs ride a scripted stub
    /// behind this seam and stay labeled ASSUMED, never exe proof.
    fn apply_myroom_action(&mut self, action: MyRoomAction) {
        match action {
            MyRoomAction::SelectSlot(slot) => self.myroom.record_slot_press(slot),
            MyRoomAction::ShowBagTab => self.myroom.show_lower_tab(MyRoomLowerTab::Bag),
            MyRoomAction::ShowGiftTab => self.myroom.show_lower_tab(MyRoomLowerTab::Gifts),
            MyRoomAction::BagPage(step) => {
                let pages = self.myroom_bag_pager_pages();
                self.myroom.turn_bag_page(step, pages);
            }
            MyRoomAction::PickBagCell(cell) => self.apply_myroom_bag_pick(cell),
            MyRoomAction::GiftPage(step) => {
                let pages = self.myroom_gift_page_count();
                self.myroom.turn_gift_page(step, pages);
            }
            MyRoomAction::PickGiftCell(cell) => self.apply_myroom_gift_cell_pick(cell),
            MyRoomAction::PressWornWell(well) => self.apply_myroom_well_press(well),
            MyRoomAction::ToggleStatusBadge => self.toggle_myroom_status_badge(),
            MyRoomAction::ApplyEquip => self.apply_myroom_equip(),
            MyRoomAction::ClaimGift => self.apply_myroom_claim(),
            MyRoomAction::VacateSlot => self.apply_myroom_vacate(),

            MyRoomAction::BagSort => self.apply_myroom_bag_sort(),
            MyRoomAction::MessengerLiveness => {
                let notice = match self.myroom.messenger_state() {
                    MyRoomMessengerState::Disconnected => MyRoomNotice::MessengerUnavailable,
                    MyRoomMessengerState::Loading => MyRoomNotice::MessengerLoading,
                    MyRoomMessengerState::Available => MyRoomNotice::MessengerModal,
                };
                self.post_myroom_notice(notice);
            }
            MyRoomAction::OpenConference => {
                self.post_myroom_notice(MyRoomNotice::Conference);
            }
            MyRoomAction::ShowWebAvatar => {
                // The handler plays sound 13 and hands the pinned copy
                // to the UI helper (files 0xa3eb0/0xa4960). The helper's
                // browser-vs-notice outcome is OPEN; we show its copy.
                self.cue_ui_effect(UiEffectId::WebAvatarNotice);
                self.post_myroom_notice(MyRoomNotice::WebAvatar);
            }

            // Scene-changing arms own their leave and visit in
            // `click_myroom_side`; nothing here may enter a nested side.
            MyRoomAction::OpenShop | MyRoomAction::BackToLobby => {}
        }
    }

    /// Pick one owned bag cell: record the cursor and queue the
    /// exe's 5004 immediately. The send case (file `0xa4bb6`..`0xa4bcb`)
    /// derives the slot from the record's type/slot bytes and passes
    /// the clicked bag index as the second word; the worn id it reads
    /// is never appended. The server's 5005 then owns the visible
    /// restage, so the pick itself mirrors no local equipment.
    fn apply_myroom_bag_pick(&mut self, cell: usize) {
        // Face gate (`FUN_004a3ee0` / `FUN_004a49f0` bag arms): both
        // dispatchers answer only while the face getter
        // `FUN_004a77c0` (file `0xa77c0`) reads zero. The shell's
        // face word is the panel: Inventory is zero, Status is
        // non-zero (writer: the `0x15203034` badge case through
        // `FUN_004a77e0`, file `0xa77e0`). Evidence
        // `ev_9ffe393b11a18702d38ac485cc5b70ae627c6264afb712bcddeeb2dd2a737dc5`.
        if self.myroom.panel() != MyRoomPanel::Inventory {
            return;
        }
        let Some(row_item_id) = self.myroom_items.as_ref().and_then(|table| {
            self.myroom_character.as_ref().and_then(|character| {
                myroom_bag_cell_row(table, &character.inventory, self.myroom.bag_page(), cell)
                    .map(|row| row.item_id)
            })
        }) else {
            return;
        };
        self.myroom.pick_bag_cell(Some(cell));
        // Exe bag arm (`FUN_004a3ee0`): a record pair that differs
        // from the staged default pair records the index and cues
        // slot `0x18` before the special-type confirms. A staged
        // row here always carries a non-zero id (zero ids never
        // become rows), which is the shell form of that compare.
        self.cue_ui_effect(UiEffectId::MyRoomBagCellPress);
        let Some((item_type, record_slot)) = self
            .myroom_items
            .as_ref()
            .and_then(|table| avatar_item_by_id(table, row_item_id))
            .map(|row| (row.item_type, myroom_record_slot(row)))
        else {
            return;
        };
        let Some(slot) = myroom_equip_slot(item_type, record_slot) else {
            return;
        };
        let global_index = self
            .myroom
            .bag_page()
            .saturating_mul(MYROOM_BAG_CELLS)
            .saturating_add(cell);
        let Ok(bag_index) = i32::try_from(global_index) else {
            return;
        };
        self.outbox.pending_equip = Some(EquipItem {
            slot: i32::from(slot),
            item_id: bag_index,
        });
        if let Some(kind) = SpecialItemKind::from_item_type(item_type) {
            self.myroom_notice = None;
            self.myroom_confirm = Some(MyRoomConfirm {
                text: kind.confirm_text().to_owned(),
                action: MyRoomConfirmAction::UseSpecialItem {
                    kind,
                    selection: bag_index,
                    item_id: i32::try_from(row_item_id).unwrap_or(0),
                },
            });
        }
    }

    /// Apply a successful 5005 equip reply: the exe repaints the wells
    /// and bag from its staged records, advances the count vector for
    /// the answered slot (capped at 999, file `0x4a54e0` reply arm)
    /// and clears the cell cursor now that the rows have moved.
    /// Painting is already a projection of staged data; this seam
    /// changes only the server-confirmed state.
    pub fn apply_myroom_equip_reply(&mut self, response: &EquipItemResponse) {
        let Some(tail) = response.tail else {
            return;
        };
        if let Ok(slot) = usize::try_from(tail.slot_select) {
            if let Some(count) = self.myroom_counts.get_mut(slot) {
                *count = count.saturating_add(1).min(MYROOM_COUNT_CAP);
            }
        }
        self.myroom.pick_bag_cell(None);
    }

    /// BAGSORT press: queue the empty 5038 RefershBag frame. The
    /// exe's send builder writes only the opcode and length word for
    /// this case (`0x4a540f`, file `0xa540f`); the 5039 reply repaints
    /// the bag and the failure string is filed at `0x248f40`.
    fn apply_myroom_bag_sort(&mut self) {
        self.outbox.queue_myroom_send(5038, Vec::new());
    }

    /// Equip the selected bag cell: the slot derives from the item
    /// record exactly like the exe derives it (`docs/equip.md` —
    /// type 5 forces slot 11, else the record slot byte, below 17),
    /// then the 5004 body queues for the session bridge and the
    /// staged worn set mirrors it. Without a picked cell, staged
    /// rows, or a derivable slot the press records nothing.
    pub(super) fn apply_myroom_equip(&mut self) {
        let Some(cell) = self.myroom.bag_cell() else {
            return;
        };
        let page = self.myroom.bag_page();
        let staged = self.myroom_items.as_ref().and_then(|table| {
            self.myroom_character.as_ref().and_then(|character| {
                myroom_bag_cell_row(table, &character.inventory, page, cell).map(|row| row.item_id)
            })
        });
        let Some(item_id) = staged else {
            return;
        };
        let record = self
            .myroom_items
            .as_ref()
            .and_then(|table| avatar_item_by_id(table, item_id))
            .map(|row| (row.item_type, myroom_record_slot(row)));
        let Some((item_type, record_slot)) = record else {
            return;
        };
        let Some(slot) = myroom_equip_slot(item_type, record_slot) else {
            return;
        };
        let Ok(item_word) = i32::try_from(item_id) else {
            return;
        };
        self.outbox.pending_equip = Some(EquipItem {
            slot: i32::from(slot),
            item_id: item_word,
        });
        if let Some(character) = self.myroom_character.as_mut() {
            character.equipment[usize::from(slot)] = item_word;
        }
        self.restage_worn_figure();
    }

    /// Press one worn equipment well: the exe passes the well
    /// ordinal as the 5004 slot word and the owned-bag index its
    /// worn-id selector finds as the second word (`FUN_004a49f0`,
    /// files `0xa4aec`/`0xa4af4`; selector `0x537dd0`). A missing id
    /// posts the file `0x2491f4` notice and queues no send. The live
    /// mouse event reaches this seam through the staged well rect;
    /// which native event fires the exe handler stays OPEN (#793).
    fn apply_myroom_well_press(&mut self, well: u8) {
        // Same face gate as the bag arm (`FUN_004a49f0` well arm):
        // the whole arm sits inside the `FUN_004a77c0` zero test,
        // so on the Status face the press cues nothing, sends
        // nothing and posts no refusal notice.
        if self.myroom.panel() != MyRoomPanel::Inventory {
            return;
        }
        let bag_index = {
            let Some(character) = self.myroom_character.as_ref() else {
                return;
            };
            let Some(worn_id) = character.equipment.get(usize::from(well)).copied() else {
                return;
            };
            if worn_id == 0 {
                return;
            }
            character.inventory.iter().position(|id| *id == worn_id)
        };
        // Exe well-press arm (FUN_004a49f0, file 0xa49f0): a worn
        // item cues slot 0x1f before the equip send or its refusal;
        // an empty well above cues nothing.
        self.cue_ui_effect(UiEffectId::MyRoomWellPress);
        let Some(bag_index) = bag_index else {
            self.post_myroom_notice(MyRoomNotice::WornWellMiss);
            return;
        };
        let Ok(item_id) = i32::try_from(bag_index) else {
            return;
        };
        self.outbox.pending_equip = Some(EquipItem {
            slot: i32::from(well),
            item_id,
        });
    }

    /// Vacate the selected slot per exe case `0x15200004`: an empty
    /// cell posts the file `0x2491c0` notice, ids `0x23/0x24` the file
    /// `0x248acc` refusal, and any other item opens the file `0x248a90`
    /// no-compensation confirm. Its OK queues the exe 5002 sell body
    /// (`FUN_004a4c50(2,4,1)` -> `FUN_004a4df0(0x138a,0,0)`) and does
    /// not clear or restage the equipment cell; the 5003 reply owns the
    /// figure/well update (`docs/myroom.md`). The button-ordinal to
    /// equipment-slot identity is ours-by-design.
    fn apply_myroom_vacate(&mut self) {
        let slot = usize::from(self.myroom.selected_slot());
        let Some(item_id) = self
            .myroom_character
            .as_ref()
            .and_then(|character| character.equipment.get(slot))
            .copied()
        else {
            return;
        };
        if item_id == 0 {
            self.post_myroom_notice(MyRoomNotice::VacateNoSelection);
            self.myroom_confirm = None;
            return;
        }
        if item_id == 0x23 || item_id == 0x24 {
            self.post_myroom_notice(MyRoomNotice::VacateDefault);
            self.myroom_confirm = None;
            return;
        }
        let item_name = self
            .myroom_items
            .as_ref()
            .and_then(|table| {
                u32::try_from(item_id)
                    .ok()
                    .and_then(|id| avatar_item_by_id(table, id))
            })
            .map_or_else(|| item_id.to_string(), |row| row.name.clone());
        self.myroom_notice = None;
        self.myroom_confirm = Some(MyRoomConfirm {
            text: VACATE_CONFIRM_PATTERN.replace("{name}", &item_name),
            action: MyRoomConfirmAction::VacateSlot { slot, item_id },
        });
    }

    /// Build the exe's 5023 body for one staged gift cell. `GiftType`
    /// follows the picked run (item or song); the attributive byte
    /// stays false because the countable-stack lookup is unpinned on
    /// this path. No staged box row means no claim.
    fn staged_gift_claim(&self, cell: Option<usize>) -> Option<ClaimGift> {
        let cell = cell?;
        let page = self.myroom.gift_page();
        let picked = self.myroom_items.as_ref().and_then(|table| {
            self.myroom_character
                .as_ref()
                .map(|character| myroom_gift_views(table, &self.catalog_songs, character))
        });
        let views = picked?;
        let view = myroom_gift_page(&views, page).get(cell)?;
        let gift_type = if view.is_music {
            GiftType::Music
        } else {
            GiftType::Item
        };
        Some(ClaimGift {
            gift_type,
            gift_id: view.gift_id,
            resource_id: view.resource_id,
            is_attributive: false,
        })
    }

    /// Press one gift cell: the exe stores the derived index at state
    /// `+0xb4` and calls the 5023 send builder immediately
    /// (`FUN_004a3ee0`, files `0xa4622`/`0xa4f98`, batch
    /// `ev_98c80087639c627a56d0e117afa77ea934b0dd7f5db1673eaf744680a0bb48f1`).
    /// The separate MOVE control `0x15500053` has no exe dispatcher case
    /// and remains an ours-by-design fallback for an unsent claim; it
    /// never doubles a queued press.
    fn apply_myroom_gift_cell_pick(&mut self, cell: usize) {
        self.myroom.pick_gift_cell(Some(cell));
        if let Some(claim) = self.staged_gift_claim(Some(cell)) {
            self.outbox.pending_gift_claim = Some(claim);
        }
    }

    /// MOVE fallback (`0x15500053`, no exe dispatcher case): queue the
    /// selected gift's 5023 only when the cell press has not already
    /// queued one.
    fn apply_myroom_claim(&mut self) {
        if self.outbox.pending_gift_claim.is_some() {
            return;
        }
        if let Some(claim) = self.staged_gift_claim(self.myroom.gift_cell()) {
            self.outbox.pending_gift_claim = Some(claim);
        }
    }

    /// MyRoom money captions from the single wallet (the O2/MUSIC/
    /// ITEM cash TEXT controls): the same state the shop readout and
    /// both post-purchase refreshes share.
    #[must_use]
    pub fn myroom_money_captions(&self) -> Vec<(u32, String)> {
        myroom_wallet_captions(&self.wallet)
    }

    /// Avatar room: staged art when present, else the flat card.
    /// Staged character and item rows paint the bag names, gift
    /// names, and identity captions into their staged `.bnd` rects;
    /// without staged data the art paints alone (oracle-neutral).
    /// Slot selection, equip commit, bag/gift pagers, and gift claim
    /// ride [`Self::click_myroom_side`]; vacate OK queues the exe 5002
    /// sell body and leaves the slot and figure unchanged until the 5003
    /// reply fold (`docs/myroom.md`); BACK queues the pinned 5007 exit,
    /// GOSHOP mounts the Item Shop state without an extra send (#802, #856).
    pub(super) fn paint_myroom(&self, frame: &mut Frame<'_>, now_ms: u64) {
        match self.scene_art(Screen::Myroom) {
            Some(art) => {
                let panel = self.myroom.panel();
                let tab = self.myroom.lower_tab();
                let pass_word = self.myroom_pass.word;
                let (gift_page, gift_pages, gift_empty) = self.myroom_gift_digit_state();
                art.paint_backdrop_live_selected(
                    frame,
                    Screen::Myroom,
                    |placed| {
                        myroom_panel_kept(placed, panel)
                            && myroom_tab_kept(placed, tab)
                            && myroom_pc_room_mark_kept(placed, pass_word)
                            && placed.code != MYROOM_ALARM_POPUP_CODE
                            // The selection frame's staged rect is the
                            // dead (0,0) origin (`docs/myroom.md`): the
                            // captured faces never show it there, and
                            // `paint_myroom_selection` repaints the same
                            // body over a picked populated cell.
                            && placed.code != MYROOM_SELECT_CODE
                            // Button bodies mount only on hover (below);
                            // their dim rest plates are baked into the
                            // backdrop sheet.
                            && !myroom_button_body_code(placed.code)
                            && placed.code != MYROOM_ALARM_CODE
                    },
                    |placed| {
                        myroom_notice_board_frame(placed, &art.figures)
                            .or_else(|| {
                                myroom_gift_page_digit(
                                    placed.code,
                                    gift_page,
                                    gift_pages,
                                    gift_empty,
                                )
                            })
                            .or_else(|| {
                                myroom_bag_page_digit(
                                    placed.code,
                                    self.myroom.bag_page(),
                                    self.myroom_bag_pager_pages(),
                                )
                            })
                            .or_else(|| myroom_pc_room_mark_frame(placed, pass_word, &art.figures))
                            // Kept panel faces (SLOTCOVER/STATUS/INFO)
                            // are owner-visible bodies: the panel
                            // selector shows their record 0. OPEN: the
                            // per-control frame setter is not statically
                            // pinned for every kept control; matched
                            // MyRoom captures pin the visible rest art.
                            .or(Some(0))
                    },
                );
                // Hover mount over the baked rest plate, frame 0
                // (same arm as the side path in `paint_side`).
                if let Some((pointer_x, pointer_y)) = self.pointer {
                    crate::avatar::paint_scene_figures_selected(
                        frame,
                        &art.placements,
                        &art.figures,
                        |placed| {
                            myroom_button_body_code(placed.code)
                                && myroom_panel_kept(placed, panel)
                                && myroom_tab_kept(placed, tab)
                                && rect_hit(&placed.rect, pointer_x, pointer_y)
                        },
                        |placed| myroom_button_hover_frame(placed, &art.figures),
                    );
                }
                paint_myroom_figure(frame, &art.placements, self.myroom_worn_figure(), now_ms);
                self.paint_myroom_overlay(frame, &art.placements, &art.figures);
            }
            None => paint_screen(frame, Screen::Myroom),
        }
    }

    /// Staged worn figure behind the avatar-room portrait: the same
    /// stack the Room lobby slot and the Result banner show (kept live
    /// by the login staging and the equip restage hook), so the MyRoom
    /// portrait always wears the current equipment. `None` until the
    /// live boot stages a character with a stackable archive.
    pub(super) fn myroom_worn_figure(&self) -> Option<&AvatarFigure> {
        self.room_avatar.as_ref()
    }

    /// Avatar-room rows and captions over staged placements: the
    /// visible bag names, gift names, and identity/gift captions.
    /// Reads staged data only — without a staged item table and
    /// character nothing paints (no fallback geometry is invented).
    pub(super) fn paint_myroom_overlay(
        &self,
        frame: &mut Frame<'_>,
        placements: &[ScenePlacement],
        figures: &HashMap<String, AvatarFigure>,
    ) {
        let Some(table) = self.myroom_items.as_ref() else {
            return;
        };
        let Some(character) = self.myroom_character.as_ref() else {
            return;
        };
        let page = self.myroom.bag_page();
        let bag: Vec<String> = (0..MYROOM_BAG_CELLS)
            .map(|cell| {
                myroom_bag_cell_row(table, &character.inventory, page, cell)
                    .map_or_else(String::new, |row| row.name.to_string())
            })
            .collect();
        let views = myroom_gift_views(table, &self.catalog_songs, character);
        let page_gifts = myroom_gift_page(&views, self.myroom.gift_page());
        let gifts: Vec<String> = page_gifts.iter().map(|view| view.name.clone()).collect();
        paint_myroom_slot_icons(
            frame,
            placements,
            &myroom_worn_well_items(table, &character.equipment),
            &self.shop_item_portraits,
        );
        // Identity fields belong to the status face; the exe's default
        // Inventory face hides them with the rest of that plate (#369).
        let mut captions = if self.myroom.panel() == MyRoomPanel::Status {
            let mut status = myroom_identity_captions(character);
            // STATUS rank from the staged web word (FUN_004a7a80,
            // EV ev_4ba373ad…). Its wire source stays OPEN.
            if let Some(rank) = myroom_rank_caption(self.myroom_rank_word) {
                status.push((MYROOM_RANK_CODE, rank));
            }
            // FREEINFO lines and skill rows live on the status
            // plate (their rects sit inside `MYROOM_USERINFO_CODE`);
            // on the Inventory face that plate is hidden, so the
            // lines hide with it instead of inking over the slot
            // grid. Wire source of the pass word stays OPEN
            // (EV ev_bf4287e7…).
            status.extend(myroom_freeinfo_captions(&self.myroom_pass));
            status
        } else {
            Vec::new()
        };
        // Money paints from the single wallet (#202): the character
        // record fed it at staging, purchases refresh it after.
        captions.extend(myroom_wallet_captions(&self.wallet));
        captions.extend(myroom_gift_captions(
            &views,
            self.myroom.gift_page(),
            self.myroom.gift_cell(),
        ));
        if let Some(MyRoomNotice::NoticeBoard { text }) = self.myroom_notice() {
            captions.push((MYROOM_NOTICE_TEXT_CODE, text.clone()));
        }
        paint_myroom_data(
            frame,
            placements,
            figures,
            self.myroom,
            &bag,
            &gifts,
            &captions,
        );
    }

    /// Mount the `DIALOG_GIFTVIEW` sheet from a 5018 answer's row run.
    ///
    /// Exe chain: the wire handler (`FUN_00490950`, VA `0x490950`, file
    /// `0x90950`) derives the gift-run count and posts scene message
    /// `0xc` when it is not zero; the pump (`FUN_00476330`, VA `0x476330`,
    /// file `0x76330`) constructs `CDGiftView` (`FUN_0045a0d0`) and shows
    /// it. The answer body itself carries nothing the sheet reads — the
    /// rows come from the run the reader staged, so our client mounts
    /// from the decoded rows and no byte layout is invented.
    ///
    /// A second answer leaves an open sheet alone: the pump dispatches
    /// only when the packed scene word differs from the last one at
    /// `+0x178` (VA `0x476330`, file `0x76330`), and it constructs a
    /// fresh dialog for a changed word, which always opens at page `0`.
    pub fn mount_gift_view(&mut self, rows: &[GiftMessage]) {
        if rows.is_empty() || self.gift_view.is_some() {
            return;
        }
        self.gift_view = Some(GiftViewSheet::mount(rows.to_vec()));
    }

    /// True while the gift-view sheet owns input and paints.
    #[must_use]
    pub const fn gift_view_open(&self) -> bool {
        self.gift_view.is_some()
    }

    /// The mounted gift-view page state, for paint and for guards.
    #[must_use]
    pub fn gift_view(&self) -> Option<&GiftViewSheet> {
        self.gift_view.as_ref()
    }

    /// Close the sheet. The four chrome arms are the only pinned exits
    /// in our client: no exe teardown site for a state change is read.
    fn close_gift_view(&mut self) {
        self.gift_view = None;
    }

    /// Apply one staged gift-view chrome press.
    ///
    /// OK closes and (while no gift box sheet is open) reads the viewed
    /// messages out; GO_TO_GIFTBOX does the same read-out, closes, and
    /// re-enters MyRoom with the exe's empty `5006` send
    /// (`FUN_00490950` case `0xc` requests state `4` through
    /// `FUN_00478c50`, plays cue slot `10` through `FUN_00551870`, then
    /// sends `0x138e`); LEFT and RIGHT restage the page.
    fn press_gift_view(&mut self, code: u32) {
        // No client path opens a gift-box sheet, so the exe's
        // already-open gate never holds here (`FUN_00556680`, file
        // `0x556680`). Which word makes it true stays OPEN.
        let gift_box_open = false;
        let Some(sheet) = self.gift_view.as_mut() else {
            return;
        };
        match sheet.press(code, gift_box_open) {
            GiftViewPress::Closed { read } => {
                self.close_gift_view();
                self.read_out_gift_messages(&read);
            }
            GiftViewPress::ReenteredMyRoom { read } => {
                self.close_gift_view();
                self.read_out_gift_messages(&read);
                self.reenter_myroom_from_gift_view();
            }
            GiftViewPress::Paged | GiftViewPress::Kept => {}
        }
    }

    /// One `ReadGiftMessage` 5019 per remembered id, then erase those
    /// records from the staged run. `FUN_004953f0` (VA `0x4953f0`, file
    /// `0x953f0`) sends `0x139b` through the send slot and removes the
    /// matching `0x168`-stride record; its returned remaining count feeds
    /// `DAT_00768b74`, whose reader stays OPEN.
    fn read_out_gift_messages(&mut self, ids: &[i32]) {
        if ids.is_empty() {
            return;
        }
        for id in ids {
            let read = ReadGiftMessage {
                gift_message_id: *id,
            };
            self.queue_myroom_send(ReadGiftMessage::COMMAND, read.encode_body());
        }
        if let Some(character) = self.myroom_character.as_mut() {
            character
                .item_gifts
                .retain(|row| !ids.contains(&row.gift_id));
            character
                .music_gifts
                .retain(|row| !ids.contains(&row.gift_id));
        }
    }

    /// GO_TO_GIFTBOX navigation: the exe requests pending state `4`
    /// through `FUN_00478c50` (VA `0x478c50`, file `0x78c50`: `+0x54 = id`,
    /// `+0x4c = +0x50`) and sends one empty `5006` (`0x138e`). State `4`
    /// is the MyRoom board in our mapping — the same helper carries `2`
    /// for the Room board and `3` for the Item Shop — and this client
    /// keeps the side it is on, so only the send is modelled.
    fn reenter_myroom_from_gift_view(&mut self) {
        if self.side != Some(SideScreen::MyRoom) {
            self.visit_side(SideScreen::MyRoom);
        }
        self.outbox.pending_enter_shop = Some(EnterShop);
    }

    /// Gift-view chrome code under a native pointer, from the staged
    /// rects. The block stages rebased (`stage_gift_view_sheet`), so
    /// these placements are canvas-absolute. `None` for every other
    /// placement: the sheet still swallows the click as a modal dialog.
    #[must_use]
    pub fn gift_view_control_at(&self, x: i32, y: i32) -> Option<u32> {
        let art = self
            .gift_view_art
            .as_ref()
            .filter(|art| art.has_figures())?;
        art.placements
            .iter()
            .filter(|placed| CHROME_CODES.contains(&placed.code))
            .find(|placed| rect_hit(&placed.rect, x, y))
            .map(|placed| placed.code)
    }

    /// One click on the mounted sheet: a chrome hit runs its arm, every
    /// other press is swallowed.
    pub fn click_gift_view(&mut self, x: i32, y: i32) {
        if let Some(code) = self.gift_view_control_at(x, y) {
            self.press_gift_view(code);
        }
    }

    /// Paint the mounted sheet over the host board. The gift-view art
    /// carries no fallback: without staged figures nothing paints.
    pub(super) fn paint_gift_view(&self, frame: &mut Frame<'_>) {
        let (Some(sheet), Some(art)) = (
            self.gift_view(),
            self.gift_view_art.as_ref().filter(|art| art.has_figures()),
        ) else {
            return;
        };
        paint_gift_view_sheet(
            frame,
            art,
            &GiftViewPage {
                row: sheet.shown(),
                digits: sheet.digits(),
            },
        );
    }
}
