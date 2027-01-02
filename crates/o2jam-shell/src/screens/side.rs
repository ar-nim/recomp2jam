//! Side screens reachable from the lobbies (`docs/lifecycle.md` §12).
//!
//! Channel, room, and waiting each link to the shop, music shop, my
//! room, planet, lanking, payment, and tutorial views. Unlike the
//! main-flow scenes, these never use flat-color stand-ins: every
//! view paints real archive art through [`load_scene_figures`].

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use super::super::avatar::{
    avatar_item_by_id, bind_scene_rects, load_archive_sprite, load_scene_figures,
    paint_scene_figures, paint_scene_figures_selected, scene_block, scene_sprite_names,
    AvatarFigure, ScenePlacement,
};
use super::super::playing::{RECEPTOR_FRAME_MS, TUTORIAL_FRAMES_PER_LANE};
use super::super::screen::Screen;
use super::messenger_controls::whisper::is_sheet_control;
use o2jam_file::OJN_LEVEL_COUNT;
use o2jam_file::{
    AvatarItemRow, AvatarItemTable, Bnd, ChartMask, ControlBlock, ControlList, InstalledMusic,
    OjnListEntry, OjnMidGroupEntry,
};
use o2jam_net::play::MusicListAnswer;
use o2jam_net::shop::{
    SellItemResponse, SyncItemPurchasePrefix, SyncItemPurchaseWallets, SyncMusicPurchaseResponse,
};
use o2jam_net::wallet::{
    FreePassType, SyncCashPointResponse, SyncFreePassResponse, SyncFreePassResult,
};
use o2jam_net::{
    CharacterInfo, CreateRoom, GameMode, GameStatsUpdate, JoinedRoom, KeyMode,
    KeyModeDescriptorChanged, RankDelta, RankEntry, SetRoomParams,
};
use o2jam_render::{Frame, Rect};

mod myroom;
mod myroom_freeinfo;
mod myroom_notice;
mod myroom_status;

pub use self::myroom::*;
pub use self::myroom_freeinfo::{myroom_freeinfo_captions, MyRoomPassInfo};
pub use self::myroom_notice::MyRoomNotice;
pub use self::myroom_status::{myroom_rank_caption, next_up_threshold, NEXT_UP_THRESHOLDS};

/// Item-shop block (`CStateShop`, 164 decl entries).
pub const SHOP_BLOCK: &str = "STATE_SHOP";
/// Item-shop layout (186 rects).
pub const SHOP_BIND_FILE: &str = "State_ItemShop.bnd";
/// Song-shop block (`CStateMShop`, 107 decl entries).
pub const MUSIC_SHOP_BLOCK: &str = "STATE_MUSICSHOP";
/// Song-shop layout (138 rects).
pub const MUSIC_SHOP_BIND_FILE: &str = "State_MShop.bnd";
/// Avatar-room block (106 decl entries; `CStateMyroom`).
pub const MYROOM_BLOCK: &str = "STATE_MYROOM";
/// Avatar-room layout (111 rects).
pub const MYROOM_BIND_FILE: &str = "State_Myroom.bnd";
/// Solo-mission block (`CStatePlanet`, 17 decl entries).
pub const PLANET_BLOCK: &str = "STATE_PLANET";
/// Solo-mission layout (17 rects).
pub const PLANET_BIND_FILE: &str = "State_Planet.bnd";
/// Ranking block (display-only like channel: no state class).
pub const LANKING_BLOCK: &str = "STATE_LANKING";
/// Ranking layout (73 rects).
pub const LANKING_BIND_FILE: &str = "State_Lanking.bnd";
/// Billing-view block (`CDPayment`).
pub const PAYMENT_BLOCK: &str = "STATE_PAYMENT";
/// Billing-view layout (9 rects).
pub const PAYMENT_BIND_FILE: &str = "State_Payment.bnd";
/// Gift-view block (second `CDPayment` view).
pub const PAYMENT2_BLOCK: &str = "STATE_PAYMENT2";
/// Gift-view layout (12 rects).
pub const PAYMENT2_BIND_FILE: &str = "State_Payment2.bnd";
/// Cash Charge dialog block mounted over the billing host
/// (`ControlList_Interface.txt:1688`, `Dialog_ChargeCash.bnd`).
pub const CASH_CHARGE_DIALOG_BLOCK: &str = "DIALOG_CHARGECASH";
/// Item Shop charge plate (`IDC_BUTTON_SSHOP_CHARGEMONEY`, 0x14200004):
/// `State_ItemShop.bnd` rect 4 `(56,340)-(147,364)` covers the
/// qualified b8 click at `(92,355)`.
pub const SHOP_CHARGE_MONEY_CODE: u32 = 0x1420_0004;
/// ITEMVACATE (`0x14200005`) and CONFERENCE (`0x142000b6`) chrome
/// arms. The vacate arm only runs with the cart flag `0x8cd` clear,
/// then chooses a notice from a confirmation pair and the item code;
/// CONFERENCE posts notice type `0x14` with no text.
pub const SHOP_ITEMVACATE_CODE: u32 = 0x1420_0005;
pub const SHOP_CONFERENCE_CODE: u32 = 0x1420_00B6;
/// MESSENGER host arm (`0x142000b8`, `ev_f3ad15be…`): calls
/// `FUN_004a3060(0)` then branches on the messenger global at
/// `0x7684d8`. No opcode is sent here; the sheet and any 5039/5041
/// wire stay OPEN (`docs/messenger-boot-captures.md` #648).
pub const SHOP_MESSENGER_CODE: u32 = 0x1420_00B8;
/// Alarm lamps advanced by `FUN_004a3060` (`ev_76d8c0b8…`, file
/// `0xa3060`). The spec row names `0x142000b9/ba`; the exe helper
/// resolves the image-class codes `0x145000b9/ba`. The contradiction
/// is kept here, with the exe as behavior oracle.
pub const SHOP_MESSENGER_LAMP_CODES: [u32; 2] = [0x1450_00B9, 0x1450_00BA];
/// Control the exe attaches to the disconnected notice from this arm.
pub const SHOP_MESSENGER_NOTICE_CONTROL: u32 = 0x1320_0048;

/// Messenger branch selected by the two words of global `0x7684d8`
/// before the shop host notice (`FUN_00499760`, file `0x99760`).
/// The writer of those words is OPEN, so callers stage the branch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShopMessengerState {
    /// `+8 == 0`: no messenger session, type-2 notice.
    #[default]
    Disconnected,
    /// `+8 != 0`, `+4 == 0`: loading notice, type 1.
    Loading,
    /// Both words set: type `0x15` notice, no text.
    Available,
}

/// Notice posted by the MESSENGER host press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopMessengerNotice {
    Disconnected,
    Loading,
    Available,
}

impl ShopMessengerNotice {
    /// Exe notice type passed to `FUN_00478c90`.
    #[must_use]
    pub const fn notice_type(self) -> u8 {
        match self {
            Self::Disconnected => 2,
            Self::Loading => 1,
            Self::Available => 0x15,
        }
    }

    /// Control the notice ink names (`None` for the two text notices).
    #[must_use]
    pub const fn notice_control(self) -> Option<u32> {
        match self {
            Self::Disconnected => Some(SHOP_MESSENGER_NOTICE_CONTROL),
            Self::Loading | Self::Available => None,
        }
    }
}

/// Alarm-lamp rects from the staged shop board (`None` codes are
/// absent). Geometry always comes from the parsed `.bnd` placements.
#[must_use]
pub fn shop_messenger_lamp_rects(placements: &[ScenePlacement]) -> Vec<Rect> {
    placements
        .iter()
        .filter(|placed| SHOP_MESSENGER_LAMP_CODES.contains(&placed.code))
        .map(|placed| placed.rect)
        .collect()
}

/// Notice posted by one of the two shop chrome arms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopChromeNotice {
    /// Confirmed vacate: type 1, exe string at VA `0x648af0`.
    VacateConfirmed,
    /// Special item code `0x23`/`0x24`: type 1, string `0x648acc`.
    VacateSpecialItem,
    /// Ordinary vacate: type 2, formatted string `0x648a90`
    /// carrying the staged item word.
    VacateItem(u32),
    /// CONFERENCE: type `0x14`, no text.
    Conference,
    /// Cart-add sheet notice for a catalog row whose kind byte `+0xd` is
    /// 3 (both price words set): type `0x11`, host `0x14200018`, text
    /// formatted with the literal at VA `0x646550`, carrying the row's
    /// item word. The 7.55 modal pump `FUN_00476330` case 17 turns it
    /// into `CDShoppingBagAdd` (VA `0x476d8e` / file `0x76d8e`).
    AddSheet(u32),
}

impl ShopChromeNotice {
    /// Exe notice type (`FUN_00478c90` first argument).
    #[must_use]
    pub const fn notice_type(self) -> u8 {
        match self {
            Self::VacateConfirmed | Self::VacateSpecialItem => 1,
            Self::VacateItem(_) => 2,
            Self::Conference => 0x14,
            Self::AddSheet(_) => 0x11,
        }
    }

    /// Exe notice host word (`FUN_00478c90` second argument); zero for
    /// a notice the arms post without a host control.
    #[must_use]
    pub const fn host(self) -> u32 {
        match self {
            Self::AddSheet(_) => 0x1420_0018,
            Self::VacateConfirmed
            | Self::VacateSpecialItem
            | Self::VacateItem(_)
            | Self::Conference => 0,
        }
    }
}
/// Web client control inside the Cash Charge dialog
/// (`IDC_IMAGE_CHARGECASH_WEB`, 0x83500002); its parent-relative
/// `.bnd` rect stages the exe-pinned client area.
pub const CASH_CHARGE_WEB_CODE: u32 = 0x8350_0002;
/// Close button inside the Cash Charge dialog
/// (`IDC_BUTTON_CHARGECASH_CLOSE`, 0x83200003): the qualified boot-3
/// press at native `(590,23)` lands on its sprite anchor.
pub const CASH_CHARGE_CLOSE_CODE: u32 = 0x8320_0003;
/// Tutorial backdrop in `Playing1.opi` (stub `0x00` block, so no
/// `ControlList` entries; `CStateTutorial`).
pub const TUTORIAL_BACKGROUND_SPRITE: &str = "Playing_TutorialBG.ojs";

/// The seven `KeyEffect_Tutorial_%d.ojs` receptor bodies staged by
/// Tutorial's kit arm (stage VA `0x4dd290`, file `0xdd3e6`), in lane
/// order. Each body carries five frames at its parsed row-487 anchor.
pub const TUTORIAL_RECEPTOR_SPRITES: [&str; 7] = [
    "KeyEffect_Tutorial_1.ojs",
    "KeyEffect_Tutorial_2.ojs",
    "KeyEffect_Tutorial_3.ojs",
    "KeyEffect_Tutorial_4.ojs",
    "KeyEffect_Tutorial_5.ojs",
    "KeyEffect_Tutorial_6.ojs",
    "KeyEffect_Tutorial_7.ojs",
];

/// Bottom-right exit chrome of the tutorial: `Playing_Exit.ojs` at
/// its parsed record anchor `(751,554)`, 42x42 (`docs/opi-pattern.md:54`).
/// The qualified boot1 press `(777,567)` lands inside it and returns
/// the Room board without a modal (`ed1bf56e…7b46`).
pub const TUTORIAL_EXIT_SPRITE: &str = "Playing_Exit.ojs";
/// Fallback hit rect when the exit body is not staged: the same
/// parsed anchor, never an invented point.
pub const TUTORIAL_EXIT_HIT_RECT: Rect = Rect {
    x: 751,
    y: 554,
    w: 42,
    h: 42,
};

/// Instruction bubble (`Guide_Text.ojs`, anchor `(374,297)`, 322x156).
/// The body stores 13 full pages; record 0 bakes the Korean lesson text
/// and the `1/13` counter seen in the B7 exe frame (manifest
/// `064bec85…3272d`, frame `612830b5…e77b8`), so no glyph rasterizer is
/// involved. The exe's page writer selects record `page - 1` (#873).
pub const TUTORIAL_INSTRUCTION_SPRITE: &str = "Guide_Text.ojs";

/// Coach figure (`Guide_Ani.ojs`, anchor `(645,350)`, 138x183). The 12
/// records are one autonomous animation; the exe arms mode 3 with a
/// 66 ms record step and wraps back to record 0 after record 11 (#873).
pub const TUTORIAL_COACH_SPRITE: &str = "Guide_Ani.ojs";

/// Number of lesson records in `Guide_Text.ojs`.
const TUTORIAL_TEXT_RECORDS: usize = 13;
/// Number of animation records in `Guide_Ani.ojs`.
const TUTORIAL_COACH_RECORDS: u64 = 12;
/// Record step armed by the exe at file `0x10edf` (VA `0x42f400`): the
/// generic sprite tick (`0x42f040`) advances mode 3 every `0x42` ms and
/// writes `record - 1` through `0x41e0f0`.
const TUTORIAL_COACH_FRAME_MS: u64 = 0x42;

/// Which staged sprite records the tutorial paint shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TutorialGuideFrames {
    /// `Guide_Text.ojs` record: page N selects record N - 1.
    pub instruction: usize,
    /// `Guide_Ani.ojs` record from the pinned 66 ms animation step.
    pub coach: usize,
}

impl TutorialGuideFrames {
    /// Resolve the two guide records from the #868 page clock.
    #[must_use]
    pub fn for_page_and_chart_ms(page: usize, chart_ms: u64) -> Self {
        let coach_step = (chart_ms / TUTORIAL_COACH_FRAME_MS) % TUTORIAL_COACH_RECORDS;
        Self {
            instruction: page.saturating_sub(1).min(TUTORIAL_TEXT_RECORDS - 1),
            coach: usize::try_from(coach_step).unwrap_or(0),
        }
    }
}

/// One tutorial paint's clock and key state. Grouping them keeps the
/// painter's interface small while the page clock stays owned by the
/// caller that advances it.
#[derive(Debug, Clone, Copy)]
pub struct TutorialPaintState<'a> {
    /// Records selected for this paint.
    pub frames: TutorialGuideFrames,
    /// Pressed/released lane caps for this paint.
    pub key_lights: &'a TutorialKeyLights,
    /// Wall clock used by the painted key-light step.
    pub now_ms: u64,
}

/// Lit tutorial kit lanes. Each press starts a five-frame cap/glow
/// animation; an up (or a scene exit) restores the rest frame. The
/// tutorial's tally stays untouched: these are key lights, not
/// judgements (qualified boot2 key frames keep COOL/BAD/GOOD/MISS 0).
#[derive(Debug, Clone, Copy, Default)]
pub struct TutorialKeyLights {
    pressed_at_ms: [Option<u64>; 7],
}

impl TutorialKeyLights {
    /// Arm one lane's press animation.
    pub fn press(&mut self, lane: usize, now_ms: u64) {
        if let Some(started) = self.pressed_at_ms.get_mut(lane) {
            *started = Some(now_ms);
        }
    }

    /// Clear one lane on release.
    pub fn release(&mut self, lane: usize) {
        if let Some(started) = self.pressed_at_ms.get_mut(lane) {
            *started = None;
        }
    }

    /// Clear every lane when the tutorial closes.
    pub fn clear(&mut self) {
        self.pressed_at_ms = [None; 7];
    }

    /// Which of a lane's five kit frames to show now: rest (0) until
    /// pressed, then one frame per pinned 45 ms receptor step.
    #[must_use]
    pub fn frame_index(&self, lane: usize, now_ms: u64) -> usize {
        let Some(started) = self.pressed_at_ms.get(lane).copied().flatten() else {
            return 0;
        };
        let step = 1 + now_ms.saturating_sub(started) / RECEPTOR_FRAME_MS;
        usize::try_from(step)
            .ok()
            .filter(|index| *index < TUTORIAL_FRAMES_PER_LANE)
            .unwrap_or(0)
    }
}

/// Lane carried by a `KeyEffect_Tutorial_%d.ojs` body name (1-based
/// in the exe), or `None` for any other staged sprite.
#[must_use]
pub fn tutorial_key_lane(sprite: &str) -> Option<usize> {
    let number = sprite
        .strip_prefix("KeyEffect_Tutorial_")?
        .strip_suffix(".ojs")?
        .parse::<u8>()
        .ok()?;
    let lane = usize::from(number.checked_sub(1)?);
    (lane < 7).then_some(lane)
}

/// Side views from lifecycle §12 (state IDs in
/// `ControlList_Interface.txt`; counts in `docs/file-formats/opi.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SideScreen {
    /// Item shop (`CStateShop`).
    Shop,
    /// Song shop (`CStateMShop`, `jsBuyMusic` bridge).
    MusicShop,
    /// Avatar room (`CItemManager`, `CPlayerInfo`).
    MyRoom,
    /// Solo missions (`CStatePlanet`).
    Planet,
    /// Rankings (display-only, no state class).
    Lanking,
    /// Billing views (`CDPayment`: payment + gift).
    Payment,
    /// Guided play (`CStateTutorial`).
    Tutorial,
}

/// Every side screen, in lifecycle §12 order.
pub const ALL_SIDE_SCREENS: [SideScreen; 7] = [
    SideScreen::Shop,
    SideScreen::MusicShop,
    SideScreen::MyRoom,
    SideScreen::Planet,
    SideScreen::Lanking,
    SideScreen::Payment,
    SideScreen::Tutorial,
];

impl SideScreen {
    /// `ControlList` block (`None`: tutorial is a stub-only block).
    #[must_use]
    pub const fn block_name(self) -> Option<&'static str> {
        match self {
            SideScreen::Shop => Some(SHOP_BLOCK),
            SideScreen::MusicShop => Some(MUSIC_SHOP_BLOCK),
            SideScreen::MyRoom => Some(MYROOM_BLOCK),
            SideScreen::Planet => Some(PLANET_BLOCK),
            SideScreen::Lanking => Some(LANKING_BLOCK),
            SideScreen::Payment => Some(PAYMENT_BLOCK),
            SideScreen::Tutorial => None,
        }
    }

    /// `.bnd` layout file (`None`: tutorial has no bind file).
    #[must_use]
    pub const fn bind_file(self) -> Option<&'static str> {
        match self {
            SideScreen::Shop => Some(SHOP_BIND_FILE),
            SideScreen::MusicShop => Some(MUSIC_SHOP_BIND_FILE),
            SideScreen::MyRoom => Some(MYROOM_BIND_FILE),
            SideScreen::Planet => Some(PLANET_BIND_FILE),
            SideScreen::Lanking => Some(LANKING_BIND_FILE),
            SideScreen::Payment => Some(PAYMENT_BIND_FILE),
            SideScreen::Tutorial => None,
        }
    }

    /// Owning client class (`None`: display-only blocks like channel).
    #[must_use]
    pub const fn state_class(self) -> Option<&'static str> {
        match self {
            SideScreen::Shop => Some("CStateShop"),
            SideScreen::MusicShop => Some("CStateMShop"),
            SideScreen::MyRoom => Some("CStateMyroom"),
            SideScreen::Lanking => None,
            SideScreen::Planet => Some("CStatePlanet"),
            SideScreen::Payment => Some("CDPayment"),
            SideScreen::Tutorial => Some("CStateTutorial"),
        }
    }

    /// Scene-BGM cue this side screen enters with: the `(id, repeat)`
    /// its entry passes the exe's scene-music selector (file `0x151820`
    /// = VA `0x551820`, forwards `(id, loop)` to the bank behind
    /// `soundmgr[0x76832C] + 0x340C0`). The `id` is a one-based record
    /// over `Music/BGM.ojm`; [`o2jam_audio::BGM_SILENCE_ID`] (`-1`)
    /// stops the channel. Pinned per-scene table
    /// (`docs/coverage-audit.md` "Fresh pins", re-read 2026-11-11):
    ///
    /// | Side screen | id | loop |
    /// |---|---|---|
    /// | Shop (`CStateShop`) | 4 | loop |
    /// | MusicShop (`CStateMShop`) | 10 (decimal) | loop |
    /// | MyRoom | 5 | loop |
    /// | Planet (`CStatePlanet`) | 9 | loop |
    /// | Payment / Payment2 (`CDPayment`) | 3 | loop |
    /// | Lanking / Tutorial | silence `-1` | — |
    ///
    /// The music-shop entry pushes decimal `10` (record 10 names the
    /// shop track); the audit's `0x10` shorthand is corrected the
    /// same way [`Screen::bgm_cue`](super::super::screen::Screen::bgm_cue)
    /// corrects it. Lanking has no state class, so it cues silence.
    /// Tutorial has no `BGM.ojm` cue: its state-enter helper loads
    /// `Tutorial.ojm` and calls its playback helper (exe files
    /// `0xf0a50`/`0xf0ab0`, #499), so `ScreenGame` cues record 1 of
    /// that bank at entry instead of this table's `-1`.
    /// The launch client (`recomp2jam/src/main.rs`)
    /// delegates its side hook here, so the pairs live in one place
    /// and `ScreenGame` re-cues every side entry through this table.
    #[must_use]
    pub const fn bgm_cue(self) -> (i32, bool) {
        use o2jam_audio::BGM_SILENCE_ID;
        match self {
            SideScreen::Shop => (4, true),
            SideScreen::MusicShop => (10, true),
            SideScreen::MyRoom => (5, true),
            SideScreen::Planet => (9, true),
            SideScreen::Payment => (3, true),
            SideScreen::Lanking | SideScreen::Tutorial => (BGM_SILENCE_ID, false),
        }
    }

    /// Whether this side screen owns the lane keys as gameplay, so
    /// committed key text never falls through to the host lobby's
    /// chat draft (#1317). Exe gate: Room FIRSTSTEP dispatch arm
    /// `0x4902bb` -> entry helper `FUN_00495110` posts pending state
    /// `0xb` via `FUN_00478c50(0xb)` (REA `ev_368b5ab1…`), making
    /// `CStateTutorial` the active state; the Room state's char arm
    /// that feeds its lobby draft is not the active state and never
    /// runs. Only the tutorial claims lane keys this way.
    #[must_use]
    pub const fn owns_lane_keys(self) -> bool {
        matches!(self, SideScreen::Tutorial)
    }
}

/// Full-screen scene slot holding the same declaration State behind
/// one side screen (`state_of_screen` == `state_of_side` for every
/// pair, ticket #136); `None` while the side owns no scene slot
/// (Payment parks in its dedicated slot; Tutorial stages
/// Playing-archive art in its own slot, not a State scene slot).
#[must_use]
pub const fn side_scene_slot(side: SideScreen) -> Option<Screen> {
    match side {
        SideScreen::Shop => Some(Screen::Shop),
        SideScreen::MusicShop => Some(Screen::MusicShop),
        SideScreen::MyRoom => Some(Screen::Myroom),
        SideScreen::Lanking => Some(Screen::Lanking),
        SideScreen::Planet => Some(Screen::Planet),
        SideScreen::Payment | SideScreen::Tutorial => None,
    }
}

/// Whether a lobby may open a side screen: any lobby opens any side
/// (lifecycle §12 transition summary).
#[must_use]
pub const fn can_visit_side(from: Screen, side: SideScreen) -> bool {
    let _ = side;
    from.is_side_lobby()
}

/// Whether a side screen may return to a lobby: any side returns to
/// any lobby.
#[must_use]
pub const fn can_return_side(side: SideScreen, to: Screen) -> bool {
    let _ = side;
    to.is_side_lobby()
}

/// Sprite bodies one block names, in file order (empty for unknown
/// blocks).
fn block_sprite_names(list: &ControlList, block: &str) -> Vec<String> {
    scene_block(list, block).map_or_else(Vec::new, scene_sprite_names)
}

/// Sprite bodies a side screen needs, in block order.
///
/// Bound blocks resolve through their `ControlList` entries; the
/// stub-only tutorial resolves to its `Playing1.opi` backdrop, and
/// payment merges both billing views.
#[must_use]
pub fn side_sprite_names(list: &ControlList, side: SideScreen) -> Vec<String> {
    match side {
        SideScreen::Tutorial => vec![TUTORIAL_BACKGROUND_SPRITE.to_owned()],
        SideScreen::Payment => {
            let mut names = block_sprite_names(list, PAYMENT_BLOCK);
            for name in block_sprite_names(list, PAYMENT2_BLOCK) {
                if !names.contains(&name) {
                    names.push(name);
                }
            }
            names
        }
        _ => side
            .block_name()
            .map_or_else(Vec::new, |block| block_sprite_names(list, block)),
    }
}

/// Load side art from an OPI/OPA archive, skipping missing or
/// undecodable bodies.
#[must_use]
pub fn load_side_figures(archive: &[u8], names: &[String]) -> HashMap<String, AvatarFigure> {
    load_scene_figures(archive, names)
}

/// One item-shop row (`Itemdata_Korea.dat`): id, Korean name, price.
/// Type/param/flag words stay out: their semantics are still TBD
/// (`o2jam-file` docs), so unverified numbers never reach the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopItemView<'a> {
    /// Item id (1-based, table order).
    pub item_id: u32,
    /// Korean item name.
    pub name: &'a str,
    /// Price.
    pub price: u32,
}

/// Borrow one table row as a shop view.
fn shop_item_view(row: &AvatarItemRow) -> ShopItemView<'_> {
    ShopItemView {
        item_id: row.item_id,
        name: &row.name,
        price: row.price,
    }
}

/// Item-shop rows in table order; empty when the table is missing, so
/// the screen paints its art without rows.
#[must_use]
pub fn shop_items(table: &AvatarItemTable) -> Vec<ShopItemView<'_>> {
    table.rows.iter().map(shop_item_view).collect()
}

// --- Item-shop board parity (ticket #21) ---
//
// Eight goods per page under the staged `ITEMBUY1..8` hit areas
// (`0x18..0x1F`, two rows of four on the staged dump). Row names ink
// the staged `ITEMNAME1..8` TEXT templates (`0x2C..0x33`) and the
// parsed `Itemdata_Korea.dat` price inks the staged `ITEMWON1..8`
// TEXT templates (`0x54..0x5B`); the `ITEMGEM1..8` templates stay
// blank (the parsed row carries one price word and the entry `+0x18`
// gem-price join is unpinned — next step: file→entry price mapping
// plus a rig capture at known prices). The item-list pager is the
// staged scroll (`IDC_SCROLL_SSHOP_ITEM`, `0x47`): its LEFT/RIGHT
// children (`0x48`/`0x49`, `Shop_ItemScroll_Left/Right.ojs`) stage
// scroll-relative, so hit-testing offsets them by the staged scroll
// origin — geometry from parsed rects, never literals. Cart
// `BUYITEM` (`0x70`) opens the local `구입 하기` web purchase surface;
// W-a found no `C2S 5000` on the exe socket and the only `5001` was
// BACK-timed (#397). The static send file `0xf3fa8` stays a
// SCRIPTED-GATEWAY reply probe, never the exe buy path. Filters,
// set-item, bag, and gift semantics stay display-only OPEN (next
// step: SendInput sweep on the live shop per the
// `~/scratch/planet-verify/` recipe).

/// Full-bleed BACK rect (`State_ItemShop.bnd` rect 0, code ordinal 1):
/// the tapped BACK press at `(757,580)` leaves the shop and emits the
/// empty `C2S 5007` (`ff522720…ef29b270`, wire `94b2ea8f…a2508`).
/// Code `0x1420_0001` follows the pinned `(code & 0xFFF) - 1` ordinal
/// pairing from `docs/shop.md`; no separate `EXIT` id exists in-block.
pub const SHOP_BACK_CODE: u32 = 0x1420_0001;
/// Static BACK arm (`IDC_BUTTON_SSHOP_BACK`, `0x14200002`): the
/// dispatcher `FUN_00499760` (`ev_f3ad15be…`) cues two UI sounds, changes
/// screen, and virtually sends `0x138f` = 5007 ExitShop — the same exit
/// the tapped full-bleed [`SHOP_BACK_CODE`] plate emits live (#386). The
/// two sound slots are unpinned; no effect is invented.
pub const SHOP_STATIC_BACK_CODE: u32 = 0x1420_0002;
/// GO MYROOM arm (`IDC_BUTTON_SSHOP_GOMYROOM`, `0x14200003`): the same
/// dispatcher changes screen with **no** virtual send (`ev_f3ad15be…`).
/// OPEN (next step): one tapped GO MYROOM frame with a wire tap naming
/// the destination and confirming opcode absence.
pub const SHOP_GOMYROOM_CODE: u32 = 0x1420_0003;
/// First per-row buy button (`IDC_BUTTON_SSHOP_ITEMBUY1`); eight run
/// contiguously through `+7` (block walk + staged dump).
pub const SHOP_ITEMBUY_FIRST_CODE: u32 = 0x1420_0018;
/// Visible item rows per page (eight staged `ITEMBUY` hit areas).
pub const SHOP_ITEM_ROWS: usize = 8;
/// First row-name TEXT template (`IDC_TEXT_SSHOP_ITEMNAME1`); eight
/// run contiguously through `+7`.
pub const SHOP_ITEMNAME_FIRST_CODE: u32 = 0x1440_002C;
/// Player identity TEXT cell (`0x1440002a`). Static pin
/// `ev_3e020a4ada701e31…`: `FUN_004a0660` uses the exe format string
/// `" Lv.%d:%s"` (leading space) with globals `0x77cd20` (level) and
/// `0x77cd05` (nickname). The spec row omits the leading space; the
/// exe format is the behavior oracle.
pub const SHOP_PLAYER_LEVEL_CAPTION_CODE: u32 = 0x1440_002A;
pub const SHOP_LEVEL_CAPTION_PREFIX: &str = " Lv.";
/// Ten SKILLCOUNT TEXT cells `0x144010a7..b0`, positioned by
/// `FUN_004a0660` (`ev_3e020a4ada701e31…`). That function stages no
/// value, so the content source stays OPEN; callers stage counts.
pub const SHOP_SKILLCOUNT_FIRST_CODE: u32 = 0x1440_10A7;
pub const SHOP_SKILLCOUNT_CELLS: usize = 10;
/// First row cash-price TEXT template (`IDC_TEXT_SSHOP_ITEMWON1`);
/// eight run contiguously through `+7`.
pub const SHOP_ITEMWON_FIRST_CODE: u32 = 0x1440_0054;
/// First row gem-price TEXT template (`IDC_TEXT_SSHOP_ITEMGEM1`);
/// eight run contiguously through `+7`. No per-item source is
/// pinned, so ticket #722 inks the exe's observed zero word.
pub const SHOP_ITEMGEM_FIRST_CODE: u32 = 0x1440_005C;
/// Word the exe inks in a visible ITEMGEM cell when no per-item gem
/// price is pinned. The 7.55 entry frame `05b24e64…cb00` reads
/// won `4500` / gem `0` on all four cards (shop A/B audit D3). The
/// table→entry `+0x18` join stays OPEN; this is the observed word,
/// never a derived price.
pub const SHOP_GEM_UNPRICED_WORD: &str = "0";
/// Exe child origin of the item-shop priced/button controls. The
/// 7.55 entry frame (`05b24e64…cb00`, shop A/B audit D1-D3) inks
/// ITEMWON/ITEMGEM 70 px below their raw `.bnd` rects and answers
/// presses on ITEMBUY/ITEMGIFT/ITEMPRE 70 px below theirs. The
/// anchored sprite art already paints at the exe position from the
/// raw rect; only the TEXT ink and the hit rects need the offset.
/// ITEMSHOW and ITEMNAME keep their raw origins (per-cell table).
/// This is the single +70 px declaration: staging and hit tests
/// both read it, so no geometry is copied at the call sites.
pub const SHOP_CHILD_ORIGIN_Y: i32 = 70;

/// Which geometry treatment one shop child needs for the exe's
/// [`SHOP_CHILD_ORIGIN_Y`]. Text ink and art-less buttons have no
/// decoded anchor, so their staged rect itself moves. Anchored
/// buttons keep the raw rect (their sprite anchor already paints
/// at the exe position) and shift only their hit rect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopChildGeometry {
    /// Art-less ITEMWON/ITEMGEM TEXT cell: shift the staged rect.
    TextInk,
    /// ITEMBUY/ITEMPRE with a sprite anchor: shift the hit rect.
    AnchoredButton,
    /// Art-less ITEMGIFT: shift the staged rect (no anchor to move).
    ArtlessButton,
}

/// The child-geometry rule for one shop control code, if it belongs
/// to a priced or clickable child family.
#[must_use]
pub fn shop_child_geometry(code: u32) -> Option<ShopChildGeometry> {
    let in_run = |first: u32| {
        code.checked_sub(first)
            .is_some_and(|slot| slot < SHOP_ITEM_ROWS as u32)
    };
    if [SHOP_ITEMWON_FIRST_CODE, SHOP_ITEMGEM_FIRST_CODE]
        .iter()
        .copied()
        .any(in_run)
    {
        return Some(ShopChildGeometry::TextInk);
    }
    if [SHOP_ITEMBUY_FIRST_CODE, SHOP_ITEMPRE_FIRST_CODE]
        .iter()
        .copied()
        .any(in_run)
    {
        return Some(ShopChildGeometry::AnchoredButton);
    }
    in_run(SHOP_ITEMGIFT_FIRST_CODE).then_some(ShopChildGeometry::ArtlessButton)
}

/// Item-list scroll (`IDC_SCROLL_SSHOP_ITEM`, `0x14022047`): its two
/// notify handlers add/subtract `2 * delta` rows at the offset and
/// repaint the eight goods (`ev_5eb3c20e…`, `ev_7509bf98…`). The
/// shipped `.bnd` stages the parent and its SET arrows at absolute
/// canvas rects. A press on the bare track grabs the thumb to the
/// press pixel: the pump sets its held word and forwards the cursor
/// to its children as `(x + 1, y)`, which runs the composite's own
/// motion tick once with the held word already set (`FUN_0050e8d0`,
/// `FUN_00548940`, `FUN_0050e7c0`). The shell arms that grab from this
/// strip; the two arrows keep their own one-step press.
pub const SHOP_SCROLL_CODE: u32 = 0x1402_2047;
/// The pump's track branch forwards the press to the children as
/// `(x + 1, y)`: the child helper is called with the x word raised by
/// one (`FUN_0050e8d0`, VA `0x50e8d0`, file `0x10e8d0`; the helper
/// `FUN_00548940` stores that point as the compositor cursor). The
/// composite is one of those children, so the tick reads the raised
/// pixel, and a track press lands one track pixel right of the press.
pub const SHOP_SCROLL_FORWARD_X_BIAS: i32 = 1;
/// Rows the shop moves per scrollbar value unit: both notify arms add
/// `2 * delta` to the row offset (`FUN_0049c640` at VA `0x49c640` /
/// file `0x9c640`, `ev_5eb3c20e…`; `FUN_0049c840` at VA `0x49c840` /
/// file `0x9c840`, `ev_7509bf98…`).
pub const SHOP_ROWS_PER_SCROLL_VALUE: i32 = 2;
/// Leading value unit the shop keeps above half the goods count: a
/// catalog landing stages `+0xbc = count/2 + 1 + column` through
/// `FUN_0050f030` (VA `0x50f030`), and that word is the composite's
/// value maximum: `FUN_0050edb0`, `FUN_0050ed00` and `FUN_0050ec20`
/// keep the value at `0..+0xbc - +0xc0`.
pub const SHOP_SCROLL_RANGE_LEAD: i32 = 1;
/// Trailing rows the forward arm resets to when the row offset runs
/// past the goods count: `+0x78 = count/2 - 7` (`FUN_0049c640`). The
/// backward arm has no such reset; it clamps the offset at zero.
pub const SHOP_SCROLL_OVERSHOOT_TRAIL: i32 = 7;
/// The scroll's authored span `+0xc0`: the first integer of the
/// ControlList comment `IDC_SCROLL_SSHOP_ITEM 0X14022047
/// "O2_SBS_HORZ 4 20"`, which the create method parses with
/// `sscanf("%s%d%d")` into `+0xc0` then `+0xbc` (`FUN_0050e320`, VA
/// `0x50e320`, `ev_196e497e…`). The setters keep the value at
/// `0..+0xbc - +0xc0`; the shop overwrites `+0xbc` on every catalog
/// landing, so only the span survives from the authored pair. The
/// shipped value is data, not repo bytes.
pub const SHOP_SCROLL_AUTHORED_SPAN: i32 = 4;
/// Scroll pager children (staged at absolute `.bnd` canvas rects;
/// the parent origin is never added twice).
pub const SHOP_SCROLL_LEFT_CODE: u32 = 0x1420_0048;
pub const SHOP_SCROLL_RIGHT_CODE: u32 = 0x1420_0049;
/// The scroll's two faces, thumb (`SITEMBAR`) and track (`SITEMRANGE`).
/// Neither code has a `.text` literal or an Item Shop dispatch case, so
/// no action resolves from them; the exe's own answer is the scroll
/// composite's press pump: its track branch sets the held word, then
/// re-dispatches the cursor and grabs the value, while its thumb-only
/// branch sets the held word and moves nothing
/// (`docs/pins/control-screening.tsv` rows `0x1420004A`/`0x1420004B`).
/// The shell arms that drag from the staged strip in
/// `ScreenGame::arm_shop_scroll_drag`.
pub const SHOP_SCROLL_THUMB_CODE: u32 = 0x1420_004A;
pub const SHOP_SCROLL_TRACK_CODE: u32 = 0x1420_004B;
/// Bag pager (`IDC_BUTTON_SSHOP_BAGLEFT/RIGHT`): pages the owned
/// panel over the staged `MYBAGITEM1..10` icons.
pub const SHOP_BAG_LEFT_CODE: u32 = 0x1420_004C;
pub const SHOP_BAG_RIGHT_CODE: u32 = 0x1420_004D;
/// Bag page readout, current page (`IDC_IMAGE_SSHOP_LPAGECNT_10/1`):
/// tens then ones (L = current is ASSUMED — the digit pair left of
/// the readout center; next step: rig capture of a bag-page turn).
pub const SHOP_BAG_PAGE_CUR_TENS_CODE: u32 = 0x1450_004E;
pub const SHOP_BAG_PAGE_CUR_ONES_CODE: u32 = 0x1450_004F;
/// Bag page readout, total pages (`IDC_IMAGE_SSHOP_RPAGECNT_10/1`):
/// tens then ones (R = total is ASSUMED, same next step).
pub const SHOP_BAG_PAGE_TOT_TENS_CODE: u32 = 0x1450_0050;
pub const SHOP_BAG_PAGE_TOT_ONES_CODE: u32 = 0x1450_0051;
/// First per-row preview button (`IDC_BUTTON_SSHOP_ITEMPRE1`); eight
/// run contiguously through `+7` (block walk + staged dump). Exe
/// `FUN_00499760` case `0x14200064..0x6b` enters the try-on block only
/// when category byte `+4` is `< 0x18` or `> 0x1b`; the inclusive
/// `0x18..=0x1b` range falls to the epilogue. In the try-on block worn
/// slot `(word +6 >> 7) & 0xf` must be 2 or global `0x77cd28`; slot 2
/// is always try-on-able. An occupied slot (`+0x8ad`) outside
/// categories `0x0b`/`0x16` posts the string at VA `0x648878`
/// (`ev_c1e063a2e2a5eb5c72ae39f8553b514cb447193f39b54670bab76d7e707ed4a3`).
pub const SHOP_ITEMPRE_FIRST_CODE: u32 = 0x1420_0064;
/// Preview clear (`IDC_BUTTON_SSHOP_ITEMBACK`).
pub const SHOP_ITEMBACK_CODE: u32 = 0x1420_006C;
/// Byte width of the equipped block ITEMBACK copies from global
/// `0x77cd00` over object `+0x65` (`ev_f3ad15be…`). The original is a
/// whole-block revert; our model snapshots the worn-equipment slice
/// because the rest of the block is server-authoritative.
pub const SHOP_EQUIPPED_BLOCK_BYTES: usize = 0x2190;
/// Preview comment text (`IDC_TEXT_SSHOP_ITEMCOMMENT`): the tooltip
/// panel the preview name inks (pairing ASSUMED — `ITEMCOMMENT2`
/// mirrors it; next step: rig capture of a preview press).
pub const SHOP_ITEMCOMMENT_CODE: u32 = 0x1440_0085;
/// Owned bag cells per page (ten staged `MYBAGITEM` icons).
pub const SHOP_BAG_CELLS: usize = 10;
/// Cart gem total (`IDC_TEXT_SSHOP_CART_CHECKGEM`): the local cart
/// vector's gem sum (`FUN_0x53c050`, `ev_14b6e27c…`), inked with
/// `FUN_0x4a21a0` (`ev_4a226a16…`); zero prints as `0`.
pub const SHOP_CART_CHECKGEM_CODE: u32 = 0x1440_0074;
/// Cart cash total (`IDC_TEXT_SSHOP_CART_CHECKMONEY`): the local
/// cart vector's won sum, same writer as `CHECKGEM`.
pub const SHOP_CART_CHECKMONEY_CODE: u32 = 0x1440_0075;
/// Avatar-pane figure slot (`IDC_IMAGE_SSHOP_AVATAR`, art-less →
/// staged figure, ticket #196): the equipped (or preview) worn
/// figure paints here on the paint clock, like the room slot.
pub const SHOP_AVATAR_CODE: u32 = 0x1470_0034;
/// Gender buttons (`IDC_BUTTON_SSHOP_GIRL/BOY`). The static dispatcher
/// `FUN_00499760` (`ev_f3ad15be…`) writes the shop object's gender byte
/// `+0x60` (GIRL 1 at VA `0x49a409`, BOY 0 at VA `0x49a4f5`), cues slot
/// `0x1b`, makes the *other* face clickable through `FUN_0049ff10`
/// (VA `0x49ff10`), and calls one of three context refreshers. The two
/// faces pair to the same `.bnd` corners, so which one answers a press
/// is decided by the state flag `+0x24` the press walk reads
/// (`docs/parity/itemshop-live-input-statics.md` §17-19).
pub const SHOP_GIRL_CODE: u32 = 0x1420_2006;
pub const SHOP_BOY_CODE: u32 = 0x1420_2007;
/// UI-effect slot the two gender arms cue (`FUN_00551870(0x1b,0)`).
pub const SHOP_GENDER_SOUND_SLOT: u8 = 0x1b;

/// Gender byte written at object `+0x60` by the GIRL/BOY arms. The
/// variants name the arm (and so the byte value), not the fashions the
/// catalog then filters for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopGender {
    /// `0x14202006` GIRL arm: byte 1.
    Girl,
    /// `0x14202007` BOY arm: byte 0.
    Boy,
}

impl ShopGender {
    /// Value written to the exe's gender byte at `+0x60`.
    #[must_use]
    pub const fn byte(self) -> u8 {
        match self {
            Self::Girl => 1,
            Self::Boy => 0,
        }
    }

    /// Row of the caption table (`DAT_00648530`, `+0x58` stride `0x18`).
    #[must_use]
    pub const fn table_row(self) -> usize {
        self.byte() as usize
    }

    /// The control whose press writes this byte (GIRL arm VA `0x49a409`,
    /// BOY arm VA `0x49a4f5`).
    #[must_use]
    pub const fn button(self) -> u32 {
        match self {
            Self::Girl => SHOP_GIRL_CODE,
            Self::Boy => SHOP_BOY_CODE,
        }
    }

    /// The control that takes a press while this byte stands. Each arm
    /// hands the *other* id to `FUN_0049ff10` (GIRL arm VA `0x49a3f3`,
    /// BOY arm VA `0x49a4df`), which sets that control's `+0x24` to 1 and
    /// this one's to 0.
    #[must_use]
    pub const fn eligible_button(self) -> u32 {
        match self {
            Self::Girl => SHOP_BOY_CODE,
            Self::Boy => SHOP_GIRL_CODE,
        }
    }

    /// The byte the shop entry seeds from the character record's gender
    /// byte (`FUN_004984d0`: zero picks GIRL at VA `0x498797`, any other
    /// value picks BOY at VA `0x498785`).
    #[must_use]
    pub const fn for_record_gender_byte(record_gender_byte: u8) -> Self {
        if record_gender_byte == 0 {
            Self::Boy
        } else {
            Self::Girl
        }
    }
}

/// Which of the three context refreshers a gender or planet press calls.
/// The exe selects by two object words (`+0x5a`, `+0x51`); mapping our
/// screens to those words needs the before/after frame pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShopRefreshContext {
    /// Both words zero: `FUN_0049ead0`.
    #[default]
    Plain,
    /// First word zero, second nonzero: `FUN_0049e2d0`.
    FigurePane,
    /// First word nonzero: `FUN_0049f0c0`.
    SideRole,
}

/// One context-refresh call the exe makes after a gender or planet
/// press. The helper name is a static pin; the argument is the exe's
/// "lucky" word (1 at planet 12, else 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopRefresh {
    /// Refresher the object state selects.
    pub helper: &'static str,
    /// Value passed to the refresher.
    pub argument: u8,
}

impl ShopRefreshContext {
    /// Resolve the refresher and its argument for one press.
    #[must_use]
    pub const fn resolve(self, lucky_view: bool) -> ShopRefresh {
        let helper = match self {
            Self::Plain => "FUN_0049ead0",
            Self::FigurePane => "FUN_0049e2d0",
            Self::SideRole => "FUN_0049f0c0",
        };
        ShopRefresh {
            helper,
            argument: if lucky_view { 1 } else { 0 },
        }
    }
}
/// Category buttons (`IDC_BUTTON_SSHOP_SET/FASHION/ACCESSORY/BEAUTY/
/// INSTRUMENT`): five contiguous codes, none staged live (labeled
/// no-op, same next step).
pub const SHOP_CATEGORY_FIRST_CODE: u32 = 0x1420_100A;
/// Category buttons in the row (five `Shop_Shop*` buttons).
pub const SHOP_CATEGORY_BUTTONS: usize = 5;
/// Submenu buttons (`IDC_BUTTON_SSHOP_SUBMENU1..6`): six contiguous
/// codes, none staged live (labeled no-op, same next step).
pub const SHOP_SUBMENU_FIRST_CODE: u32 = 0x1420_8012;
/// Submenu buttons in the row (six `Shop_SubMenu` buttons).
pub const SHOP_SUBMENU_BUTTONS: usize = 6;
/// Six caption words per gender from `DAT_00648530` (VA `0x648530`,
/// 4-byte words, read via REA `ev_37bbdf86…`). The layout helper
/// `FUN_004a0660` (`ev_3e020a4a…`) indexes this table by submenu slot
/// and gender byte `+0x58`; word `-1` hides the caption, any other
/// word keeps the control's own text template. The word values are
/// resource ids, not caption text; the strings themselves need one
/// qualified frame in both gender states.
pub const SHOP_SUBMENU_CAPTION_WORDS: [[i32; SHOP_SUBMENU_BUTTONS]; 2] = [
    [0x1d, 0x1c, 0x1e, 0x14, 0x16, 0x18],
    [0x13, 0x0d, 0x0a, 0x0e, -1, -1],
];

/// Whether one staged submenu caption paints for the staged gender.
/// Non-submenu placements always paint; before a gender press the
/// entry byte is unpinned, so no caption is hidden by guesswork.
#[must_use]
pub fn shop_submenu_caption_kept(code: u32, gender: Option<ShopGender>) -> bool {
    let Some(slot) = code
        .checked_sub(SHOP_SUBMENU_FIRST_CODE)
        .and_then(|offset| usize::try_from(offset).ok())
    else {
        return true;
    };
    let Some(gender) = gender else {
        return true;
    };
    slot >= SHOP_SUBMENU_BUTTONS || SHOP_SUBMENU_CAPTION_WORDS[gender.table_row()][slot] != -1
}

/// Submenu cue-gate words: the same table at VA `0x648530`, read as
/// five category rows of six slots (row stride `0x18` bytes). The
/// shop dispatcher `FUN_00498bc0` (VA `0x498bc0`, file `0x98bc0`)
/// cues slot `0x0a` on a submenu press only when the word for the
/// selected category byte (`+0x58`) and the pressed slot is not
/// `-1`. Evidence: handler
/// `ev_cc108a2ccc4b35bdccbc42023b9b1b63fba2c2991dbbb5233b357577983f41bf`,
/// table read (128 bytes at VA `0x648530`)
/// `ev_410c6d1860f436b6f87bbb1c085ebf73c18c47b6794fb7ca8ff267a2263e7f80`.
pub const SHOP_SUBMENU_CUE_WORDS: [[i32; SHOP_SUBMENU_BUTTONS]; 5] = [
    [0x1D, 0x1C, 0x1E, 0x14, 0x16, 0x18],
    [0x13, 0x0D, 0x0A, 0x0E, -1, -1],
    [0x0B, 0x08, 0x09, 0x07, 0x0C, -1],
    [0x06, 0x17, 0x05, -1, -1, -1],
    [0x10, 0x12, 0x0F, 0x11, 0x15, -1],
];

/// Whether a submenu press cues: the selected category row names the
/// slot. No category press yet (`None`) reads the entry byte at
/// `+0x58`, which the shop constructor `FUN_00497f60` (VA `0x497f60`,
/// file `0x97f60`) zeroes (dword-array slot `0x16`, byte offset
/// `0x58`), so the entry row is category 0. Evidence
/// `ev_f7d0e7d1b52059ad1b6f766b698b8db4b5ba1c67d670b1e0a6af5411f141f5fc`.
#[must_use]
pub fn shop_submenu_cue_kept(category: Option<usize>, slot: usize) -> bool {
    let category = category.unwrap_or(0);
    SHOP_SUBMENU_CUE_WORDS
        .get(category)
        .is_some_and(|row| row.get(slot).is_some_and(|word| *word != -1))
}

/// First per-row gift button (`IDC_BUTTON_SSHOP_ITEMGIFT1`); eight
/// run contiguously through `+7` (gifting is out of scope: stories
/// 20-21 need exe pins, so all eight land nowhere).
pub const SHOP_ITEMGIFT_FIRST_CODE: u32 = 0x1420_0020;
/// Control ids behind the eight `ITEMGIFT` buttons, in row order.
pub const SHOP_ITEMGIFT_IDS: [&str; 8] = [
    "IDC_BUTTON_SSHOP_ITEMGIFT1",
    "IDC_BUTTON_SSHOP_ITEMGIFT2",
    "IDC_BUTTON_SSHOP_ITEMGIFT3",
    "IDC_BUTTON_SSHOP_ITEMGIFT4",
    "IDC_BUTTON_SSHOP_ITEMGIFT5",
    "IDC_BUTTON_SSHOP_ITEMGIFT6",
    "IDC_BUTTON_SSHOP_ITEMGIFT7",
    "IDC_BUTTON_SSHOP_ITEMGIFT8",
];
/// Gift commit (`IDC_BUTTON_SSHOP_GIFTITEM`): send shape unpinned,
/// lands nowhere (labeled no-op).
pub const SHOP_GIFTITEM_CODE: u32 = 0x1420_0071;
/// Cart gift button id (the [`ShopGiftNoop`] record behind it).
pub const SHOP_GIFTITEM_ID: &str = "IDC_BUTTON_SSHOP_GIFTITEM";
/// Ext-menu opener (`IDC_BUTTON_SSHOP_EXTMENU_ON`). Static arm
/// `0x14200099` (`ev_f3ad15be…`) only acts while gate word `0x5f` is
/// set; it clears that gate and flips `0x5b`, reseeds once, and cycles
/// the 12 filters plus the eight first-row buy/name/gift/show
/// controls (and four `0x1401d088..8b` controls). The layout helper
/// `FUN_004a0660` hides all filters at entry. The live dump stages no
/// filters (#195), so the visibility rule is a static pin.
pub const SHOP_EXTMENU_ON_CODE: u32 = 0x1420_0099;
/// First ext-menu filter (`IDC_BUTTON_SSHOP_EXTMENU_ALL`); twelve
/// run contiguously through `+11` (none staged live).
pub const SHOP_EXTMENU_FIRST_CODE: u32 = 0x1420_109B;
/// Ext-menu filters in the menu (twelve `Shop_ExtMenu` buttons).
pub const SHOP_EXTMENU_BUTTONS: usize = 12;
/// The eight first-row controls the ext-menu arm flips with the
/// filters: ITEMBUY1/2, ITEMNAME1/2, ITEMGIFT1/2, ITEMSHOW1/2.
pub const SHOP_EXTMENU_GROUP_CODES: [u32; 8] = [
    0x1420_0018,
    0x1420_0019,
    0x1440_002C,
    0x1440_002D,
    0x1420_0020,
    0x1420_0021,
    0x1460_0035,
    0x1460_0036,
];

/// Four side controls the open arm hides (`0x1401d088..8b`). They are
/// also the four `SET 0x1D000` parents that host the set-item card
/// children in `FUN_00498bc0` (`ev_5bee92ef…be`).
pub const SHOP_EXTMENU_SIDE_CODES: [u32; 4] = [0x1401_D088, 0x1401_D089, 0x1401_D08A, 0x1401_D08B];

/// Art-less children of the `SET 0x1D000` set-item card group. The
/// ControlList declares one template; the exe clones it under each
/// `SETITEM_EX` parent (`docs/ui-loader.md` step 8), which is why
/// staging offsets each rect by its parent origin. The sprite-bearing
/// siblings are cloned by the generic `SET` rule already.
/// Staged `Shop_SetItem_Back.ojs` clones: one per set-item parent.
pub const SHOP_SET_CARD_BACK_CODE: u32 = 0x1450_008C;

/// Control ids of the four `SETITEM_EX` parents; each cloned child
/// carries its parent's id, so a painter can ink the card's cell
/// without a literal card coordinate.
pub const SHOP_SET_CARD_PARENT_IDS: [&str; 4] = [
    "IDC_BUTTON_SSHOP_SETITEM_EX1",
    "IDC_BUTTON_SSHOP_SETITEM_EX2",
    "IDC_BUTTON_SSHOP_SETITEM_EX3",
    "IDC_BUTTON_SSHOP_SETITEM_EX4",
];

/// Cloned `SET_PRICE` cell under each featured card. The exe's
/// price-row writer selects this cell by state face (#937).
pub const SHOP_SET_PRICE_CODE: u32 = 0x1440_0094;

pub const SHOP_SET_CARD_CHILD_CODES: [u32; 10] = [
    0x1470_008D,         // SET_AVATAR
    0x1440_008E,         // SET_TITLE
    0x1440_008F,         // SET_TYPE1
    0x1440_0090,         // SET_TYPE2
    0x1440_0091,         // SET_TYPE3
    0x1440_0092,         // SET_TYPE4
    0x1440_0093,         // SET_TYPE5
    SHOP_SET_PRICE_CODE, // SET_PRICE
    0x1450_0097,         // SET_RESERVE
    0x1450_0098,         // SET_RESERVE2
];

/// The 7.55 image controls show one sprite frame, not the whole
/// stack. `FUN_00498bc0` (`ev_5bee92ef…be`) maps a category press to
/// `FUN_0042f870(2*i+1, 2*i+2)` on each `SUBMENU1..6` body and resets
/// them with `FUN_0048c810(0, 0x14208012, 6)`; `FUN_0042f870`
/// (`ev_49cf8f68…11`) writes the control's current frame. The paired
/// frames in `Shop_SubMenu*.ojs` are `[inactive, selected]` per
/// category (archive bytes read read-only, 10 frames per body). The
/// entry frame shows the `0xc` new-arrivals face with the second
/// submenu lit (`~/scratch/paired-shots-v3/states/itemshop-entry/exe.png`).
/// `None` means the caller keeps the verified all-layer stack.
#[must_use]
pub fn shop_shop_frame_for(
    placed: &ScenePlacement,
    category: Option<usize>,
    selected_submenu: Option<u32>,
) -> Option<usize> {
    if let Some(slot) = placed
        .code
        .checked_sub(SHOP_CATEGORY_FIRST_CODE)
        .and_then(|offset| usize::try_from(offset).ok())
    {
        if slot < SHOP_CATEGORY_BUTTONS {
            return Some(usize::from(slot == category.unwrap_or(0)));
        }
    }
    if let Some(slot) = placed.code.checked_sub(SHOP_SUBMENU_FIRST_CODE) {
        if slot < SHOP_SUBMENU_BUTTONS as u32 {
            let pair = category.unwrap_or(0).min(SHOP_CATEGORY_BUTTONS - 1);
            let selected = selected_submenu == Some(SHOP_SUBMENU_FIRST_CODE + slot);
            return Some(pair * 2 + usize::from(selected));
        }
    }
    if placed.code == SHOP_SET_CARD_BACK_CODE {
        // The v3 7.55 entry frame shows the dark inset card face;
        // `Shop_SetItem_Back.ojs` frame 1 carries that face. The
        // selected/lit variant stays OPEN until a set-pick pin.
        return Some(1);
    }
    None
}

/// Rest frame of the shop's two-frame button bodies. Each body
/// stores `[rest, hover]` at one anchor (archive read: both layers
/// share the placement anchor); stacking them paints the hover
/// face over the rest face. The v3 entry/cart frames show the rest
/// face on every button below — per-sprite layer-vs-frame pixel
/// counts (layer0 vs layer1 against the exe frame) name frame 0
/// for `Shop_GoMyroom`, `Shop_Btn_MCashCharge`, `Shop_Btn_Vacate`,
/// `Shop_Btn_BagLeft`, `Shop_ItemBack`, `Shop_Btn_BuyItem`,
/// `Shop_Btn_GiftItem`, `Shop_Btn_CartListLeft`, the planet arrows
/// and `Shop_Btn_Boy` (5.7% vs 55.7% of the button rect).
/// `None` keeps the verified all-layer stack for backdrop bodies.
#[must_use]
pub fn shop_button_frame_for(code: u32) -> Option<usize> {
    let in_run = |first: u32, count: u32| code.checked_sub(first).is_some_and(|slot| slot < count);
    let rest_button = matches!(
        code,
        SHOP_GOMYROOM_CODE
            | SHOP_CHARGE_MONEY_CODE
            | SHOP_ITEMVACATE_CODE
            | SHOP_ITEMBACK_CODE
            | SHOP_BAG_LEFT_CODE
            | SHOP_BAG_RIGHT_CODE
            | SHOP_CART_LEFT_CODE
            | SHOP_CART_RIGHT_CODE
            | SHOP_BUYITEM_CODE
            | SHOP_GIFTITEM_CODE
            | SHOP_GIRL_CODE
            | SHOP_BOY_CODE
            | SHOP_PLANET_UP_CODE
            | SHOP_PLANET_DOWN_CODE
    ) || in_run(SHOP_ITEMBUY_FIRST_CODE, SHOP_ITEM_ROWS as u32)
        || in_run(SHOP_ITEMPRE_FIRST_CODE, SHOP_ITEM_ROWS as u32);
    rest_button.then_some(0)
}

/// Shop buttons whose resting face is already baked into the
/// `State_ItemShop.ojs` backdrop: at rest the exe rect equals the
/// backdrop sprite exactly, while the button body's own frames
/// differ (lane shop-cells pixel proof against the decoded
/// backdrop layer and both body layers: GO MY ROOM and CHARGE
/// rects match the backdrop at the 100%/99% level but their
/// bodies at 50%/32%). Painting the body at rest washed the
/// face out; the bodies paint on hover/press through the frame
/// setter, which stays OPEN like the music-shop baked chrome
/// (`MUSIC_SHOP_BAKED_CHROME_CODES`).
///
/// Baked on both faces: GO MY ROOM, CHARGE MONEY, ITEMBACK,
/// the planet pager arrows and the item-scroll arrows (entry and
/// cart rects both equal the backdrop: lane entry-1_1 pixel proof,
/// exe vs decoded `State_ItemShop.ojs` layer 100% tol-8 at the
/// scroll-arrow rects while the left arrow body frame matches ours
/// 100%). Baked only on the MY BAG face: ITEMVACATE and the
/// bag pager arrows (the cart face paints its own plates there
/// and the exe rects differ from the backdrop).
pub const SHOP_BAKED_REST_BOTH_FACES_CODES: [u32; 7] = [
    SHOP_GOMYROOM_CODE,
    SHOP_CHARGE_MONEY_CODE,
    SHOP_ITEMBACK_CODE,
    SHOP_PLANET_UP_CODE,
    SHOP_PLANET_DOWN_CODE,
    SHOP_SCROLL_LEFT_CODE,
    SHOP_SCROLL_RIGHT_CODE,
];

/// Baked-rest shop buttons that paint on the SHOPPING BAG face.
pub const SHOP_BAKED_REST_MY_BAG_CODES: [u32; 3] = [
    SHOP_ITEMVACATE_CODE,
    SHOP_BAG_LEFT_CODE,
    SHOP_BAG_RIGHT_CODE,
];

/// Whether one staged shop placement's body paints on the current
/// panel face: baked-rest bodies stay hidden so the backdrop face
/// shows; every other placement keeps its own gate.
#[must_use]
pub fn shop_baked_rest_kept(code: u32, cart_face: bool) -> bool {
    if SHOP_BAKED_REST_BOTH_FACES_CODES.contains(&code) {
        return false;
    }
    !(SHOP_BAKED_REST_MY_BAG_CODES.contains(&code) && !cart_face)
}

/// `SET_BTN_BUY` image child of a featured card (`Shop_Btn_SetItem_Buy.ojs`,
/// byte-identical to the row buttons' `Shop_Btn_ItemCheck.ojs`).
pub const SHOP_SET_BTN_BUY_CODE: u32 = 0x1450_0095;
/// `SET_BTN_WEAR` image child of a featured card (`Shop_Btn_SetItem_Wear.ojs`,
/// byte-identical to `Shop_ItemPre.ojs`).
pub const SHOP_SET_BTN_WEAR_CODE: u32 = 0x1450_0096;

/// Whether a featured-card pill body paints. On the featured face the
/// exe's 담기/입기 pills are the `Shop_SetItem_Back` card art itself:
/// the entry rects match both back frames at 100% tol-8 but neither
/// Buy/Wear body frame (lane entry-1_1 pixel proof against the decoded
/// sheets; the card writer `FUN_00529230`, file `0x529230`,
/// `ev_43cfe1c1…`, frame-sets only `SET_BACK` child 0 and never the
/// Buy/Wear children 9/10). The row-button bodies (`ITEMBUY` whole run,
/// `ITEMPRE` whole run) and the Buy/Wear card children therefore stay
/// hidden while featured; they paint on the flat face, and on
/// hover/press the frame-setter arm stays OPEN like the other
/// baked-rest bodies.
#[must_use]
pub fn shop_featured_pill_kept(code: u32, featured: bool) -> bool {
    if !featured {
        return true;
    }
    let in_run = |first: u32, count: u32| code.checked_sub(first).is_some_and(|slot| slot < count);
    !(in_run(SHOP_ITEMBUY_FIRST_CODE, SHOP_ITEM_ROWS as u32)
        || in_run(SHOP_ITEMPRE_FIRST_CODE, SHOP_ITEM_ROWS as u32)
        || code == SHOP_SET_BTN_BUY_CODE
        || code == SHOP_SET_BTN_WEAR_CODE)
}

/// One bag-pager digit frame (`MShop_PageNumber.ojs` stores the ten
/// glyphs in order; stacking showed `99/99` on the v3 entry frame,
/// which reads `01/03`). Zero-padded like [`myroom_bag_page_digit`].
#[must_use]
pub fn shop_bag_page_digit_frame(code: u32, page: usize, pages: usize) -> Option<usize> {
    let value = if code == SHOP_BAG_PAGE_CUR_TENS_CODE || code == SHOP_BAG_PAGE_CUR_ONES_CODE {
        page.saturating_add(1)
    } else if code == SHOP_BAG_PAGE_TOT_TENS_CODE || code == SHOP_BAG_PAGE_TOT_ONES_CODE {
        pages.max(1)
    } else {
        return None;
    };
    let tens = code == SHOP_BAG_PAGE_CUR_TENS_CODE || code == SHOP_BAG_PAGE_TOT_TENS_CODE;
    Some(if tens { value / 10 } else { value % 10 }.min(9))
}

/// One cart-pager digit frame from [`CartPagerDigits`] (`Shop_CartPageNum.ojs`
/// stores the ten glyphs in order; the v3 cart frame reads `01/01`).
/// A blank cell (`None`, empty cart) selects no frame: the keeper
/// hides the placement.
#[must_use]
pub fn shop_cart_page_digit_frame(code: u32, digits: CartPagerDigits) -> Option<usize> {
    let digit = if code == SHOP_CART_PAGE_CUR_TENS_CODE {
        digits.current_tens
    } else if code == SHOP_CART_PAGE_CUR_ONES_CODE {
        digits.current_ones
    } else if code == SHOP_CART_PAGE_TOT_TENS_CODE {
        digits.total_tens
    } else if code == SHOP_CART_PAGE_TOT_ONES_CODE {
        digits.total_ones
    } else {
        return None;
    }?;
    digit.to_digit(10).map(|value| value as usize)
}

/// Whether one staged control still answers a press and paints for the
/// staged gender byte. Of the two faces (`0x14202006`/`0x14202007`) only
/// the eligible one is live: the press walk skips a control whose
/// `+0x24` is zero and moves to the next rect slot
/// (`FUN_00546bc0`, VA `0x5470fe` / `0x5470f0`), and the two rects carry
/// the same corners. `None` (a board with no staged gender state) keeps
/// both, so staging helpers stay usable.
#[must_use]
pub fn shop_gender_kept(code: u32, gender: Option<ShopGender>) -> bool {
    if code != SHOP_GIRL_CODE && code != SHOP_BOY_CODE {
        return true;
    }
    let Some(gender) = gender else {
        return true;
    };
    code == gender.eligible_button()
}

/// Ext-menu backdrop plate (`IDC_IMAGE_SSHOP_EXTMENU_BACK`,
/// `Shop_ExtMenuBACK.ojs` at staged rect `(209,62)`): the menu
/// panel behind the twelve filters. It paints only while the
/// ext menu is open; at entry the exe card face shows the bare
/// cards (paired entry frame, card-1 left edge). Lane shop-cells
/// pixel proof: the plate's left columns inked over the entry
/// frame's backdrop edge at `x210..213` on every row.
pub const SHOP_EXTMENU_BACK_CODE: u32 = 0x1450_009A;

/// Whether one staged control paints with the ext-menu state. The
/// 12 filters, their backdrop plate and the EXTMENU_ON tab *body*
/// appear on open and hide on close; the eight first-row controls
/// and four side controls do the reverse. Every other placement
/// keeps its own gate. The layout helper hides all filters at
/// entry, which our closed default reproduces. The ON tab's closed
/// face is the dim tab baked into `State_ItemShop.ojs` (lane
/// entry-1_1 pixel proof: exe rect `(196,187)-(209,237)` equals the
/// decoded backdrop layer 100% tol-8 on entry and cart frames,
/// 15.9% for the painted `Shop_ExtMenuON` body), so the body waits
/// for the open state. Paint only — the press path uses
/// [`shop_extmenu_hit_kept`]: the toggle arm never disables the ON
/// control itself.
#[must_use]
pub fn shop_extmenu_kept(placed: &ScenePlacement, open: bool) -> bool {
    let in_filter_run = placed
        .code
        .checked_sub(SHOP_EXTMENU_FIRST_CODE)
        .is_some_and(|offset| offset < SHOP_EXTMENU_BUTTONS as u32);
    if in_filter_run || placed.code == SHOP_EXTMENU_BACK_CODE || placed.code == SHOP_EXTMENU_ON_CODE
    {
        return open;
    }
    if SHOP_EXTMENU_GROUP_CODES.contains(&placed.code)
        || SHOP_EXTMENU_SIDE_CODES.contains(&placed.code)
    {
        return !open;
    }
    true
}

/// Whether one staged control answers a press with the ext-menu state.
/// Same rule as [`shop_extmenu_kept`] except the EXTMENU_ON tab,
/// which stays pressable in both states: the exe toggle arm
/// (`FUN_00499760` case `0x14200099`, file `0x99760`,
/// `ev_179fdc61…`) flips the gate word and the open flag, then
/// disables only the filters (close arm: enable word 0 plus frame 0
/// per filter) or the first-row/side group (open arm) — it never
/// writes the ON control's enable word, so the tab that opens the
/// menu cannot be gated by its own body frame. The visibility
/// writers of the `FUN_004cf480` family (`ev_9a145934…`) set the
/// enable word and the body frame as separate writes; a frame-0
/// body paints nothing while the control stays live. Filters stay
/// unhittable while closed, exactly as their enable word reads.
#[must_use]
pub fn shop_extmenu_hit_kept(placed: &ScenePlacement, open: bool) -> bool {
    placed.code == SHOP_EXTMENU_ON_CODE || shop_extmenu_kept(placed, open)
}
/// Planet pager (`IDC_BUTTON_SSHOP_PLANET_UP/DOWN`). Static arm
/// `0x14200008/09` (`ev_f3ad15be…`) cycles index `0x17`: UP 1→12 then
/// decrements, DOWN 12→1 then increments; it hides the 12×3 grid,
/// calls caption setter `FUN_0042f870(index,0)`, refreshes the context,
/// then takes two fresh seeds and resets three layout flags. Neither
/// arrow stages in the live dump (#195), so the arms answer only a
/// staged control.
pub const SHOP_PLANET_UP_CODE: u32 = 0x1420_0008;
pub const SHOP_PLANET_DOWN_CODE: u32 = 0x1420_0009;
/// First planet grid cell (12 planets × 3 cells), staged for the
/// hide-before-turn pass in the two planet arms.
pub const SHOP_PLANET_GRID_CELLS: usize = 12 * 3;
/// Layout words the planet arms reset after the two reseeds
/// (`0x8d4/0x8d5/0x8d6` in the exe object).
pub const SHOP_PLANET_LAYOUT_FLAGS: [u8; 3] = [0, 0, 1];
/// Valid planet index range (`0x17` cycles 1..=12).
pub const SHOP_PLANET_FIRST_INDEX: u8 = 1;
pub const SHOP_PLANET_LAST_INDEX: u8 = 12;

/// Next planet index for one arrow press. Pure wrap arithmetic from
/// the two static arms (`ev_f3ad15be…`): UP 1→12, DOWN 12→1.
#[must_use]
pub const fn shop_next_planet_index(current: u8, action: ShopAction) -> u8 {
    let current = if current < SHOP_PLANET_FIRST_INDEX {
        SHOP_PLANET_FIRST_INDEX
    } else {
        current
    };
    match action {
        ShopAction::PlanetUp => {
            if current == SHOP_PLANET_FIRST_INDEX {
                SHOP_PLANET_LAST_INDEX
            } else {
                current - 1
            }
        }
        ShopAction::PlanetDown => {
            if current == SHOP_PLANET_LAST_INDEX {
                SHOP_PLANET_FIRST_INDEX
            } else {
                current + 1
            }
        }
        _ => current,
    }
}
/// LUCKYBAG (`0x14600086`): the static arm (`ev_f3ad15be…`,
/// file `0x99760`) forces planet `0xc`, object byte `+0x16` to 0,
/// the SET tab and submenu `0x14208015`, hides the nonempty planet
/// cells and reseeds the layout. Caption text stays OPEN.
pub const SHOP_LUCKYBAG_CODE: u32 = 0x1460_0086;
pub const SHOP_LUCKYBAG_PLANET_INDEX: u8 = 0xc;
pub const SHOP_LUCKYBAG_GENDER_BYTE: u8 = 0;
pub const SHOP_LUCKYBAG_CATEGORY_CODE: u32 = 0x1420_100A;
pub const SHOP_LUCKYBAG_SUBMENU_CODE: u32 = 0x1420_8015;
/// SHOPMASTER (`0x14600053`): the static arm sets object flag
/// `+0x8d5`; its caption source stays OPEN.
pub const SHOP_SHOPMASTER_CODE: u32 = 0x1460_0053;
/// Bag sort (`IDC_BUTTON_SSHOP_BAGSORT`): the static arm
/// `0x142000b7` virtually sends `0x13ae` = 5038 RefreshBag
/// (file `0x9bfa8`, `ev_f3ad15be…`) and `FUN_004a1010`
/// (`ev_ec83763a…`) gates it on cart state. Sort semantics stay
/// unpinned; `docs/shop.md` records the control as a live no-op, so
/// the static send and that live absence are both kept with a wire
/// tap as the next step.
pub const SHOP_BAGSORT_CODE: u32 = 0x1420_00B7;
/// First item icon (`IDC_IMAGE_SSHOP_ITEMSHOW1`); eight run
/// contiguously (paint targets, never dispatch).
pub const SHOP_ITEMSHOW_FIRST_CODE: u32 = 0x1460_0035;
/// First owned-bag cell (`IDC_IMAGE_SSHOP_MYBAGITEM1`); ten run
/// contiguously. Static arm `0x1460003d..46` (`ev_f3ad15be…`) selects
/// the paged index `DAT_0077ccc0`, cues slot `0x18`, and posts one of
/// three category notices or an occupied-slot notice. A special item
/// pair (globals `0x77991c/20`) refuses selection.
pub const SHOP_MYBAGITEM_FIRST_CODE: u32 = 0x1460_003D;
/// UI-effect slot cued by a bag-cell selection.
pub const SHOP_BAG_SELECT_SOUND_SLOT: u8 = 0x18;
/// Notice targets the bag arm inks for three item categories. Category
/// byte `0x19` → `0x1460003f`, `0x1a` → `0x1460003e`, `0x1b` →
/// `0x14600040` (all type 2, `ev_f3ad15be…`).
pub const SHOP_BAG_NOTICE_CODES: [u32; 3] = [0x1460_003F, 0x1460_003E, 0x1460_0040];
/// Category bytes that own each target above, in the same order.
pub const SHOP_BAG_NOTICE_CATEGORIES: [u8; 3] = [0x19, 0x1a, 0x1b];

/// Notice posted by one staged bag-cell press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopBagNotice {
    /// Category notice: the target control code the exe inks.
    Category { target: u32 },
    /// Worn slot occupied: type `0x0d` with string at VA `0x64886c`.
    SlotOccupied,
}

impl ShopBagNotice {
    /// Notice for one staged item category, if the exe posts one.
    #[must_use]
    pub const fn for_category(category: u8) -> Option<Self> {
        let mut index = 0;
        while index < SHOP_BAG_NOTICE_CATEGORIES.len() {
            if SHOP_BAG_NOTICE_CATEGORIES[index] == category {
                return Some(Self::Category {
                    target: SHOP_BAG_NOTICE_CODES[index],
                });
            }
            index += 1;
        }
        None
    }
}
/// Owned-panel tab anchors and selection frame (`MYBAGSELECT` uses
/// the archive frame body like MyRoom's frame). The static arms at
/// file `0xa5a75` / `0xa5b63` clear / set the cart flag `+0x8cd`,
/// gating the MYCART pager (`ev_f3ad15be…`).
pub const SHOP_MYBACK_POS_CODE: u32 = 0x1460_006D;
pub const SHOP_MYCART_POS_CODE: u32 = 0x1460_006E;
pub const SHOP_MYBAGSELECT_CODE: u32 = 0x1450_0052;
/// Cart panel backdrop (`Shop_CartBack.ojs`) and the two tooltip
/// rects (`Shop_Tooltip.ojs` at `0xB1`; `0x84` is its art-less twin).
pub const SHOP_MYCART_BACK_CODE: u32 = 0x1450_006F;
pub const SHOP_TOOLTIP_CODES: [u32; 2] = [0x1450_0084, 0x1450_00B1];
/// Top-strip notice pair (`IMAGE_SSHOP_NOTICE_TEXT` /
/// `IMAGE_SSHOP_NOTICEBOARD`, `0x142000b3/b4`, spec #178 D5). The
/// board art stages with the bound layout; its writer string is still
/// unread (`docs/shop.md`), so only an explicitly staged caption inks.
pub const SHOP_NOTICE_TEXT_CODE: u32 = 0x1420_00B3;
pub const SHOP_NOTICE_BOARD_CODE: u32 = 0x1420_00B4;

/// Top-strip notice rects from the staged shop board (`None` when
/// either control is unstaged). Geometry always comes from `.bnd`
/// placements, never literals.
#[must_use]
pub fn shop_notice_rects(placements: &[ScenePlacement]) -> Option<(Rect, Rect)> {
    let text = placements
        .iter()
        .find(|placed| placed.code == SHOP_NOTICE_TEXT_CODE)?
        .rect;
    let board = placements
        .iter()
        .find(|placed| placed.code == SHOP_NOTICE_BOARD_CODE)?
        .rect;
    Some((text, board))
}
/// Music-shop TOP100 board button (`0x1A20007D`, `docs/musicshop.md`):
/// music-shop chrome only per the #181 verdict — the item shop owns no
/// TOP100 arm, so this code never dispatches on the item side. The
/// qualified press frame changes only the pointer and web-banner
/// caption; no ranking content is inferred from the button.
pub const MSHOP_TOP100_CODE: u32 = 0x1A20_007D;
/// Last rect in the TOP100 board chrome arm (`0x1A200084`).
/// Codes `0x7D..0x84` pair with eight `State_MShop.bnd` rects.
pub const MSHOP_TOP100_LAST_CODE: u32 = 0x1A20_0084;
/// SELECTALL (`IDC_BUTTON_MSHOP_SELECTALL`): inside the eight-rect
/// TOP100 arm, but its click walks the owned marks instead of
/// choosing a rank table (FUN_004c7f70).
pub const MSHOP_SELECT_ALL_CODE: u32 = 0x1A20_0084;
/// Cart buy (`IDC_BUTTON_SSHOP_BUYITEM`): opens the local web-purchase
/// surface; no game-socket buy opcode follows (W-a NULL, #397).
pub const SHOP_BUYITEM_CODE: u32 = 0x1420_0070;
/// Cart pager (`IDC_BUTTON_SSHOP_MYCART_LEFT/RIGHT`).
pub const SHOP_CART_LEFT_CODE: u32 = 0x1420_0072;
pub const SHOP_CART_RIGHT_CODE: u32 = 0x1420_0073;
/// First cart-row hit area (`IDC_BUTTON_SSHOP_CART_EX1`); five run
/// contiguously through `+4` (block walk + staged dump).
pub const SHOP_CART_TOGGLE_FIRST_CODE: u32 = 0x1401_B076;
/// Visible cart rows per page (five staged `CART_EX` hit areas).
pub const SHOP_CART_ROWS: usize = 5;
/// First featured set-item card (`IDC_BUTTON_SSHOP_SETITEM_EX1`); four
/// run contiguously through `+3`. Exe `FUN_00499760` (VA `0x499760`,
/// file `0x99760`) admits the run with two compares and then derives the
/// card slot as `code - 0x1401d088`: the subtract at VA `0x49b423` /
/// file `0x9b423` (`ev_1e5e95a7…`) indexes the `+0x148` table at VA
/// `0x49b43b` / file `0x9b43b` (`ev_f2281c13…`). The stopped-state read
/// of 2026-12-06 measured four controls and four item words at the entry
/// face, so the run is pressable end to end
/// (`~/scratch/rig-stopped-state-2/findings.md`).
pub const SHOP_SETITEM_CARD_FIRST_CODE: u32 = 0x1401_D088;
/// Card slots in the exe's `+0x148` table (four entries, stride 8).
pub const SHOP_SETITEM_CARDS: usize = 4;
/// Ten kind-0 records is the exe's cart-add cap (`FUN_0x53bd70 < 10`,
/// `ev_b965d39…`). Kind-2 sets use a separate count.
pub const SHOP_KIND0_CART_LIMIT: usize = 10;
/// Cart-row TEXT templates (row-local, tiled over the staged
/// `CART_EX` slots like the lanking templates).
pub const SHOP_CART_NUM_CODE: u32 = 0x1440_007B;
/// Cart type icon (`IMAGE_CART_TYPE`): child 1 of the five pinned
/// row cells (`FUN_0x5299b0`, file `0xa299b0`, `ev_33c2d34d…`).
pub const SHOP_CART_TYPE_CODE: u32 = 0x1450_007C;
/// Staged body behind `IMAGE_CART_TYPE` rows. The exe writes its
/// frame only for occupied records and clears empty rows.
pub const SHOP_CART_TYPE_SPRITE: &str = "Shop_Cart_TypeImage.ojs";
/// Cart delete icon (`IMAGE_CART_DELETE`): its class byte differs
/// from the three neighbouring cart-row TEXT templates.
pub const SHOP_CART_DELETE_CODE: u32 = 0x1450_007F;
pub const SHOP_CART_ITEMNAME_CODE: u32 = 0x1440_007D;
pub const SHOP_CART_PRICE_CODE: u32 = 0x1440_007E;
/// Cart page-number IMAGEs (staged absolute, `Shop_CartPageNum.ojs`):
/// current tens/ones plus total tens/ones.
pub const SHOP_CART_PAGE_CUR_TENS_CODE: u32 = 0x1450_0081;
pub const SHOP_CART_PAGE_CUR_ONES_CODE: u32 = 0x1450_0080;
pub const SHOP_CART_PAGE_TOT_TENS_CODE: u32 = 0x1450_0083;
pub const SHOP_CART_PAGE_TOT_ONES_CODE: u32 = 0x1450_0082;
/// Cart-add sheet block (`DIALOG_SHOPPINGBAG_ADD`, 7 `Dialog_Shopping_Add.bnd`
/// rects, spec #316 story 11). The block stages the sheet's geometry;
/// the type-`0x11` notice now mounts it and its three buttons route to
/// the pinned local cart record (`sheet_controls::shopping_bag_add`).
pub const SHOPPINGBAG_ADD_DIALOG_BLOCK: &str = "DIALOG_SHOPPINGBAG_ADD";
/// What the cart-add sheet still does not model. The exe's row pick
/// posts a type-`0x11` notice with host `0x14200018` for a kind-3
/// catalog row (`FUN_00499760`, push at VA `0x49ab47` / file `0x9ab47`)
/// and the modal pump's case 16 builds `CDShoppingBagAdd` (map at VA
/// `0x477928`, case table at VA `0x4778b4`, block at VA `0x476d5c`); its
/// GEM/CASH buttons add a local cart record with currency `0x47`/`0x43`
/// through `FUN_0053ad10` and send nothing. The mount and both add
/// routes are ported; the ceiling (literal `0x648940`) and gem-wallet
/// (literal `0x64897c`) notices have no message-queue ink in our port,
/// and the gem-wallet gate itself is still deferred to checkout.
pub const SHOPPINGBAG_ADD_NEXT_STEP: &str = "Ink the cart-add sheet's two refusal notices (ceiling literal 0x648940, gem-wallet literal 0x64897c, both type-1) through the message queue, and read the gem wallet global 0x768b44 so mode 2 gates the add instead of deferring it to checkout; the mount of Dialog_Shopping_Add.bnd and the three button routes are ported and guard-named";
/// Next evidence step for a staged shop gift control press: the gift
/// send has no TCP shape (web-only `gift_input.aspx`, `docs/gifts.md`),
/// `Dialog_GiftView.bnd` stages nowhere (census bucket E,
/// `docs/bnd-consumption.md`), and the bag-vs-giftbox landing of a
/// bought item stays UNCONFIRMED (`docs/shop.md` OPEN 3) — so the
/// press records instead of sending.
pub const SHOP_GIFT_NEXT_STEP: &str = "SendInput sweep of the live shop ITEMGIFT/GIFTITEM buttons plus Dialog_GiftView.bnd staging (bucket E) and the gift_input.aspx web-only send (docs/gifts.md); bag-vs-giftbox landing UNCONFIRMED";
/// Record of one staged shop gift press that stages no dialog and
/// queues no wire (ticket #196): the click is answered, never
/// silently dropped and never invented onto the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopGiftNoop {
    /// Staged control id (`IDC_BUTTON_SSHOP_ITEMGIFT*`, `IDC_BUTTON_SSHOP_GIFTITEM`).
    pub id: &'static str,
    /// Next evidence step that would wire the control.
    pub next_step: &'static str,
}
/// Purchase-currency class of one catalog row; the format crate reads
/// the byte, this module names what a row pick may stage.
pub use o2jam_file::ItemPurchaseKind;

/// Wallet gem text (`IDC_TEXT_SSHOP_GEMMONEY`): the exe displays
/// balances alongside gem (`docs/shop-buy.md`), so the staged gem
/// word paints here (`--` until wire data). `MGASH` stays OPEN.
pub const SHOP_GEMMONEY_CODE: u32 = 0x1440_0028;
/// Wallet cash text (`IDC_TEXT_SSHOP_MGASH`): paints the item-shop
/// cash word (`--` until wire data). OPEN join: the cell→word mapping
/// is unpinned — `o2_cash` (the entry `+0x14` cash-price baseline the
/// exe checks affordability against and displays alongside gem,
/// `docs/shop-buy.md`) is the current read; `cash_point`/`item_cash`
/// stay candidates until a rig capture at known balances pins it.
pub const SHOP_MGASH_CODE: u32 = 0x1440_0029;

/// One staged shop good: owned copies so the board outlives the
/// parse borrow (mirrors [`LankingSong`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopGood {
    /// Item id (1-based, table order).
    pub item_id: u32,
    /// Korean item name.
    pub name: String,
    /// Parsed price: the exe catalog record's `+0x10` word (file row
    /// bytes `+13..+16`), which is the **gem** price word. It inks the
    /// WON cell today; that inversion is `#395`'s, recorded in
    /// `docs/parity/itemshop-live-input-statics.md`.
    pub price: u32,
    /// Won price word: the exe catalog record's `+0x14` (file row bytes
    /// `+17..+20`), the word a cash (`0x43`) cart record carries at its
    /// own `+0xc`.
    pub won_price_word: u32,
    /// Gem price word: the exe catalog record's `+0x10` (file row bytes
    /// `+13..+16`), the word a gem (`0x47`) cart record carries at its
    /// own `+0x10`. Distinct from [`Self::price`], which is the board's
    /// ink word and substitutes the won word for a zero table price.
    pub gem_price_word: u32,
    /// Purchase-currency class of the exe catalog record's `+0xd` (file
    /// row byte `+12`): which of the two price words a row pick may use.
    /// `None` for a hand-built good that stages no class.
    pub purchase_kind: Option<ItemPurchaseKind>,
    /// Exe's second price (entry `+0x18`, inks the GEM cell). Stays
    /// `None` in the parsed catalog: the gifted boot showed gem `0`
    /// beside won `4500`, so no table→entry map is pinned yet. Only
    /// an explicitly staged pinned word may set this (#395 partial).
    pub gem_price: Option<u32>,
    /// Experience bonus percent from the item row's exe-pinned word
    /// `+0x24`; inks the card's `경험치` line.
    pub experience_bonus_percent: u32,
    /// Jam-money bonus percent from the item row's exe-pinned word
    /// `+0x28`; inks the card's `잼머니` line.
    pub jam_money_bonus_percent: u32,
}

impl ShopGood {
    /// Cart record words a row pick stages: the currency byte and the
    /// two record words. A staged catalog row uses its pinned class
    /// `+0xd` and both record words (`+0xc` won from `+0x14`, `+0x10`
    /// gem from `+0x10`); the classes that stage no record at all (both
    /// prices, no price) are refused before this runs, so they keep the
    /// explicit-price mapping of a hand-built good.
    #[must_use]
    pub const fn cart_record_words(&self) -> (CartCurrency, u32, u32) {
        match self.purchase_kind {
            Some(ItemPurchaseKind::GemOnly) => {
                (CartCurrency::Gem, self.won_price_word, self.gem_price_word)
            }
            Some(ItemPurchaseKind::CashOnly) => {
                (CartCurrency::Won, self.won_price_word, self.gem_price_word)
            }
            Some(ItemPurchaseKind::GemOrCash | ItemPurchaseKind::Unpriced) | None => {
                match self.gem_price {
                    Some(gem) => (CartCurrency::Gem, self.price, gem),
                    None => (CartCurrency::Won, self.price, 0),
                }
            }
        }
    }
}

/// Width of the right-aligned price field in cart child 3
/// (`"%8d W"` / `"%8d G"`, `FUN_0x5299b0`).
const CART_PRICE_FIELD_WIDTH: usize = 8;

/// Currency byte of the 7.55 0x118-byte cart record (`+2`): the
/// row price picks the won (`C`) or gem (`G`) word, and the totals
/// writer sums each currency separately (`FUN_0x53c050`, file
/// `0x53c050`, `ev_14b6e27c…`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CartCurrency {
    Won,
    Gem,
}

/// One checked cart record as the add call left it: the item id plus
/// the currency byte chosen at add time.
///
/// The 7.55 cart vector holds 0x118-byte records whose currency byte is
/// at `+2` (`FUN_0053dff0` appends, file `0x13dff0`); a row pick's byte
/// comes from the catalog purchase class, while the cart-add sheet's
/// two buttons pass it to `FUN_0053ad10` themselves (`'C'`/`'G'`, VA
/// `0x49d013` / `0x49d3cc`, `ev_13d4a69d…`). The byte is therefore an
/// add-time field, not a property of the catalog row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopCartEntry {
    pub item_id: u32,
    pub currency: CartCurrency,
}

impl ShopCartEntry {
    /// One record with the currency its add call chose.
    #[must_use]
    pub const fn new(item_id: u32, currency: CartCurrency) -> Self {
        Self { item_id, currency }
    }
}

/// The cart record fields the row painter and totals writer read.
/// Offsets are the pinned 7.55 record (`FUN_0x5299b0`): kind `+0`,
/// currency `+2`, won `+0xc`, gem `+0x10`, name `+0x14`. Our data is
/// a checked catalog good; no wire field is read at paint time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CartRecord {
    /// Catalog item id the record was added for.
    pub item_id: u32,
    pub kind: u16,
    pub currency: CartCurrency,
    pub won_price: u32,
    pub gem_price: u32,
    pub name: String,
}

impl CartRecord {
    /// Map one checked catalog good into the pinned record fields.
    /// Parsed catalog rows carry only a won price; an explicitly
    /// staged gem price is the only local source for the `G` flag.
    /// Kind 0 (normal item) is our catalog's only staged kind; a
    /// set-item kind needs an entry-frame capture (OPEN).
    #[must_use]
    pub fn from_good(good: &ShopGood) -> Self {
        let (currency, won_price, gem_price) = good.cart_record_words();
        Self {
            item_id: good.item_id,
            kind: 0,
            currency,
            won_price,
            gem_price,
            name: good.name.clone(),
        }
    }

    /// Same record with the currency byte the add call chose instead of
    /// the catalog class's default. The cart-add sheet's two buttons
    /// call the helper `FUN_0053ad10` with `'C'` (won) or `'G'` (gem)
    /// (VA `0x49d013` / `0x49d3cc`, `ev_13d4a69d…`); the helper copies
    /// **both** catalog price words into the 0x118-byte record and the
    /// byte only decides which one the totals sum (`FUN_0053c050`).
    /// The words are the catalog's (`+0xc` from row `+0x14`, `+0x10`
    /// from row `+0x10`), never the board's row price, which the class
    /// stand-in only fills for a hand-built good.
    #[must_use]
    pub fn from_good_in(good: &ShopGood, currency: CartCurrency) -> Self {
        let (won_price, gem_price) = (good.won_price_word, good.gem_price_word);
        Self {
            item_id: good.item_id,
            kind: 0,
            currency,
            won_price,
            gem_price,
            name: good.name.clone(),
        }
    }

    /// Row price cell text: right-aligned to eight places, then the
    /// currency letter (`FUN_0x5299b0` child 3).
    #[must_use]
    pub fn price_cell(&self) -> String {
        let (word, letter) = match self.currency {
            CartCurrency::Won => (self.won_price, 'W'),
            CartCurrency::Gem => (self.gem_price, 'G'),
        };
        format!("{word:>width$} {letter}", width = CART_PRICE_FIELD_WIDTH)
    }

    /// Frame in the pinned type-icon cell: 1/2/3 for kind 0/1/2.
    #[must_use]
    pub const fn type_frame(&self) -> u8 {
        match self.kind {
            0 => 1,
            1 => 2,
            2 => 3,
            _ => 0,
        }
    }
}

/// One occupied cart row's five child cells, in control ordinal order.
/// The exe never writes child 4 in the occupied-row path, so its
/// frame stays `None` (staged delete art).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CartRowCells {
    pub number: String,
    pub type_frame: u8,
    pub name: String,
    pub price: String,
    pub delete_frame: Option<u8>,
}

/// Map one pinned cart record to its five row cells.
#[must_use]
pub fn cart_row_cells(record: &CartRecord, row_number: usize) -> CartRowCells {
    CartRowCells {
        number: row_number.to_string(),
        type_frame: record.type_frame(),
        name: record.name.clone(),
        price: record.price_cell(),
        delete_frame: None,
    }
}

/// Local cart-vector sums behind the W and G total cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CartTotals {
    pub won: u32,
    pub gem: u32,
}

impl CartTotals {
    /// Sum the cart records by their currency bytes; an empty vector
    /// yields two zeroes (the exe prints the computed gem integer,
    /// never `--`).
    #[must_use]
    pub fn from_records(records: &[CartRecord]) -> Self {
        records.iter().fold(Self::default(), |sum, record| {
            let (won, gem) = match record.currency {
                CartCurrency::Won => (sum.won.saturating_add(record.won_price), sum.gem),
                CartCurrency::Gem => (sum.won, sum.gem.saturating_add(record.gem_price)),
            };
            Self { won, gem }
        })
    }
}

/// Four digit frames of the cart pager (`FUN_0x4a1b10`, file
/// `0xa1b10`, `ev_f9176ad5…`). `None` blanks one cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CartPagerDigits {
    pub current_tens: Option<char>,
    pub current_ones: Option<char>,
    pub total_tens: Option<char>,
    pub total_ones: Option<char>,
}

/// Page digits from the local cart-vector length and page index.
/// The total uses `ceil(len / 5)`, never the visible row slice.
#[must_use]
pub fn cart_pager_digits(cart_len: usize, page: usize) -> CartPagerDigits {
    let total_pages = cart_len.div_ceil(SHOP_CART_ROWS);
    cart_pager_digits_from_pages(total_pages, page, cart_len == 0)
}

/// Page digits from the staged cart page count (`shop +0x233c`) and
/// the current page (`shop +0x2338`, `FUN_0x4a1b10`). The empty flag
/// keeps the exe's blank-cell rule: a zero-length vector inks no units
/// even though its page count is one. Tens zero-pad: the v3 cart
/// frame's sprite readout reads `01/01`, like the bag (`01/03`) and
/// music-shop (`01/47`) pagers.
#[must_use]
pub fn cart_pager_digits_from_pages(
    total_pages: usize,
    page: usize,
    cart_is_empty: bool,
) -> CartPagerDigits {
    if cart_is_empty {
        return CartPagerDigits::default();
    }
    let current = page.saturating_add(1);
    let total = total_pages.max(1);
    let digit =
        |value: usize| char::from_digit(u32::try_from(value % 10).unwrap_or(0), 10).unwrap_or('0');
    CartPagerDigits {
        current_tens: Some(digit(current / 10)),
        current_ones: Some(digit(current)),
        total_tens: Some(digit(total / 10)),
        total_ones: Some(digit(total)),
    }
}

/// Which cart-face controls the exe's gate enables (`FUN_0x4a1010`,
/// file `0xa1010`, `ev_d9bda480…`). BAGSORT follows the inverse of
/// `state+0x2334`; BUYITEM/GIFTITEM and both pager arrows follow the
/// flag itself. The plate face is staged `.bnd` art, never a frame
/// switch: this only decides whether the control answers.
#[must_use]
pub const fn shop_cart_face_controls_kept(code: u32, cart_face_open: bool) -> bool {
    if code == SHOP_BAGSORT_CODE {
        return !cart_face_open;
    }
    let buy_plate = code >= SHOP_BUYITEM_CODE && code <= SHOP_CART_RIGHT_CODE;
    !buy_plate || cart_face_open
}

/// Try-on gate fields the exe reads from a staged item record:
/// category byte `+4` and worn slot `(word +6 >> 7) & 0xf`
/// (`ev_f3ad15be…`, arm `0x14200064..6b`). The file→record join is
/// not pinned, so callers stage these words explicitly; an ungated
/// good never gets a try-on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TryOnGate {
    pub category: u8,
    pub worn_slot: u8,
}

/// Notice the exe posts from the ITEMPRE gate. The bytes are read
/// from the 7.55 image (VA in each variant); the notice sheet that
/// mounts them stays OPEN — the next step is one qualified ITEMPRE
/// press frame on the blocked slot naming the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TryOnNotice {
    /// Object `+0x8ad` set: string at VA `0x648878`,
    /// `[ 정보 ]\n\n코스튬 아바타를 착용하고 있을 경우\n'소품'`.
    CostumeSlotOccupied,
    /// Worn slot differs from global `0x77cd28` and from slot 2:
    /// string at VA `0x6488e4`,
    /// `성별이 다른 아이템은 입을 수 없습니다.`.
    WrongWornSlot,
}

impl TryOnNotice {
    /// Exact CP949 bytes pinned at the notice string VA.
    #[must_use]
    pub const fn cp949_bytes(self) -> &'static [u8] {
        match self {
            Self::CostumeSlotOccupied => &[
                0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x5B,
                0x20, 0xC1, 0xA4, 0xBA, 0xB8, 0x20, 0x5D, 0x0A, 0x0A, 0xC4, 0xDA, 0xBD, 0xBA, 0xC6,
                0xAC, 0x20, 0xBE, 0xC6, 0xB9, 0xD9, 0xC5, 0xB8, 0xB8, 0xA6, 0x20, 0xC2, 0xF8, 0xBF,
                0xEB, 0xC7, 0xCF, 0xB0, 0xED, 0x20, 0xC0, 0xD6, 0xC0, 0xBB, 0x20, 0xB0, 0xE6, 0xBF,
                0xEC, 0x0A,
            ],
            Self::WrongWornSlot => &[
                0xBC, 0xBA, 0xBA, 0xB0, 0xC0, 0xCC, 0x20, 0xB4, 0xD9, 0xB8, 0xA5, 0x20, 0xBE, 0xC6,
                0xC0, 0xCC, 0xC5, 0xDB, 0xC0, 0xBA, 0x20, 0xC0, 0xD4, 0xC0, 0xBB, 0x20, 0xBC, 0xF6,
                0x20, 0xBE, 0xF8, 0xBD, 0xC0, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E,
            ],
        }
    }
}

/// Outcome of one ITEMPRE press after the exe's gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TryOnDecision {
    /// Stage the row good and repaint the figure.
    Stage,
    /// Category inside `0x18..0x1b`: the exe skips the try-on block
    /// silently (`FUN_00499760` case `0x14200064..0x6b`, VA `0x49ae91`;
    /// `ev_c1e063a2e2a5eb5c72ae39f8553b514cb447193f39b54670bab76d7e707ed4a3`).
    SkippedCategory,
    /// Worn slot mismatch (`0x77cd28` or 2) posts a notice.
    Notice(TryOnNotice),
}

/// Apply the pinned ITEMPRE gate to one staged good.
#[must_use]
pub fn shop_try_on_decision(
    gate: Option<TryOnGate>,
    active_slot: Option<u8>,
    occupied: bool,
) -> TryOnDecision {
    let Some(gate) = gate else {
        return TryOnDecision::SkippedCategory;
    };
    // Exe `FUN_00499760` case `0x14200064..0x6b`: the try-on block is
    // entered only when record byte `+4` is `< 0x18` or `> 0x1b`; the
    // inclusive `0x18..=0x1b` range falls to the function epilogue.
    if (0x18..=0x1B).contains(&gate.category) {
        return TryOnDecision::SkippedCategory;
    }
    if gate.worn_slot != 2 && Some(gate.worn_slot) != active_slot {
        return TryOnDecision::Notice(TryOnNotice::WrongWornSlot);
    }
    if occupied && gate.category != 0x0B && gate.category != 0x16 {
        return TryOnDecision::Notice(TryOnNotice::CostumeSlotOccupied);
    }
    TryOnDecision::Stage
}

/// Payment mode word at exe object `+0x969`: BUYITEM writes 1,
/// GIFTITEM writes 2 before the virtual `0x1397` send
/// (`ev_f3ad15be…`, file `0x99fe9`/`0x9a705`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckoutMode {
    /// BUYITEM mode 1.
    Buy = 1,
    /// GIFTITEM mode 2.
    Gift = 2,
}

impl CheckoutMode {
    /// Word the exe writes at `+0x969`.
    #[must_use]
    pub const fn word(self) -> u32 {
        self as u32
    }
}

/// Notice the checkout ladder posts. VAs are the exact 7.55 strings;
/// the dialog that mounts them stays OPEN until a press frame names
/// it (the live tap emitted no opcode).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckoutNotice {
    /// Cart list blocked (string VA `0x648c48`).
    CartBlocked,
    /// No bag space at all (string VA `0x648c24`).
    BagFull,
    /// Too little bag space (string VA `0x648c00`).
    BagSpaceShort,
    /// Maximum bag with special item `0x5bc` (string VA `0x648b88`).
    SpecialItemAtMaximum,
    /// O2CASH shortfall (string VA `0x648b38`). The item-shop BUYITEM
    /// arm posts this caption on the type-2 MESSAGE sheet, not on a web
    /// page (#867).
    InsufficientCash,
    /// Gem shortfall; the exe clears the cart (string VA `0x648b14`).
    InsufficientGem,
}

/// Caption the item-shop BUYITEM arm posts on its native MESSAGE sheet
/// (#867): the CP949 bytes at exe VA `0x648b38` / file `0x248b38`.
/// REA: caption byte scan `ev_87979b92…831b3c7`; post site VA `0x499f43`.
pub const SHOP_O2CASH_SHORTFALL_CP949: &[u8] = &[
    0xb0, 0xe1, 0xc1, 0xa6, 0xc7, 0xd2, 0x20, 0xbf, 0xc0, 0xc5, 0xf5, 0xc4, 0xb3, 0xbd, 0xac, 0x28,
    0x4f, 0x32, 0x43, 0x41, 0x53, 0x48, 0x29, 0xb0, 0xa1, 0x20, 0xba, 0xce, 0xc1, 0xb7, 0xc7, 0xd5,
    0xb4, 0xcf, 0xb4, 0xd9, 0x2e, 0x20, 0xbf, 0xc0, 0xc5, 0xf5, 0xc4, 0xb3, 0xbd, 0xac, 0x28, 0x4f,
    0x32, 0x43, 0x41, 0x53, 0x48, 0x29, 0xb8, 0xa6, 0x20, 0xc3, 0xe6, 0xc0, 0xfc, 0xc7, 0xcf, 0xbd,
    0xc3, 0xb0, 0xda, 0xbd, 0xc0, 0xb4, 0xcf, 0xb1, 0xee, 0x3f,
];

/// Base MyRoom bag capacity the exe compares against cart size
/// (#867): the `150개` in the max-bag notice at VA `0x648b88`.
/// Expansion items change the global `0x77cce4`; no live expansion
/// source is staged, so the base is the honest default.
pub const SHOP_BASE_BAG_SLOTS: usize = 150;

/// Host control code carried by the BUYITEM type-2 MESSAGE event
/// (exe VA `0x499f48`; CHARGEMONEY `0x14200004`).
pub const SHOP_CHARGE_CONFIRM_HOST_CODE: u32 = 0x1420_0004;

/// The local sheet choice is not a game-TCP purchase. Paired exe taps
/// show no `5000`/`5010` on the socket; the 5015 payment-start leg stays
/// a static pin until a qualified OK press with a full wire tap exists.
pub const SHOP_PURCHASE_WIRE_NEXT_STEP: &str =
    "capture one qualified BUYITEM OK press with the game TCP and HTTP(S) taps";

/// Staged inputs the exe reads before its 5015 send: web-busy gate
/// `FUN_00556680(0)`, bag capacity `0x77cce4`, and the cart.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CheckoutGate {
    /// A busy web gate makes the press silent (`0x14200070/71`).
    pub web_busy: bool,
    /// Total owned-bag slots, `None` until a pinned source stages it.
    pub bag_slots: Option<usize>,
    /// Owned-bag rows already used.
    pub bag_used: usize,
}

/// Outcome of one BUYITEM/GIFTITEM press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckoutDecision {
    /// Write the mode word and virtually send 5015.
    Approved(CheckoutMode),
    /// A gate blocked the press with no notice.
    Silent,
    /// A gate blocked the press with the pinned notice.
    Notice(CheckoutNotice),
    /// A source is missing; no exe claim is made.
    Unpinned,
}

/// Apply the exe's BUYITEM/GIFTITEM ladder to staged state. The
/// capacity checks belong to BUYITEM only; both arms share the cash
/// and gem comparisons and the empty send (`ev_f3ad15be…`).
#[must_use]
pub fn shop_checkout_decision(
    cart: &[CartRecord],
    wallet: &WalletState,
    gate: &CheckoutGate,
    mode: CheckoutMode,
) -> CheckoutDecision {
    if gate.web_busy {
        return CheckoutDecision::Silent;
    }
    // FUN_0x499760 (file `0x99760`) refreshes the rows and then ends
    // on cart length zero: no notice and no send.
    // Evidence `ev_cce9620b94851a0d2473106dec4f6eb062f52eb24d180de57ed1d1cfcc1dd5ec`.
    if cart.is_empty() {
        return CheckoutDecision::Silent;
    }
    if mode == CheckoutMode::Buy {
        let Some(slots) = gate.bag_slots else {
            return CheckoutDecision::Unpinned;
        };
        let free = slots.saturating_sub(gate.bag_used);
        if free == 0 {
            return CheckoutDecision::Notice(CheckoutNotice::BagFull);
        }
        if free < cart.len() {
            return CheckoutDecision::Notice(CheckoutNotice::BagSpaceShort);
        }
        if cart.len() == 0xB4 && cart.iter().any(|record| record.item_id == 0x5BC) {
            return CheckoutDecision::Notice(CheckoutNotice::SpecialItemAtMaximum);
        }
    }
    // Exe cash test reads the cart object's `+0x14` word (`FUN_0053c010`,
    // summed by `FUN_0053c050`; evidence
    // `ev_c2f2545189c94a91a4536d2c4e5de55961100d29f6ec06d666d7426a2faa7cea`)
    // against `DAT_00768b4c/50/54`: shortfall only when the total passes
    // the O2 cash word and at least one of the other two. The gem test
    // reads `+0x18` against `DAT_00768b44`.
    let totals = CartTotals::from_records(cart);
    let total_won = i64::from(totals.won);
    let total_gem = i64::from(totals.gem);
    if total_won > 0 {
        let (Some(o2_cash), Some(music_cash), Some(item_cash)) =
            (wallet.o2_cash, wallet.music_cash, wallet.item_cash)
        else {
            return CheckoutDecision::Notice(CheckoutNotice::InsufficientCash);
        };
        let o2 = i64::from(o2_cash);
        let music = i64::from(music_cash);
        let item = i64::from(item_cash);
        if total_won > o2 && (total_won > music || total_won > item) {
            return CheckoutDecision::Notice(CheckoutNotice::InsufficientCash);
        }
    }
    if total_gem > 0 && total_gem > i64::from(wallet.gem.unwrap_or(0)) {
        return CheckoutDecision::Notice(CheckoutNotice::InsufficientGem);
    }
    CheckoutDecision::Approved(mode)
}

/// Bag totals the music-shop ladder reads from the bag object through
/// `FUN_0053c010` (cash, `+0x14`) and `FUN_0053c030` (gem, `+0x18`).
/// `FUN_0053ad10` adds the won price for code `0x43` and the gem price
/// for `0x47` (`ev_a4b34e12…`); `None` means no staged price source.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MusicShopBagTotals {
    /// Sum of won-priced bag rows.
    pub cash: Option<u32>,
    /// Sum of gem-priced bag rows.
    pub gem: Option<u32>,
}

/// The three-byte `0x1bbe` payload the page's `mid` and `mflag`
/// properties produce: short result id, then the flag byte
/// (`FUN_005816e0`, file `0x24e080`/`0x24e084`). No order id is
/// appended on this seam (#1150).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebCartAdd {
    /// Low sixteen bits of the page's decimal `mid`.
    pub mid: u16,
    /// First byte of the page's `mflag` string.
    pub mflag: u8,
}

impl WebCartAdd {
    /// Cash-price flag byte.
    pub const FLAG_CASH: u8 = b'C';
    /// Gem-price flag byte.
    pub const FLAG_GEM: u8 = b'G';

    /// Synthesize the exe payload from the two page properties.
    #[must_use]
    pub fn from_page_properties(mid: &str, mflag: &str) -> Option<Self> {
        let value = mid.trim().parse::<u32>().ok()?;
        let mid = u16::try_from(value & u32::from(u16::MAX)).unwrap_or_default();
        let mflag = *mflag.as_bytes().first()?;
        Some(Self { mid, mflag })
    }

    /// Read the payload the notify carries.
    #[must_use]
    pub fn from_payload(payload: &[u8]) -> Option<Self> {
        let bytes: [u8; 3] = payload.get(..3)?.try_into().ok()?;
        Some(Self {
            mid: u16::from_le_bytes([bytes[0], bytes[1]]),
            mflag: bytes[2],
        })
    }

    /// The exact notify body: little-endian short id then flag byte.
    #[must_use]
    pub fn payload(self) -> [u8; 3] {
        let [low, high] = self.mid.to_le_bytes();
        [low, high, self.mflag]
    }

    /// Price slot selected by the flag; `None` when the byte is not
    /// one of the exe's two tests.
    #[must_use]
    pub const fn gem_priced(self) -> Option<bool> {
        match self.mflag {
            Self::FLAG_CASH => Some(false),
            Self::FLAG_GEM => Some(true),
            _ => None,
        }
    }
}

/// Staged gates around the music-shop BUYITEM/GIFTITEM arm
/// (`ev_26ac6479…`, file `0xc7f70`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MusicShopCheckoutGate {
    /// `FUN_00556680(0)` nonzero: the press posts nothing.
    pub web_busy: bool,
    /// `FUN_0053bbb0()` bag-row count; zero ends the arm silently.
    pub bag_count: usize,
}

/// Outcome of one music-shop BUYITEM/GIFTITEM press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicShopCheckoutDecision {
    /// Write state `+0x14D` (1 buy, 2 gift) and send 5015.
    Approved(CheckoutMode),
    /// A gate blocked the press with no notice.
    Silent,
    /// A gate posted one of the two pinned shortfall notices.
    Notice(MusicShopNotice),
    /// A wallet or price word is missing; no exe claim is made.
    Unpinned,
}

/// Apply the exe's shared cash/gem ladder to staged music-bag totals.
/// The two item-validity checks that precede it (`0x648cc8`, `0x64a690`)
/// name item gender and ownership, not songs, so they are not modeled
/// here (OPEN: a tapped song row that posts either notice).
#[must_use]
pub fn music_shop_checkout_decision(
    totals: &MusicShopBagTotals,
    wallet: &WalletState,
    gate: &MusicShopCheckoutGate,
    mode: CheckoutMode,
) -> MusicShopCheckoutDecision {
    if gate.web_busy || gate.bag_count == 0 {
        return MusicShopCheckoutDecision::Silent;
    }
    let (Some(cash), Some(gem)) = (totals.cash, totals.gem) else {
        return MusicShopCheckoutDecision::Unpinned;
    };
    let (Some(o2_cash), Some(music_cash), Some(item_cash), Some(gem_balance)) = (
        wallet.o2_cash,
        wallet.music_cash,
        wallet.item_cash,
        wallet.gem,
    ) else {
        return MusicShopCheckoutDecision::Unpinned;
    };
    let cash = i64::from(cash);
    if cash > i64::from(o2_cash) && (cash > i64::from(music_cash) || cash > i64::from(item_cash)) {
        return MusicShopCheckoutDecision::Notice(MusicShopNotice::InsufficientCash);
    }
    if i64::from(gem) > i64::from(gem_balance) {
        return MusicShopCheckoutDecision::Notice(MusicShopNotice::InsufficientGem);
    }
    MusicShopCheckoutDecision::Approved(mode)
}

/// Staged shop goods in table order; empty without catalog data.
#[must_use]
pub fn shop_goods(table: &AvatarItemTable) -> Vec<ShopGood> {
    table
        .rows
        .iter()
        .map(|row| ShopGood {
            item_id: row.item_id,
            name: row.name.clone(),
            price: row.gem_price_word(),
            won_price_word: row.won_price_word(),
            gem_price_word: row.gem_price_word(),
            purchase_kind: row.purchase_kind(),
            gem_price: None,
            experience_bonus_percent: 0,
            jam_money_bonus_percent: 0,
        })
        .collect()
}

/// Exe's entry catalog for the state-3 `0xc` new-arrivals tab.
///
/// `FUN_0049ead0` (`0x9ead0`) asks `FUN_0052dc90` (`0x52dc90`) for
/// every item bucket; that walk takes submenus 11 down to 1 and each
/// bucket from its last id back to its first, then keeps records whose
/// worn slot `(record+6 >> 7) & 0xf` is the gender word or `2`.
/// `FUN_0049ee90` (`0x9ee90`) inks eight cards from that vector.
/// The row's `item_type` carries the bucket bytes (`+4`, `+5`) and
/// the worn slot (`+6..7`); the exe price getter reads `+0x14`,
/// which for a zero table price is the row's second parsed param word
/// (`+0x11`, `params[1]`)
/// (pinned by the four 4500-won outfits in the wave-3 entry frame).
/// Exe `0x49e2d0(1)` selects table dword `[cat 0][sub 1]` at `0x648534`
/// (= `0x1c` = bucket 28), gathers sub-buckets `11..=1` in `FUN_0052dc90`
/// (skipping sub-bucket 0 and >=12), sorts the gathered vector by the
/// descending comparator `FUN_0052c9a0` (`*p2 < *p1`), and keeps rows
/// whose worn slot `(word+6 >> 7) & 0xf` equals the gender byte `+0x60`
/// or `2` (`ev_212c36635989eb748b392aca1721deb0b341cf5e6f1598e82ba732abb503ba76`,
/// `ev_bb188aded9cf074f8cd3a2fc6a1199415a2435704fa1b1946a7a398899cba1f2`,
/// `ev_7ccde62b4032a3d5729150ee61c3c86507bbdaed420732206ebeb6fa713467d9`,
/// `ev_2402ee9a8e2da3a02d7e20ef7325181516bfce4a8c8a5111853ff01ed275a94a`).
/// Price fallback for zero table price reads `params[1]` (`+0x11`).
#[must_use]
pub fn exe_new_arrivals_goods(table: &AvatarItemTable, gender_byte: u8) -> Vec<ShopGood> {
    let mut bucketed: Vec<&AvatarItemRow> = table
        .rows
        .iter()
        .filter(|row| {
            let category = row.item_type & 0xff;
            let submenu = (row.item_type >> 8) & 0xff;
            let worn_slot = (row.item_type >> 23) & 0xf;
            category == 28
                && (1..0xc).contains(&submenu)
                && (worn_slot == u32::from(gender_byte) || worn_slot == 2)
        })
        .collect();
    bucketed.sort_unstable_by_key(|row| std::cmp::Reverse(row.item_id));
    bucketed
        .into_iter()
        .map(|row| ShopGood {
            item_id: row.item_id,
            name: row.name.clone(),
            price: if row.price == 0 {
                row.params[1]
            } else {
                row.price
            },
            won_price_word: row.won_price_word(),
            gem_price_word: row.gem_price_word(),
            purchase_kind: row.purchase_kind(),
            gem_price: None,
            experience_bonus_percent: row.costume_bonus_percent().0,
            jam_money_bonus_percent: row.costume_bonus_percent().1,
        })
        .collect()
}

/// Lower-left panel face on the Item Shop. The A/B entry frame
/// (`05b24e64…cb00`, audit D4) opens on MY BAG; the row-pick frame
/// (`c84b952f…9922e`) shows SHOPPING BAG with the checked row. The
/// row pick is the only pinned switch; no tab press is claimed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShopPanel {
    /// Entry face: owned-item grid and its page readout.
    #[default]
    MyBag,
    /// Face after a row pick: checked rows and checkout totals.
    ShoppingBag,
}

/// Whether one staged shop placement paints on the current lower
/// panel face. The MY BAG face hides the cart backdrop, cart rows,
/// totals, and pager; the SHOPPING BAG face hides the owned cells,
/// bag pager, and bag frame. Geometry still comes from `.bnd`
/// placements — this only selects which staged art mounts.
#[must_use]
pub fn shop_panel_kept(placed: &ScenePlacement, panel: ShopPanel) -> bool {
    let in_run = |first: u32, count: u32| {
        placed
            .code
            .checked_sub(first)
            .is_some_and(|slot| slot < count)
    };
    // Control-class bytes separate some neighbours: MYCART_POS
    // (`0x146`) sits before MYCART_BACK (`0x145`), and the cart
    // row-local templates cross from `0x144` to `0x145`. Each run
    // below stays inside one class byte.
    let cart = placed.code == SHOP_MYCART_POS_CODE
        || placed.code == SHOP_MYCART_BACK_CODE
        || in_run(SHOP_BUYITEM_CODE, 4)
        || in_run(SHOP_CART_CHECKGEM_CODE, 2)
        || in_run(SHOP_CART_TOGGLE_FIRST_CODE, SHOP_CART_ROWS as u32)
        || in_run(SHOP_CART_NUM_CODE, 4)
        || placed.code == SHOP_CART_TYPE_CODE
        || placed.code == SHOP_CART_DELETE_CODE
        || in_run(SHOP_CART_PAGE_CUR_ONES_CODE, 4);
    let bag = in_run(SHOP_MYBAGITEM_FIRST_CODE, SHOP_BAG_CELLS as u32)
        || in_run(SHOP_BAG_LEFT_CODE, 2)
        || in_run(SHOP_BAG_PAGE_CUR_TENS_CODE, 4)
        || placed.code == SHOP_MYBAGSELECT_CODE
        || placed.code == SHOP_MYBACK_POS_CODE;
    match panel {
        ShopPanel::MyBag => !cart,
        ShopPanel::ShoppingBag => !bag,
    }
}

/// One item-shop click the exe codes name: row toggles, the cart
/// buy, the list/cart pagers, the bag pager, and the row preview.
/// Category tabs stage a local selection (exe FASHION press frame);
/// everything else (gender/submenu filters, set-item, gift, totals)
/// lands nowhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopAction {
    /// Row `ITEMBUY` button toggled (0-based on the page).
    ToggleRow(usize),
    /// Row `ITEMPRE` button previews the row good in the avatar pane
    /// (0-based on the page; ours-by-design, ticket #196).
    TryOn(usize),
    /// `ITEMBACK` reverts the preview to the equipped avatar.
    RevertTryOn,
    /// Row `ITEMGIFT` button (0-based on the page): recorded no-op,
    /// never a send ([`ShopGiftNoop`]).
    GiftRow(usize),
    /// Cart `GIFTITEM`: recorded no-op, never a send.
    GiftCart,
    /// Cart `BUYITEM` commits the cart.
    CartBuy,
    /// EXTMENU (`0x14200099`): cycle the 12 filters and their group.
    ToggleExtMenu,
    /// ITEMVACATE (`0x14200005`): confirmation and item-code ladder.
    VacateItem,
    /// CONFERENCE (`0x142000b6`): notice type `0x14`.
    Conference,
    /// MESSENGER (`0x142000b8`): advance the two alarm lamps and
    /// post the notice selected by global `0x7684d8`. No wire here.
    OpenMessenger,
    /// LUCKYBAG (`0x14600086`): force the lucky planet, tab and submenu.
    LuckyBag,
    /// SHOPMASTER (`0x14600053`): set object flag `+0x8d5`.
    ShopMaster,
    /// Owned bag cell (`0x1460003d..46`): select the paged index
    /// and post the category notice.
    SelectBagItem(usize),
    /// Planet UP (`0x14200008`): decrement index, 1 wraps to 12.
    PlanetUp,
    /// Planet DOWN (`0x14200009`): increment index, 12 wraps to 1.
    PlanetDown,
    /// Gender button pressed (`+0x60` byte written, the other face made
    /// clickable, context refresher called).
    SelectGender(ShopGender),
    /// Category tab selected (0-based in the five-button row). The
    /// FASHION press frame pins the highlight, not a filter rule.
    SelectCategory(usize),
    /// Submenu tab selected (0-based in the six-button row). The exe
    /// tab handler writes `state+0x59` and gates the caption table; no
    /// wire frame belongs to the arm.
    SelectSubmenu(usize),
    /// Ext-menu theme tab selected (0-based in the twelve-button row).
    /// The exe tab handler writes `state+0x5C`, hides the planet grid,
    /// and reseeds the layout; no wire frame belongs to the arm.
    SelectTheme(usize),
    /// Full-bleed BACK plate or static BACK arm: leave the side and
    /// send `ExitShop` 5007.
    BackToLobby,
    /// Static GO MYROOM arm: change screen only, no wire (the exit
    /// 5007 belongs to BACK alone).
    GoMyRoom,
    /// Item-list scroll arrow pressed back: the value takes one step
    /// (`FUN_0050ebf0`, VA `0x50ebf0` → `FUN_0050ec20`) and the notify
    /// arm spends it as `2 * step` rows.
    ItemPrev,
    /// Item-list scroll arrow pressed forward: same step, forward
    /// notify word.
    ItemNext,
    /// Cart-list pager stepped back.
    CartPrev,
    /// Cart-list pager stepped forward.
    CartNext,
    /// One of the five staged cart rows pressed (`CART_EX1..5`): the
    /// exe arm erases the record the clicked row cached, resums the two
    /// totals from what is left, then repaints the five rows. No notice
    /// and no wire frame belong to the arm.
    RemoveCartRow(usize),
    /// One featured set-item card pressed (`SETITEM_EX1..4`). The exe
    /// arm resolves the pressed control, requires its `+0x6c` data flag
    /// and then dispatches on the control's `+0x70` mode word: `1` is
    /// the cart-add branch and `2` the wear branch. A card whose mode is
    /// `0` takes neither: the arm jumps to the shared epilogue at VA
    /// `0x49b866` / file `0x9b866` (`ev_6a170a12…`) with no store, no
    /// notice and no send. The entry face measured mode `0` on both live
    /// cards (rig read 2026-12-06), so the press lands nowhere until the
    /// mode writer is pinned; see `docs/parity/itemshop-live-input-statics.md`.
    SetItemCard(usize),
    /// MYBACK face: clears the cart flag (exe object `+0x8cd`).
    ShowMyBag,
    /// MYCART face: sets the cart flag (exe object `+0x8cd`).
    ShowShoppingBag,
    /// Item Shop charge plate: opens the Cash Charge web view
    /// (b8 input log, plate at `(92,355)`).
    OpenCashCharge,
    /// Bag pager stepped back over the owned panel.
    BagPrev,
    /// Bag pager stepped forward over the owned panel.
    BagNext,
    /// Bag sort: the static BAGSORT arm queues the empty 5038
    /// RefreshBag send (live wire tap OPEN, see [`SHOP_BAGSORT_CODE`]).
    SortBag,
}

/// Board click under native pixel (`x`, `y`) on the entry face, where
/// the ext-menu filters are hidden and no staged gender byte stands.
/// Live callers use [`Self::shop_action_at_on_board`] with the staged
/// ext-menu word and the shop's gender byte.
#[must_use]
pub fn shop_action_at(placements: &[ScenePlacement], x: i32, y: i32) -> Option<ShopAction> {
    shop_action_at_on_board(placements, x, y, false, None)
}

/// Board click on the face the painter actually shows. Hidden ext-menu
/// filters never swallow a press over the goods underneath; the same
/// visibility rule that hides their art gates their hit rects, except
/// the EXTMENU_ON tab, which stays pressable while its body is hidden
/// (`shop_extmenu_hit_kept`). The two gender faces share one rect, so
/// `gender` decides which of them is live (`shop_gender_kept`); `None`
/// leaves both.
///
/// The scroll strip answers no action here. Its parent code
/// ([`SHOP_SCROLL_CODE`]) is not a dispatcher case in the exe either
/// (`FUN_00499760`, file `0x99760`), and a press on its bare track or
/// thumb only arms the composite's drag (see
/// `ScreenGame::arm_shop_scroll_drag`). Only the two arrow children
/// return an action.
#[must_use]
pub fn shop_action_at_on_board(
    placements: &[ScenePlacement],
    x: i32,
    y: i32,
    ext_menu_open: bool,
    gender: Option<ShopGender>,
) -> Option<ShopAction> {
    let visible: Vec<&ScenePlacement> = placements
        .iter()
        .filter(|placed| {
            shop_extmenu_hit_kept(placed, ext_menu_open) && shop_gender_kept(placed.code, gender)
        })
        .collect();
    for placed in &visible {
        let rect = shop_click_rect(placed);
        if !super::paint::rect_hit(&rect, x, y) {
            continue;
        }
        if let Some(action) = shop_action_for_code(placed.code) {
            return Some(action);
        }
    }
    None
}

/// Click rect for one staged placement: the priced row buttons answer
/// at the exe's child origin; every other control, including the
/// scroll arrows, answers at its own staged rect. Anchored button
/// sprites still paint from the raw rect — their decoded anchors
/// already carry the visible +70 px art position — so only the hit
/// rect follows the child origin.
fn shop_click_rect(placed: &ScenePlacement) -> Rect {
    let anchored_button = shop_child_geometry(placed.code)
        == Some(ShopChildGeometry::AnchoredButton)
        && placed.sprite.is_some();
    if anchored_button {
        return Rect {
            y: placed.rect.y.saturating_add(SHOP_CHILD_ORIGIN_Y),
            ..placed.rect
        };
    }
    placed.rect
}

/// Action behind one hit control code (`None` for unnamed controls).
fn shop_action_for_code(code: u32) -> Option<ShopAction> {
    match code {
        SHOP_CHARGE_MONEY_CODE => Some(ShopAction::OpenCashCharge),
        SHOP_BUYITEM_CODE => Some(ShopAction::CartBuy),
        SHOP_BACK_CODE | SHOP_STATIC_BACK_CODE => Some(ShopAction::BackToLobby),
        SHOP_GOMYROOM_CODE => Some(ShopAction::GoMyRoom),
        SHOP_EXTMENU_ON_CODE => Some(ShopAction::ToggleExtMenu),
        SHOP_ITEMVACATE_CODE => Some(ShopAction::VacateItem),
        SHOP_CONFERENCE_CODE => Some(ShopAction::Conference),
        SHOP_MESSENGER_CODE => Some(ShopAction::OpenMessenger),
        SHOP_LUCKYBAG_CODE => Some(ShopAction::LuckyBag),
        SHOP_SHOPMASTER_CODE => Some(ShopAction::ShopMaster),
        SHOP_PLANET_UP_CODE => Some(ShopAction::PlanetUp),
        SHOP_PLANET_DOWN_CODE => Some(ShopAction::PlanetDown),
        SHOP_SCROLL_LEFT_CODE => Some(ShopAction::ItemPrev),
        SHOP_SCROLL_RIGHT_CODE => Some(ShopAction::ItemNext),
        SHOP_CART_LEFT_CODE => Some(ShopAction::CartPrev),
        SHOP_CART_RIGHT_CODE => Some(ShopAction::CartNext),
        SHOP_MYBACK_POS_CODE => Some(ShopAction::ShowMyBag),
        SHOP_MYCART_POS_CODE => Some(ShopAction::ShowShoppingBag),
        SHOP_BAG_LEFT_CODE => Some(ShopAction::BagPrev),
        SHOP_BAG_RIGHT_CODE => Some(ShopAction::BagNext),
        SHOP_BAGSORT_CODE => Some(ShopAction::SortBag),
        SHOP_GIFTITEM_CODE => Some(ShopAction::GiftCart),
        SHOP_ITEMBACK_CODE => Some(ShopAction::RevertTryOn),
        _ => shop_cart_row_slot(code)
            .or_else(|| shop_setitem_card_slot(code))
            .or_else(|| shop_row_toggle(code))
            .or_else(|| shop_gender_action(code))
            .or_else(|| shop_bag_item_slot(code))
            .or_else(|| shop_category_slot(code))
            .or_else(|| shop_submenu_slot(code))
            .or_else(|| shop_theme_slot(code))
            .or_else(|| {
                shop_row_slot(SHOP_ITEMGIFT_FIRST_CODE, code)
                    .and_then(|slot| (slot < SHOP_ITEM_ROWS).then_some(ShopAction::GiftRow(slot)))
            })
            .or_else(|| shop_tryon_slot(code)),
    }
}

/// Owned bag cell behind one `SHOP_MYBAGITEM_FIRST_CODE` code.
fn shop_bag_item_slot(code: u32) -> Option<ShopAction> {
    let slot = shop_row_slot(SHOP_MYBAGITEM_FIRST_CODE, code)?;
    (slot < SHOP_BAG_CELLS).then_some(ShopAction::SelectBagItem(slot))
}

/// Gender arm behind one of the two staged GIRL/BOY codes.
fn shop_gender_action(code: u32) -> Option<ShopAction> {
    match code {
        SHOP_GIRL_CODE => Some(ShopAction::SelectGender(ShopGender::Girl)),
        SHOP_BOY_CODE => Some(ShopAction::SelectGender(ShopGender::Boy)),
        _ => None,
    }
}

/// Zero-based index of one staged category tab (`None` outside the
/// five buttons). The entry face paints only the active tab's sprite;
/// inactive tabs show the gray plate baked into the backdrop.
#[must_use]
pub fn shop_category_index(code: u32) -> Option<usize> {
    let slot = shop_row_slot(SHOP_CATEGORY_FIRST_CODE, code)?;
    (slot < SHOP_CATEGORY_BUTTONS).then_some(slot)
}

/// Category tab behind one `SHOP_CATEGORY_FIRST_CODE` code
/// (`None` outside the five staged category buttons).
fn shop_category_slot(code: u32) -> Option<ShopAction> {
    let slot = shop_row_slot(SHOP_CATEGORY_FIRST_CODE, code)?;
    (slot < SHOP_CATEGORY_BUTTONS).then_some(ShopAction::SelectCategory(slot))
}

/// Submenu tab behind one `SHOP_SUBMENU_FIRST_CODE` code. The exe
/// handler writes `code - base` into `state+0x59` and gates the
/// caption table (`0x498bc0`, `ev_1240440e…`); no wire is sent.
fn shop_submenu_slot(code: u32) -> Option<ShopAction> {
    let slot = shop_row_slot(SHOP_SUBMENU_FIRST_CODE, code)?;
    (slot < SHOP_SUBMENU_BUTTONS).then_some(ShopAction::SelectSubmenu(slot))
}

/// Ext-menu theme tab behind one `SHOP_EXTMENU_FIRST_CODE` code. The
/// exe handler writes `code - 0x1420109B` into `state+0x5C` at
/// `0x499399` (`ev_1240440e…`); the `0xC` new-arrivals word has no
/// staged control, so only the twelve authored tabs map here.
fn shop_theme_slot(code: u32) -> Option<ShopAction> {
    let slot = shop_row_slot(SHOP_EXTMENU_FIRST_CODE, code)?;
    (slot < SHOP_EXTMENU_BUTTONS).then_some(ShopAction::SelectTheme(slot))
}

/// Row slot behind one per-row button run (`None` below the run's
/// first code or past `u32` range; the caller bounds it to the row
/// count).
fn shop_row_slot(first: u32, code: u32) -> Option<usize> {
    usize::try_from(code.checked_sub(first)?).ok()
}

/// Cart-row slot behind one `CART_EX` code (`None` outside the five
/// staged rows). Exe `FUN_00499760` (VA `0x499760`, file `0x99760`)
/// admits the inclusive run `0x1401b076..0x1401b07a` with two compares:
/// `cmp dword ptr [ebp-0x7dc], 0x1401b076` at VA `0x4997ea` / file
/// `0x997ea`, and `cmp dword ptr [ebp-0x7dc], 0x1401b07a` at VA
/// `0x4997fa` / file `0x997fa`.
fn shop_cart_row_slot(code: u32) -> Option<ShopAction> {
    let slot = shop_row_slot(SHOP_CART_TOGGLE_FIRST_CODE, code)?;
    (slot < SHOP_CART_ROWS).then_some(ShopAction::RemoveCartRow(slot))
}

/// Featured card behind one `SETITEM_EX` code (`None` outside the four
/// staged cards).
///
/// The exe subtracts the run base from the pressed code at VA `0x49b423`
/// / file `0x9b423` (`ev_1e5e95a7…`) and uses the result as the `+0x148`
/// slot index at VA `0x49b43b` / file `0x9b43b` (`ev_f2281c13…`). All
/// four codes carry a control in the live entry face, so all four are
/// pressable: the stopped-state read of 2026-12-06 found one
/// `CCBtnSetItem` control per card at control-array slots 126..129, each
/// with its data flag `+0x6c` set, its mode word `+0x70` zero and its own
/// item word (`~/scratch/rig-stopped-state-2/findings.md`).
fn shop_setitem_card_slot(code: u32) -> Option<ShopAction> {
    let slot = shop_row_slot(SHOP_SETITEM_CARD_FIRST_CODE, code)?;
    (slot < SHOP_SETITEM_CARDS).then_some(ShopAction::SetItemCard(slot))
}

/// Row toggle behind one `ITEMBUY` code (`None` outside the eight).
fn shop_row_toggle(code: u32) -> Option<ShopAction> {
    let slot = code.checked_sub(SHOP_ITEMBUY_FIRST_CODE)?;
    let slot = usize::try_from(slot).ok()?;
    (slot < SHOP_ITEM_ROWS).then_some(ShopAction::ToggleRow(slot))
}

/// Try-on pick behind one `ITEMPRE` code (`None` outside the eight):
/// the same press stages the comment preview (game arm) and the
/// avatar-pane figure (restage).
fn shop_tryon_slot(code: u32) -> Option<ShopAction> {
    let slot = code.checked_sub(SHOP_ITEMPRE_FIRST_CODE)?;
    let slot = usize::try_from(slot).ok()?;
    (slot < SHOP_ITEM_ROWS).then_some(ShopAction::TryOn(slot))
}

/// Page count of a `per_page`-row list (at least one: an empty cart
/// still paints `1/1`, never `0/0`).
#[must_use]
pub fn shop_page_count(len: usize, per_page: usize) -> usize {
    len.div_ceil(per_page).max(1)
}

/// Staged cart-row hit areas in top-to-bottom order (the five
/// `CART_EX` rects).
#[must_use]
pub fn shop_cart_slots(placements: &[ScenePlacement]) -> Vec<Rect> {
    let mut slots: Vec<Rect> = placements
        .iter()
        .filter(|placed| {
            placed
                .code
                .checked_sub(SHOP_CART_TOGGLE_FIRST_CODE)
                .is_some_and(|slot| (slot as usize) < SHOP_CART_ROWS)
        })
        .map(|placed| placed.rect)
        .collect();
    slots.sort_by(|a, b| a.y.cmp(&b.y).then(a.x.cmp(&b.x)));
    slots
}

/// Whether one staged cart type icon belongs to an occupied row.
/// Exe `FUN_004a1580` (file `0xa1580`) calls the row writer
/// `FUN_005299b0` (file `0xa299b0`) only while `page*5 + row` is
/// below the cart length; other rows take the clear arm
/// (ev_c0925f93…, ev_33f66505…). The staged body then stays hidden
/// on empty rows. Geometry comes from the sorted `CART_EX` slots.
#[must_use]
pub fn shop_cart_type_row_kept(
    placed: &ScenePlacement,
    slots: &[Rect],
    cart_page: usize,
    cart_len: usize,
) -> bool {
    if placed.sprite.as_deref() != Some(SHOP_CART_TYPE_SPRITE) {
        return true;
    }
    slots
        .iter()
        .position(|slot| slot.y == placed.rect.y)
        .is_none_or(|row| cart_page.saturating_mul(SHOP_CART_ROWS) + row < cart_len)
}

/// Staged frame index for one occupied cart type icon. Exe
/// `FUN_005299b0` maps record kind 0/1/2 to surface frame 1/2/3
/// (ev_33f66505…); surfaces are zero-based, so subtract one.
#[must_use]
pub fn shop_cart_type_frame(
    placed: &ScenePlacement,
    slots: &[Rect],
    cart: &[CartRecord],
    cart_page: usize,
) -> Option<usize> {
    if placed.sprite.as_deref() != Some(SHOP_CART_TYPE_SPRITE) {
        return None;
    }
    let row = slots.iter().position(|slot| slot.y == placed.rect.y)?;
    let record = cart.get(cart_page.saturating_mul(SHOP_CART_ROWS) + row)?;
    Some(usize::from(
        cart_row_cells(record, row + 1).type_frame.saturating_sub(1),
    ))
}

/// Test-only record of the class identity and cleared defaults a 7.55
/// button constructor installs. The Rust client stages rects instead of
/// C++ button objects, so this model is the whole seam for the pin.
#[cfg(test)]
mod shop_button_constructor_tests {
    /// Vftable a pinned constructor installs (resolved VA in the pin).
    /// Each variant is the pinned C++ class with its `CCBtn` prefix
    /// omitted.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum ButtonVftable {
        /// `CCBtnShopCart::vftable` at `0x64c6e8`.
        ShopCart,
        /// `CCBtnGiftList::vftable` at `0x64c3d8`.
        GiftList,
        /// `CCBtnMShopRList::vftable` at `0x64c52c`.
        RankList,
        /// `CCBtnMShopLList::vftable` at `0x64c494`.
        LeftList,
        /// `CCBtnSelectMusic::vftable` at `0x64c658`.
        SelectMusic,
    }

    /// The five pinned button classes.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum ButtonClass {
        ShopCart,
        GiftList,
        RankList,
        LeftList,
        SelectMusic,
    }

    /// Constructor result fields named by the static pins. Word and
    /// byte offsets are object offsets; blocks are `(offset, bytes)`;
    /// set words are `(offset, value)`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct ButtonConstruction {
        vftable: ButtonVftable,
        base_setup_called: bool,
        cleared_word_offsets: &'static [u16],
        cleared_byte_offsets: &'static [u16],
        cleared_blocks: &'static [(u16, u16)],
        set_words: &'static [(u16, u32)],
        zero_arg_helper_calls: u8,
    }

    impl ButtonConstruction {
        fn constructed(class: ButtonClass) -> Self {
            match class {
                ButtonClass::ShopCart => Self::shop_cart(),
                ButtonClass::GiftList => Self::gift_list(),
                ButtonClass::RankList => Self::rank_list(),
                ButtonClass::LeftList => Self::left_list(),
                ButtonClass::SelectMusic => Self::select_music(),
            }
        }

        fn shop_cart() -> Self {
            Self {
                vftable: ButtonVftable::ShopCart,
                base_setup_called: true,
                // Exe 0x5296e0: two inlined memsets both target +0x64 (0x118 bytes).
                cleared_blocks: &[(0x64, 280), (0x64, 280)],
                cleared_word_offsets: &[0x17c, 0x180],
                ..Self::empty()
            }
        }

        fn gift_list() -> Self {
            Self {
                vftable: ButtonVftable::GiftList,
                base_setup_called: true,
                // Exe 0x51ea80: two memsets both target +0x64 (0x24 bytes); one helper call at +0x94.
                cleared_blocks: &[(0x64, 36), (0x64, 36)],
                cleared_word_offsets: &[0x8c, 0x90],
                zero_arg_helper_calls: 1,
                ..Self::empty()
            }
        }

        fn rank_list() -> Self {
            Self {
                vftable: ButtonVftable::RankList,
                base_setup_called: true,
                cleared_word_offsets: &[0x64, 0x68, 0x70],
                // Exe 0x5238f0 byte write is at +0x6c, not +0x6b.
                cleared_byte_offsets: &[0x6c],
                ..Self::empty()
            }
        }

        fn left_list() -> Self {
            Self {
                vftable: ButtonVftable::LeftList,
                base_setup_called: true,
                cleared_word_offsets: &[0x64],
                // Exe 0x520dd0 bytes are +0x74, +0x75 and +0x76.
                cleared_byte_offsets: &[0x74, 0x75, 0x76],
                zero_arg_helper_calls: 2,
                ..Self::empty()
            }
        }

        fn select_music() -> Self {
            Self {
                vftable: ButtonVftable::SelectMusic,
                base_setup_called: true,
                cleared_word_offsets: &[0x78, 0x7c, 0x80, 0x84, 0x88, 0x8c, 0x94, 0x98],
                set_words: &[(0x74, 0x00ff_ffff)],
                ..Self::empty()
            }
        }

        fn empty() -> Self {
            Self {
                vftable: ButtonVftable::ShopCart,
                base_setup_called: false,
                cleared_word_offsets: &[],
                cleared_byte_offsets: &[],
                cleared_blocks: &[],
                set_words: &[],
                zero_arg_helper_calls: 0,
            }
        }
    }

    /// WRONG TEST fixed: ShopCart ctor 0x5296e0 installs vftable, calls base, runs two +0x64 memsets of 280 bytes, clears +0x17c/+0x180. Evidence: ev_0c90b453a3b0fdbff7fa18b6b092c13f5e72752003b3cc9dd98de76c41aee81e; seam: test-only constructor table.
    #[test]
    fn shop_cart_button_uses_the_exe_class_defaults() {
        // seam: the constructor installs a vftable and clears its own
        // object fields; no live Rust caller constructs a C++ button.
        // VA 0x5296e0 / file 0x1296e0, ev 2620.8ffd...cd04.012b.
        let button = ButtonConstruction::constructed(ButtonClass::ShopCart);
        assert_eq!(button.vftable, ButtonVftable::ShopCart);
        assert!(button.base_setup_called, "base setup must run first");
        assert_eq!(button.cleared_blocks, &[(0x64, 280), (0x64, 280)]);
        assert_eq!(button.cleared_word_offsets, &[0x17c, 0x180]);
        assert!(button.cleared_byte_offsets.is_empty());
        assert!(button.set_words.is_empty());
    }

    /// WRONG TEST fixed: GiftList ctor 0x51ea80 calls base, two +0x64 memsets of 36 bytes, one helper at +0x94, clears +0x8c/+0x90. Evidence: ev_2e64f27c8a22c0fdefa08531109af3edeacd57869231d647f166a7d9db6ff7dc; seam: test-only constructor table.
    #[test]
    fn gift_list_button_uses_the_exe_class_defaults() {
        // seam: the constructor installs a vftable and clears its own
        // object fields; no live Rust caller constructs a C++ button.
        // VA 0x51ea80 / file 0x11ea80, ev 89b2.ec7d...2b.3bb1.3e11.
        let button = ButtonConstruction::constructed(ButtonClass::GiftList);
        assert_eq!(button.vftable, ButtonVftable::GiftList);
        assert!(button.base_setup_called, "base setup must run first");
        assert_eq!(button.cleared_blocks, &[(0x64, 36), (0x64, 36)]);
        assert_eq!(button.cleared_word_offsets, &[0x8c, 0x90]);
        assert_eq!(button.zero_arg_helper_calls, 1, "the 0x403db0 helper");
    }

    /// WRONG TEST fixed: RankList ctor 0x5238f0 clears words +0x64/+0x68/+0x70 and byte +0x6c. Evidence: ev_0684f8d8431dcf96a544aec41ebc97c1ad1bde43b73e838d190c5934f6a074e8; seam: test-only constructor table.
    #[test]
    fn music_shop_rank_list_button_uses_the_exe_class_defaults() {
        // seam: the constructor installs a vftable and clears its own
        // object fields; no live Rust caller constructs a C++ button.
        // VA 0x5238f0 / file 0x1238f0, ev a557.263f...4970.f1a9.
        let button = ButtonConstruction::constructed(ButtonClass::RankList);
        assert_eq!(button.vftable, ButtonVftable::RankList);
        assert!(button.base_setup_called, "base setup must run first");
        assert_eq!(button.cleared_word_offsets, &[0x64, 0x68, 0x70]);
        assert_eq!(button.cleared_byte_offsets, &[0x6c]);
    }

    /// Seam: pure constructor-field table; exe FUN_00526df0 installs the
    /// SelectMusic vftable, sets +0x74 to 0xffffff and clears +0x78..+0x98
    /// (ev_7f4320459938742ee6bcc893220ec8fe0b669ad4373f1242616d359e8e443714).
    #[test]
    fn select_music_button_uses_the_exe_class_defaults() {
        // seam: the constructor installs a vftable and writes its own
        // object fields; no live Rust caller constructs a C++ button.
        // VA 0x526df0 / file 0x126df0, ev 6457.8252...61f8.cb9d.
        let button = ButtonConstruction::constructed(ButtonClass::SelectMusic);
        assert_eq!(button.vftable, ButtonVftable::SelectMusic);
        assert!(button.base_setup_called, "base setup must run first");
        assert_eq!(button.set_words, &[(0x74, 0x00ff_ffff)]);
        assert_eq!(
            button.cleared_word_offsets,
            &[0x78, 0x7c, 0x80, 0x84, 0x88, 0x8c, 0x94, 0x98]
        );
    }

    /// WRONG TEST fixed: LeftList ctor 0x520dd0 calls two list helpers, clears word +0x64 and bytes +0x74/+0x75/+0x76. Evidence: ev_c8b5b85a780ee4ac334ec1a4498fb75c47618a82f845aa2349c0ca5b77c6186e; seam: test-only constructor table.
    #[test]
    fn music_shop_left_list_button_uses_the_exe_class_defaults() {
        // seam: the constructor installs a vftable and clears its own
        // object fields; no live Rust caller constructs a C++ button.
        // VA 0x520dd0 / file 0x120dd0, ev c575.d8c5...e5a5.
        let button = ButtonConstruction::constructed(ButtonClass::LeftList);
        assert_eq!(button.vftable, ButtonVftable::LeftList);
        assert!(button.base_setup_called, "base setup must run first");
        assert_eq!(button.zero_arg_helper_calls, 2, "two list helper records");
        assert_eq!(button.cleared_word_offsets, &[0x64]);
        assert_eq!(button.cleared_byte_offsets, &[0x74, 0x75, 0x76]);
    }
}

/// Cart total cell rects: `CHECKGEM` then `CHECKMONEY`. `FUN_004a0660`
/// (file `0xa0660`, `ev_3e020a4a…`) stages these two cells into object
/// offsets `+0x247c`/`+0x248c`; our staged `State_ItemShop.bnd` rects
/// carry the same geometry, so the painter reads them instead of using
/// literals. `None` when either cell is unstaged.
#[must_use]
pub fn shop_cart_total_rects(placements: &[ScenePlacement]) -> Option<(Rect, Rect)> {
    let gem = placements
        .iter()
        .find(|placed| placed.code == SHOP_CART_CHECKGEM_CODE)?
        .rect;
    let money = placements
        .iter()
        .find(|placed| placed.code == SHOP_CART_CHECKMONEY_CODE)?
        .rect;
    Some((gem, money))
}

/// Cart page-number rects: current-page tens+ones union, then total
/// tens+ones union (`None` when any digit slot is unstaged).
#[must_use]
pub fn shop_cart_page_rects(placements: &[ScenePlacement]) -> Option<(Rect, Rect)> {
    let digit = |code| {
        placements
            .iter()
            .find(|placed| placed.code == code)
            .map(|placed| placed.rect)
    };
    let (cur_tens, cur_ones, tot_tens, tot_ones) = (
        digit(SHOP_CART_PAGE_CUR_TENS_CODE)?,
        digit(SHOP_CART_PAGE_CUR_ONES_CODE)?,
        digit(SHOP_CART_PAGE_TOT_TENS_CODE)?,
        digit(SHOP_CART_PAGE_TOT_ONES_CODE)?,
    );
    Some((
        rect_union(cur_tens, cur_ones),
        rect_union(tot_tens, tot_ones),
    ))
}

/// One pager digit rect per code, in `CartPagerDigits` field order:
/// current tens, current units, total tens, total units.
#[must_use]
pub fn shop_cart_page_digit_rects(placements: &[ScenePlacement]) -> Option<[Rect; 4]> {
    let digit = |code| {
        placements
            .iter()
            .find(|placed| placed.code == code)
            .map(|placed| placed.rect)
    };
    Some([
        digit(SHOP_CART_PAGE_CUR_TENS_CODE)?,
        digit(SHOP_CART_PAGE_CUR_ONES_CODE)?,
        digit(SHOP_CART_PAGE_TOT_TENS_CODE)?,
        digit(SHOP_CART_PAGE_TOT_ONES_CODE)?,
    ])
}

/// Whether one staged pager digit mounts. A blank digit has no body
/// in the exe (`FUN_0x42f5a0` case 1), so its staged art is hidden
/// instead of inked with a zero.
#[must_use]
pub const fn shop_cart_page_digit_kept(code: u32, digits: CartPagerDigits) -> bool {
    let shown = if code == SHOP_CART_PAGE_CUR_TENS_CODE {
        digits.current_tens
    } else if code == SHOP_CART_PAGE_CUR_ONES_CODE {
        digits.current_ones
    } else if code == SHOP_CART_PAGE_TOT_TENS_CODE {
        digits.total_tens
    } else if code == SHOP_CART_PAGE_TOT_ONES_CODE {
        digits.total_ones
    } else {
        return true;
    };
    shown.is_some()
}

/// Bag page-number rects: current-page tens+ones union, then total
/// tens+ones union (`None` when any digit slot is unstaged). The
/// L = current / R = total pairing is ASSUMED (see the `LPAGECNT` /
/// `RPAGECNT` constants); next step: rig capture of a bag-page turn.
#[must_use]
pub fn shop_bag_page_rects(placements: &[ScenePlacement]) -> Option<(Rect, Rect)> {
    let digit = |code| {
        placements
            .iter()
            .find(|placed| placed.code == code)
            .map(|placed| placed.rect)
    };
    let (cur_tens, cur_ones, tot_tens, tot_ones) = (
        digit(SHOP_BAG_PAGE_CUR_TENS_CODE)?,
        digit(SHOP_BAG_PAGE_CUR_ONES_CODE)?,
        digit(SHOP_BAG_PAGE_TOT_TENS_CODE)?,
        digit(SHOP_BAG_PAGE_TOT_ONES_CODE)?,
    );
    Some((
        rect_union(cur_tens, cur_ones),
        rect_union(tot_tens, tot_ones),
    ))
}

/// Bounding union of two rects (pager digit pairs).
fn rect_union(first: Rect, second: Rect) -> Rect {
    let x1 = first.x.min(second.x);
    let y1 = first.y.min(second.y);
    let x2 = (first.x + i32::try_from(first.w).unwrap_or(0))
        .max(second.x + i32::try_from(second.w).unwrap_or(0));
    let y2 = (first.y + i32::try_from(first.h).unwrap_or(0))
        .max(second.y + i32::try_from(second.h).unwrap_or(0));
    Rect {
        x: x1,
        y: y1,
        w: u32::try_from((x2 - x1).max(0)).unwrap_or(0),
        h: u32::try_from((y2 - y1).max(0)).unwrap_or(0),
    }
}

// --- Song-shop board parity (ticket #21) ---
//
// Five songs per page under the staged `MS_EX_1..5` hit areas
// (`0x2D..0x31`, 353x86 tiling the song box on the staged dump).
// Row TITLE/ARTIST/EDITOR/GENRE/BPM cells ink the staged `MMS`
// TEXT templates (`0x36`/`0x38..0x3B`, row-local, tiled over the
// staged slots like the lanking templates); the ISBUY cell
// (`0x37`) names the fetched 4031 flags (`FREE`/`OWNED`, format
// ours-by-design, values DATA). GEM_PRICE/WON_PRICE cells
// (`0x40`/`0x45`) and the DIFF cell (`0x3C`) stay blank: no price
// or level→cell source is pinned (next step: gateway replay
// pinning the price words plus a rig capture of the DIFF cell at
// a known song). TITLE/DIFF/BPM sorts (`0x80..0x82`) reuse the
// catalog sort keys with ASSUMED ascending directions (same named
// next step as lanking); the TOP100 arm (`0x7D..0x84`) stages its eight
// bound chrome rects and records the pressed control (#408) — the
// qualified press frame shows no ranking board, so standings stay
// OPEN (next step: a live board frame plus a 5011 response). PRICE
// (`0x83`) and 3KEY/7KEY filter semantics, MYALL owned-list pager,
// search, cart rows, gift, and download stay display-only OPEN
// (next step: SendInput sweep on the live board per the
// `~/scratch/planet-verify/` recipe). Per-row GEM_BUY/WON_BUY
// (`0x41`/`0x46`, row-local, tiled per slot) only stage the bag;
// the cart BUYITEM (`0x5D`) sends one empty 5015 after the exe
// gates (P2 pin). The two 5010 exe constants are a reply case and
// a web/event queue, never a click send; the 5011 shape stays OPEN.

/// First song-row hit area (`IDC_BUTTON_MS_EX_1`); five run
/// contiguously through `+4` (block walk + staged dump).
pub const MSHOP_EX_FIRST_CODE: u32 = 0x1A01_802D;
/// Visible song rows per page (five staged `MS_EX` hit areas).
pub const MSHOP_SONG_ROWS: usize = 5;
/// Row-local TEXT templates, tiled over the staged `MS_EX` slots:
/// title, bought flag, artist, editor, genre, tempo.
pub const MSHOP_TITLE_CODE: u32 = 0x1A40_0036;
pub const MSHOP_ISBUY_CODE: u32 = 0x1A40_0037;
pub const MSHOP_ARTIST_CODE: u32 = 0x1A40_0038;
pub const MSHOP_EDITOR_CODE: u32 = 0x1A40_0039;
pub const MSHOP_GENRE_CODE: u32 = 0x1A40_003A;
pub const MSHOP_BPM_CODE: u32 = 0x1A40_003B;
/// Row-local DIFF cell (`IDC_TEXT_MSHOP_MMS_DIFF`, `0x1A40003C`):
/// the catalog's three chart levels (frame `4debf1f0…` reads
/// `3/7/10`), row-local like the other MMS templates.
pub const MSHOP_DIFF_CODE: u32 = 0x1A40_003C;
/// Row-local gem/won price cells (`0x1A400040`/`0x1A400045`):
/// the qualified shop frame reads `G 3000` and `W 0` from the
/// catalog's table-3 price words (`docs/file-formats/ojn.md`).
pub const MSHOP_GEM_PRICE_CODE: u32 = 0x1A40_0040;
pub const MSHOP_WON_PRICE_CODE: u32 = 0x1A40_0045;
/// Bottom wallet money texts (`0x1A400019`/`0x1A40001A`, staged
/// rects `(41,567)-(136,580)` and `(166,567)-(261,580)`): the
/// `G 15527` / `W 0` words in frame `964be986…`, fed by 5029.
pub const MSHOP_MONEY_GEM_CODE: u32 = 0x1A40_0019;
pub const MSHOP_MONEY_WON_CODE: u32 = 0x1A40_001A;
/// Row-local buy buttons, tiled over the staged `MS_EX` slots:
/// gem buy, won buy.
pub const MSHOP_GEM_BUY_CODE: u32 = 0x1A20_0041;
pub const MSHOP_WON_BUY_CODE: u32 = 0x1A20_0046;
/// Bag item codes passed to the exe's add helper `FUN_0053ad10(1, id,
/// code)`: won-priced rows choose `0x43`, gem-priced rows `0x47`
/// (`ev_26ac6479…` via spec #179 row 21).
pub const MSHOP_BAG_WON_CODE: u16 = 0x43;
pub const MSHOP_BAG_GEM_CODE: u16 = 0x47;
/// BUYITEM control invoked through the state vtable after a successful
/// row add. The ticket names `0x1A20005F`; `docs/musicshop.md` groups
/// `0x1A20005D..5F` as BUYITEM plus cart pagers and our hit-tested cart
/// BUYITEM stays `0x5D`. This marker records the ticket's vtable-invoked
/// code only; it is never hit-tested (#833).
pub const MSHOP_BUYITEM_INVOKE_CODE: u32 = 0x1A20_005F;
/// GIFTITEM cart control (`0x1A200073`, `MShop_Btn_Cart_GiftItem.ojs`).
/// Case `0x73` shares BUYITEM's cash/gem ladder but writes mode 2
/// (`ev_26ac6479…`, #834).
pub const MSHOP_GIFT_CODE: u32 = 0x1A20_0073;
/// Pinned notice words for the row-buy ladder (VA `0x64a5f0` with
/// `%d` = ten bag entries, and VA `0x6486a4`).
pub const MSHOP_CART_FULL_NOTICE: &str = "장바구니에 담을 수 있는 곡의 개수는 최대 10개 입니다.";
pub const MSHOP_DUPLICATE_ITEM_NOTICE: &str = "중복된 아이템을 쇼핑백에 담을 수 없습니다.";
/// O2CASH shortfall posted by BUYITEM/GIFTITEM (VA `0x648B38`).
pub const MSHOP_CASH_SHORTFALL_NOTICE: &str = "결제할 오투캐쉬(O2CASH)가 부족합니다.";
/// Gem shortfall posted by BUYITEM/GIFTITEM (VA `0x64A66C`).
pub const MSHOP_GEM_SHORTFALL_NOTICE: &str = "결제할 잼(GEM)이 부족합니다.";
/// Shop-list pager (`IDC_BUTTON_MSHOP_MSALL_LEFT/RIGHT`): left
/// steps back, right steps forward (ASSUMED pairing — same named
/// next step as lanking).
pub const MSHOP_MSALL_LEFT_CODE: u32 = 0x1A20_000A;
pub const MSHOP_MSALL_RIGHT_CODE: u32 = 0x1A20_000B;
/// Owned-list pager (`IDC_BUTTON_MSHOP_MYALL_LEFT/RIGHT`): the exe
/// steps left only while the page is non-zero (holding at page zero),
/// clamps right, and only answers outside a download
/// (`FUN_004c7f70` cases `0x1A20000C/0x0D`, #817).
pub const MSHOP_MYALL_LEFT_CODE: u32 = 0x1A20_000C;
pub const MSHOP_MYALL_RIGHT_CODE: u32 = 0x1A20_000D;
/// Six color filters (`IDC_BUTTON_MSHOP_MS_NEW..SILVER`) and the four
/// box-line frames they stage (`0x1A500004..07`). The filter arm
/// writes index + 1 into the frame setter (`FUN_004c7f70`, #813).
pub const MSHOP_GENRE_FILTER_FIRST_CODE: u32 = 0x1A20_1010;
pub const MSHOP_GENRE_FILTER_COUNT: u32 = 6;
/// The five labelled tiers behind `GOLD..SILVER` (`0x4cc980` buckets
/// the 0x1b4-byte catalog records by their `+0x194` label word, which
/// is `OJNList.dat` table 5 category 1..=5). `NEW` is the separate
/// entry-list arm at exe state `+0x1c4`, not a label bucket.
pub const MSHOP_TIER_COUNT: usize = 5;
/// GOLD's hint at VA `0x64a7ac` (file `0x24a7ac`): the text
/// `FUN_004ca820` hands to the floating-tooltip painter `FUN_00513c60`.
pub const MSHOP_GOLD_TIER_HINT: &str = "장르 구분없이 오투잼 최고수준의 곡만 엄선";
/// BLACK's hint at VA `0x64a78c` (file `0x24a78c`).
pub const MSHOP_BLACK_TIER_HINT: &str = "진정한 오투잼 매니아를 위한 곡";
/// BLUE's hint at VA `0x64a76c` (file `0x24a76c`).
pub const MSHOP_BLUE_TIER_HINT: &str = "대중가요로 구성된 베스트 콜랙션";
/// RED's hint at VA `0x64a748` (file `0x24a748`).
pub const MSHOP_RED_TIER_HINT: &str = "오투잼에서 제작한 가요풍의 자작곡";
/// SILVER's hint at VA `0x64a730` (file `0x24a730`).
pub const MSHOP_SILVER_TIER_HINT: &str = "기타 다양한 장르의 곡";
/// The five tier hints in control-code order (`0x1a201011..0x1a201015`),
/// indexed by `MusicShopGenreFilter::tier_bucket`. The slot
/// `FUN_004ca820` (VA `0x4ca820`, file `0xca820`) is the state's
/// tooltip-text method: vtable entry `+0x44` of `CStateMShop::vftable`,
/// reached only by message kind 4 through the shared adapter
/// `FUN_0048c130`, and its only effect is the painter call at ink
/// `0xfff9`. No press arm paints or posts these strings, and no shell
/// path paints them yet: the kind-4 hover poster stays OPEN (#1243,
/// `docs/parity/musicshop-live-input-statics.md`).
pub const MSHOP_TIER_HINTS: [&str; MSHOP_TIER_COUNT] = [
    MSHOP_GOLD_TIER_HINT,
    MSHOP_BLACK_TIER_HINT,
    MSHOP_BLUE_TIER_HINT,
    MSHOP_RED_TIER_HINT,
    MSHOP_SILVER_TIER_HINT,
];
pub const MSHOP_BOX_FRAME_FIRST_CODE: u32 = 0x1A50_0004;
pub const MSHOP_BOX_FRAME_COUNT: u32 = 4;
/// Bottom box line (`IDC_IMAGE_MSHOP_LEFTBOXLINE_BOTTOM`,
/// `MShop_LeftBoxLine_Bottom.ojs`): the fourth box-line frame.
/// At NEW entry its rect shows the backdrop bake, not any sheet
/// frame (see `music_shop_scene_kept`).
pub const MSHOP_BOXLINE_BOTTOM_CODE: u32 = MSHOP_BOX_FRAME_FIRST_CODE + 3;

/// One song-shop color filter, in the exe's control-code order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MusicShopGenreFilter {
    /// `NEW`, the filter enabled at shop entry.
    #[default]
    New,
    /// `GOLD`.
    Gold,
    /// `BLACK`.
    Black,
    /// `BLUE`.
    Blue,
    /// `RED`.
    Red,
    /// `SILVER`.
    Silver,
}

impl MusicShopGenreFilter {
    /// The five label buckets behind the colour filters, in exe code
    /// order. `NEW` is absent because its list is the entry list.
    pub const LABELLED_TIERS: [Self; MSHOP_TIER_COUNT] =
        [Self::Gold, Self::Black, Self::Blue, Self::Red, Self::Silver];

    /// Zero-based filter index (the exe's state `+0x14e` offset).
    #[must_use]
    pub const fn index(self) -> u32 {
        match self {
            Self::New => 0,
            Self::Gold => 1,
            Self::Black => 2,
            Self::Blue => 3,
            Self::Red => 4,
            Self::Silver => 5,
        }
    }

    /// Box-line frame index the filter stages (`index + 1`).
    #[must_use]
    pub const fn frame_index(self) -> u32 {
        self.index() + 1
    }

    /// Label-bucket slot (`0..5`) of a labelled tier. `NEW` is the
    /// entry list and owns no label bucket, so it returns `None`.
    #[must_use]
    pub fn tier_bucket(self) -> Option<usize> {
        if self == Self::New {
            return None;
        }
        Self::LABELLED_TIERS.iter().position(|tier| *tier == self)
    }

    /// Filter behind one `MS_NEW..SILVER` code.
    #[must_use]
    pub fn from_code(code: u32) -> Option<Self> {
        let offset = code.checked_sub(MSHOP_GENRE_FILTER_FIRST_CODE)?;
        match offset {
            0 => Some(Self::New),
            1 => Some(Self::Gold),
            2 => Some(Self::Black),
            3 => Some(Self::Blue),
            4 => Some(Self::Red),
            5 => Some(Self::Silver),
            _ => None,
        }
    }
}
/// Download controls (`0x1A20000E` START, `0x1A20000F` CANCEL).
/// Their rects stage with the shop, but the shop-side 5012 send
/// site is OPEN, so both stay inert instead of guessing a wire
/// ride (#179 story 17).
/// Owned-list header sorts (`IDC_BUTTON_MSHOP_MY_TITLE/PLAYTIME/
/// DOWNSTATUS`, `0x1A200016..18`). `FUN_004d2660` VA `0x4d2660`
/// routes each code to its own comparator and toggles one direction
/// word at `state+0x370 + index*4` (evidence
/// `ev_b0506437a4ea82d1321f6c55cfc20fdab8eef49734591c22d0bb50fe9710baa1`,
/// comparators `ev_0b02af203b1f902309426f69cb8e8a169e07f6b24c2a492635804d464cd900f6`,
/// `ev_4a1cc12bf001f4152c7964bfd8f188a284f841a1a5ed905a6acd907ad2f827d6`,
/// `ev_01b810adfa5908e568df2920399c5c466ae6eb887590d07eb11a2932a317a3de`).
/// The play-time and download-date fields have no shell source yet.
pub const MSHOP_RANK_BUTTON_FIRST_CODE: u32 = 0x1A20_0016;
pub const MSHOP_RANK_BUTTON_LAST_CODE: u32 = 0x1A20_0018;
pub const MSHOP_OWNED_TITLE_SORT_CODE: u32 = 0x1A20_0016;
pub const MSHOP_OWNED_PLAYTIME_SORT_CODE: u32 = 0x1A20_0017;
pub const MSHOP_OWNED_DOWNSTATUS_SORT_CODE: u32 = 0x1A20_0018;

/// One owned-list sort key, in the exe's header order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnedSort {
    /// Title: the exe comparator uses the catalog title bytes and id.
    Title,
    /// Play time: the exe comparator reads ASCII digit fields the
    /// shell does not stage; the local fallback keeps id order.
    PlayTime,
    /// Download status: the exe comparator reads three date-like
    /// bytes; the local fallback uses the installed chart bit.
    DownloadStatus,
}

impl OwnedSort {
    /// Index into the exe's three direction words.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Title => 0,
            Self::PlayTime => 1,
            Self::DownloadStatus => 2,
        }
    }

    /// Sort key behind one owned-header code.
    #[must_use]
    pub const fn from_code(code: u32) -> Option<Self> {
        match code {
            MSHOP_OWNED_TITLE_SORT_CODE => Some(Self::Title),
            MSHOP_OWNED_PLAYTIME_SORT_CODE => Some(Self::PlayTime),
            MSHOP_OWNED_DOWNSTATUS_SORT_CODE => Some(Self::DownloadStatus),
            _ => None,
        }
    }
}
/// Music-shop SEARCH edit and button (`0x1A30007B`/`0x1A20007C`).
/// The init stages the Korean hint; the SEARCH arm lowercases the
/// edit text and every catalog title through `FUN_005f7310`
/// (#815). It sends no wire and opens no web page: the `0x53e`-body
/// builder callers are shop entry and DOWN_CANCEL, not this press.
/// CASHFILLUP (`0x1A200009`) posts notice id `0x12` when the exe's
/// web helper claims a code-0 entry, then the native side opens a
/// `cash_bill` page (#528; `docs/musicshop-search-cashfillup-statics.md`).
pub const MSHOP_SEARCH_EDIT_CODE: u32 = 0x1A30_007B;
pub const MSHOP_SEARCH_CODE: u32 = 0x1A20_007C;
pub const MSHOP_CASH_FILLUP_CODE: u32 = 0x1A20_0009;
/// The click posts notice id `0x12` when `FUN_00556680(0)` claims a
/// code-0 web entry (a zero return); a nonzero return is silent.
/// The exe's notice copy is OPEN; our client uses a legible fallback
/// caption, never an exe-text claim (#836/#528).
pub const MSHOP_CASHFILLUP_NOTICE_ID: u16 = 0x12;
pub const MSHOP_CASHFILLUP_FALLBACK_CAPTION: &str = "WEB UNAVAILABLE (0x12)";

/// Music-shop top-right chrome (#829). CONFERENCE (`0x1A200087`)
/// posts notice id `0x14` from `FUN_004c7f70`; MESSENGER
/// (`0x1A200088`) calls `FUN_004d6890` (VA `0x4d6890`,
/// `ev_f55061f4…`) and posts one of two strings at VA `0x647dc0` /
/// `0x647e08`. The notice-id copy and the branch writer are OPEN.
pub const MSHOP_CONFERENCE_CODE: u32 = 0x1A20_0087;
pub const MSHOP_MESSENGER_CODE: u32 = 0x1A20_0088;
pub const MSHOP_CONFERENCE_NOTICE_ID: u8 = 0x14;
pub const MSHOP_MESSENGER_UNAVAILABLE_NOTICE: &str = "메신져 서버와 연결이 되지 않았습니다.";
pub const MSHOP_MESSENGER_LOADING_NOTICE: &str = "메신져 정보를 로딩중 입니다.";

/// Messenger branch behind the two pinned MESSENGER notices. The exe
/// reads global `0x7684d8` fields; no wire writer or tapped frame pins
/// them yet, so callers stage the branch (next step: a messenger-state
/// fixture and one qualified press frame).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MusicShopMessengerState {
    /// Connection-lost notice at VA `0x647dc0` (default branch).
    #[default]
    Disconnected,
    /// Info-loading notice at VA `0x647e08`.
    Loading,
}

/// Pinned CP949 copy for the search edit hint and its two notices.
pub const MSHOP_SEARCH_HINT: &str = "곡제목 입력";
pub const MSHOP_EMPTY_SEARCH_NOTICE: &str = "검색어를 입력해주세요!!";
pub const MSHOP_NO_SEARCH_HITS_NOTICE: &str = "검색된 곡이 없습니다.";

/// Lightboard tooltip (`0x1A50006E`). The exe writes its lines with
/// `굴림체` and falls back to the banner below. The font name is
/// evidence only: our rasterizer uses the owner's cross-platform
/// system font; the pinned copy and control geometry are the claim
/// (#819).
pub const MSHOP_LIGHTBOARD_TOOLTIP_CODE: u32 = 0x1A50_006E;
pub const MSHOP_LIGHTBOARD_FONT: &str = "굴림체";
pub const MSHOP_LIGHTBOARD_FALLBACK: &str = "신나는 음악게임 오투잼";
/// Magenta notice read from the v4 quiesced exe frame
/// (`~/scratch/paired-shots-v4/states/musicshop/exe.png`, ink bbox
/// (709,21)-(772,30)): one entry of that scenario's lightboard
/// notice list, not the rest source. The exe rest writer
/// (`FUN_004c7b80`, VA `0x4c7b80`, `ev_5577698d…`) draws the staged
/// notice entries, or the pinned fallback string at VA `0x64a5bc`
/// (`ev_a3da8646…`) when the list is empty; see
/// `paint_music_shop_lightboard_rest_notice`.
pub const MSHOP_LIGHTBOARD_ENTRY_NOTICE: &str = "바뀐 음악점수 확인";

/// Whether a lightboard figure stays painted at a hover point.
#[must_use]
pub fn music_shop_tooltip_kept(placed: &ScenePlacement, hovered: bool) -> bool {
    placed.code != MSHOP_LIGHTBOARD_TOOLTIP_CODE || hovered
}

/// Row-local art codes that tile the five catalog rows. The
/// `STATE_MUSICSHOP` control list pairs each code with five `.bnd`
/// clones (`MShop_MS_MusicBox.ojs`, `MShop_MS_New.ojs`, the color and
/// price plates and both buy plates). The NEW entry frame paints the
/// promo backdrop instead; these clones ink only on a color filter
/// (`story-shops/music-interact` `musicshop.png` vs `music-page.png`).
pub const MUSIC_SHOP_ROW_ART_CODES: [u32; 9] = [
    0x1A50_0032,
    0x1A50_0034,
    0x1A50_0035,
    0x1A50_003D,
    0x1A50_003F,
    0x1A20_0041,
    0x1A50_0042,
    0x1A50_0044,
    0x1A20_0046,
];
/// First row-local art code (named for the entry-state guard).
pub const MSHOP_MS_BACK_CODE: u32 = MUSIC_SHOP_ROW_ART_CODES[0];
/// Cart backdrop (`IDC_IMAGE_NSHOP_MYCART_BACK`, `MShop_Cart_Back.ojs`).
/// The exe's entry frame has the Download plate there; the cart
/// backdrop belongs to the other face toggle (#820).
pub const MSHOP_CART_BACK_CODE: u32 = 0x1A50_005A;
/// Entry-state chrome whose resting face is already baked into
/// `State_MShop.ojs`: BACK and the two pager pairs. Painting their
/// multi-frame bodies over it produced the bright blue pressed face
/// in the v3 pair; no press is pinned at entry (#399/#814).
/// DOWN_START (`0x1A20000E`) rests baked too: at the Download entry
/// the exe rect `(699,312)-(781,336)` equals the backdrop exactly
/// (0 diff px) while its sheet frames differ (904/1352 px), and
/// `FUN_004cf480` writes its words from the inverse face word
/// (`ev_f90d7180…`); hover/press paint stays OPEN like the others.
/// OPENVIEW (`0x1A200003`, const below as `MSHOP_PREVIEW_PLATE_CODE`)
/// and CASHFILLUP (`0x1A200009`) rest baked too: at Download entry
/// the exe OPENVIEW rect `(238,477)-(349,509)` equals the
/// `MShop_Front_BG.ojs` bake exactly and the CASHFILLUP rect
/// `(271,560)-(365,585)` equals the backdrop exactly (0 diff px
/// each, tol 8), while both sheets' frame 0 differ (2715/1545 px).
/// Neither code has a resting writer: `FUN_004cf480`
/// (`ev_1568167a…`), `FUN_004cf610` (`ev_724d8c1d…`), and entry
/// `FUN_004c6d70` never look them up, and the OPENVIEW code bytes
/// occur only inside the press dispatcher `FUN_004c7f70`
/// (`ev_3136c69c…`); press paint stays OPEN like DOWN_START.
const MUSIC_SHOP_BAKED_CHROME_CODES: [u32; 23] = [
    0x1A20_0008,
    MSHOP_DOWN_START_CODE,
    MSHOP_PREVIEW_PLATE_CODE,
    MSHOP_CASH_FILLUP_CODE,
    MSHOP_OWNED_TITLE_SORT_CODE,
    MSHOP_OWNED_PLAYTIME_SORT_CODE,
    MSHOP_OWNED_DOWNSTATUS_SORT_CODE,
    MSHOP_GENRE_FILTER_FIRST_CODE,
    MSHOP_GENRE_FILTER_FIRST_CODE + 1,
    MSHOP_GENRE_FILTER_FIRST_CODE + 2,
    MSHOP_GENRE_FILTER_FIRST_CODE + 3,
    MSHOP_GENRE_FILTER_FIRST_CODE + 4,
    MSHOP_GENRE_FILTER_FIRST_CODE + 5,
    MSHOP_RANK_HEADER_FIRST_CODE,
    MSHOP_RANK_HEADER_FIRST_CODE + 1,
    MSHOP_RANK_HEADER_FIRST_CODE + 2,
    MSHOP_RANK_HEADER_FIRST_CODE + 3,
    MSHOP_RANK_HEADER_FIRST_CODE + 4,
    MSHOP_RANK_HEADER_FIRST_CODE + 5,
    MSHOP_MSALL_LEFT_CODE,
    MSHOP_MSALL_RIGHT_CODE,
    MSHOP_MYALL_LEFT_CODE,
    MSHOP_MYALL_RIGHT_CODE,
];
/// Transfer animation body (`0x1A500024`). The v3 exe entry frame
/// has an empty dark strip here; the body stores 26 stacked frames,
/// which read as a black bar when painted unselected. Entry hides it.
pub const MSHOP_DN_PROG_ANI_CODE: u32 = 0x1A50_0024;
/// Messenger popup callout (`0x1A50008A`). The v3 exe entry frame
/// has no callout; no press/writer is pinned, so its art stays hidden.
pub const MSHOP_MESSENGER_POPUP_CODE: u32 = 0x1A50_008A;

/// Cart-only art codes: the backdrop, cart buttons, pagers, page
/// numbers and row plates. They belong to the CART face (`#820`),
/// not to the Download face shown at shop entry.
const MUSIC_SHOP_CART_ART_CODES: [u32; 11] = [
    MSHOP_CART_BACK_CODE,
    0x1A20_005D,
    0x1A20_005E,
    0x1A20_005F,
    0x1A50_0066,
    0x1A50_0069,
    0x1A50_006A,
    0x1A50_006B,
    0x1A50_006C,
    0x1A50_006D,
    0x1A20_0073,
];

/// Keep only the staged figures the visible musicshop face owns.
/// The entry frame (`4f6d9a2f…`) pins NEW + Download: the promo
/// backdrop and download panel, with no catalog clones, no cart
/// backdrop and no TOP100 badge (entry property 0, #827). A color
/// filter reveals the catalog clones (#813); the other tab reveals
/// the cart plate (#820). The TOP100 badge has no nonzero writer
/// pinned, so its art stays hidden; the press marker remains a
/// separate painter over the staged rect. The tooltip follows the
/// pointer as before.
#[must_use]
pub fn music_shop_scene_kept(
    placed: &ScenePlacement,
    genre: MusicShopGenreFilter,
    face: MusicShopFace,
    hovered: bool,
) -> bool {
    if !music_shop_tooltip_kept(placed, hovered) {
        return false;
    }
    if placed.code == MSHOP_TOP100_CODE
        || placed.code == MSHOP_MESSENGER_POPUP_CODE
        || placed.code == MSHOP_DN_PROG_ANI_CODE
        || MUSIC_SHOP_BAKED_CHROME_CODES.contains(&placed.code)
    {
        return false;
    }
    if MUSIC_SHOP_ROW_ART_CODES.contains(&placed.code)
        || placed.code == MSHOP_BOXLINE_BOTTOM_CODE
        || MSHOP_ENTRY_PAGER_DIGIT_CODES.contains(&placed.code)
    {
        // The bottom box line rests on the same NEW gate: at entry
        // the exe strip (x200-271, y558-587) equals the backdrop
        // (88 px, the W-digit glyphs) while every composited sheet
        // frame 0-5 differs by 806-809 px; the filter arm
        // (`FUN_004c7f70`, #813) is the box-frame selector, and no
        // box-line writer runs at entry (`ev_1568167a…`,
        // `ev_724d8c1d…`, `ev_1c4a4f2a…`). The LEFT/RIGHT/TOP
        // lines keep painting frame 0: pixel-identical to the
        // bake at entry (0-68 px rounding), so no gate is proven
        // for them.
        return genre != MusicShopGenreFilter::New;
    }
    if MUSIC_SHOP_CART_ART_CODES.contains(&placed.code) {
        return face == MusicShopFace::Cart;
    }
    // Tab-delete cluster (`FUN_004cf480`, VA `0x4cf480`,
    // `ev_f90d7180…`): TABDELETE_BACK and MUSICDELETE_BASE take the
    // face word at control+0x20 and frame 0 on their +0x58 view
    // (`FUN_0042f870(1, 0)`); MUSICDELETE takes the face word at
    // +0x20/+0x24. At the Download face word (0, `FUN_004c7d50`
    // `ev_31423d6f…`) the exe rects equal the backdrop exactly, so
    // the plates paint only on the Cart face.
    if placed.code == MSHOP_TAB_DELETE_BACK_CODE
        || placed.code == MSHOP_MUSICDELETE_BASE_CODE
        || placed.code == MSHOP_MUSICDELETE_CODE
    {
        return face == MusicShopFace::Cart;
    }
    true
}

/// Whether the pointer sits in the staged lightboard tooltip rect.
#[must_use]
pub fn music_shop_tooltip_hovered(placements: &[ScenePlacement], x: i32, y: i32) -> bool {
    placements
        .iter()
        .filter(|placed| placed.code == MSHOP_LIGHTBOARD_TOOLTIP_CODE)
        .any(|placed| super::paint::rect_hit(&placed.rect, x, y))
}
/// Music-shop EXIT/BACK plate (`0x1A200008`, bnd rect
/// `(711,569)-(794,593)`): the visible BACK button. The local
/// return is pinned by the bnd arm; the shared 5007 ExitShop send is
/// pinned by the Item Shop BACK tap (`94b2ea8f…a2508`), but a music
/// shop BACK frame is still OPEN (#399).
pub const MSHOP_EXIT_CODE: u32 = 0x1A20_0008;
/// Preview plate (`0x1A200003`): the exe arm clears this plate and the
/// six rank-header frames before refilling the five song rows (#916).
pub const MSHOP_PREVIEW_PLATE_CODE: u32 = 0x1A20_0003;
pub const MSHOP_DOWN_START_CODE: u32 = 0x1A20_000E;
pub const MSHOP_DOWN_CANCEL_CODE: u32 = 0x1A20_000F;
/// Download progress bars (`0x1A500022/23`): the exe styles both
/// with mode 2 while a transfer handle stands (#832).
pub const MSHOP_CURRENT_PROGRESS_CODE: u32 = 0x1A50_0022;
pub const MSHOP_TOTAL_PROGRESS_CODE: u32 = 0x1A50_0023;
/// First download caption (`IDC_TEXT_MSHOP_DN_CURRENTMUSIC`, `0x1A40001B`).
pub const MSHOP_DOWN_TEXT_CODE: u32 = 0x1A40_001B;
/// Owned/download face tabs (`IDC_IMAGE_MSHOP_TABDOWN/TABDELETE`,
/// `0x1A600076/77`): FUN_004c7d50 writes 0/1 to the face flag.
pub const MSHOP_TAB_DOWN_CODE: u32 = 0x1A60_0076;
pub const MSHOP_TAB_DELETE_CODE: u32 = 0x1A60_0077;
/// Delete-tab back plate (`IDC_IMAGE_MSHOP_TABDELETE_BACK`,
/// `MShop_DeleteTab.ojs`): `FUN_004cf480` writes the face word at
/// +0x20 and pins view frame 0 (`ev_f90d7180…`, `ev_5e1f6442…`).
pub const MSHOP_TAB_DELETE_BACK_CODE: u32 = 0x1A50_0078;
/// Music-delete base plate (`IDC_IMAGE_MSHOP_MUSICDELETE_BASE`,
/// `MShop_Btn_MDeleteBase.ojs`): same face-word and frame-0 writes
/// as the back plate (`ev_f90d7180…`).
pub const MSHOP_MUSICDELETE_BASE_CODE: u32 = 0x1A50_0079;
/// Which face the two tab images select. The exe's two flag writes
/// are pinned; naming the faces follows the tab control names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MusicShopFace {
    /// Download face (tab `0x1A600076`).
    #[default]
    Download,
    /// Cart/delete face (tab `0x1A600077`).
    Cart,
}
/// Shop-list sort buttons (`IDC_BUTTON_MSHOP_MS_TITLE/DIFF/BPM`):
/// directions ASSUMED ascending (same named next step as lanking).
pub const MSHOP_TITLE_SORT_CODE: u32 = 0x1A20_0080;
pub const MSHOP_DIFF_SORT_CODE: u32 = 0x1A20_0081;
pub const MSHOP_BPM_SORT_CODE: u32 = 0x1A20_0082;
/// TOP100 rank-table header keys (`0x1A20007E..83`): 3KEY, 7KEY,
/// TITLE, DIFF, BPM, PRICE. `FUN_004c7f70` routes all six to
/// `FUN_004d66b0` (VA `0x4d66b0`, `ev_74dbde37…`), which selects one
/// of six rank vectors by state `+0x538`. TITLE/DIFF/BPM double as the
/// sort codes above; the vectors' contents and wire source stay OPEN
/// (next step: a 5011 rank wire pin and a board-visible press frame).
pub const MSHOP_RANK_HEADER_FIRST_CODE: u32 = 0x1A20_007E;
pub const MSHOP_RANK_HEADER_LAST_CODE: u32 = 0x1A20_0083;
/// The six headers own six direction words at state
/// `+0x194 + index*4` (`0x18` bytes, `FUN_004c7f70` memsets them on a
/// tier press and `FUN_004d5720` at VA `0x4d5720` flips one per press).
pub const MSHOP_RANK_HEADER_COUNT: usize = 6;
pub const MSHOP_RANK_3KEY_CODE: u32 = MSHOP_RANK_HEADER_FIRST_CODE;
pub const MSHOP_RANK_7KEY_CODE: u32 = MSHOP_RANK_HEADER_FIRST_CODE + 1;
pub const MSHOP_RANK_PRICE_CODE: u32 = MSHOP_RANK_HEADER_LAST_CODE;

/// Selector word written to state `+0x14e` (`+0x538` bytes) by one
/// header press. Exe `FUN_004d5720` (VA `0x4d5720`) writes `6` for
/// 3KEY (`0x1A20007E`) and `7` for 7KEY (`0x1A20007F`); TITLE, DIFF,
/// BPM and PRICE only flip their direction word and sort the vector
/// `FUN_004d66b0` chose from the existing selector, so they return
/// `None` here. Evidence
/// `ev_1ac029d86c652de4cffc32bcf92c6d1f2e9ee7b3990f85d17de98137f6447248`.
#[must_use]
pub const fn music_shop_rank_header_key(code: u32) -> Option<u32> {
    match code {
        MSHOP_RANK_3KEY_CODE => Some(6),
        MSHOP_RANK_7KEY_CODE => Some(7),
        _ => None,
    }
}

/// Cart pager (`IDC_BUTTON_MSHOP_MYCART_LEFT/RIGHT`).
pub const MSHOP_CART_LEFT_CODE: u32 = 0x1A20_005E;
pub const MSHOP_CART_RIGHT_CODE: u32 = 0x1A20_005F;
/// Five-song cap notice at VA `0x64a7d8` (`FUN_004cdca0`).
pub const MSHOP_FIVE_SONG_CAP_NOTICE: &str = "5개 이상 선택할수 없습니다.";
/// MUSICDELETE confirmation at VA `0x64a5d4` (`FUN_004c7f70`).
pub const MSHOP_MUSICDELETE_NOTICE: &str = "선택한 파일을 지우겠습니까?";
/// MUSICDELETE button (`IDC_BUTTON_MSHOP_MUSICDELETE`, `0x1A20007A`).
pub const MSHOP_MUSICDELETE_CODE: u32 = 0x1A20_007A;
/// DOWN_CANCEL confirmation at VA `0x64a710` (`FUN_004c7f70`).
pub const MSHOP_DOWN_CANCEL_NOTICE: &str = "다운로드를 취소하시겠습니까?";
/// One music-shop notice, identified by its pinned CP949 text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicShopNotice {
    /// A sixth owned row was picked while five were marked.
    FiveSongCap,
    /// MUSICDELETE asked before removing the selected files.
    DeleteFiles,
    /// DOWN_CANCEL asked before cancelling an active transfer.
    CancelDownload,
    /// SEARCH pressed with empty or unchanged edit text.
    EmptySearch,
    /// SEARCH found no catalog title containing the query.
    NoSearchHits,
    /// CONFERENCE posted notice id `0x14`; its copy is not decoded.
    Conference,
    /// MESSENGER reported no server connection (VA `0x647dc0`).
    MessengerUnavailable,
    /// MESSENGER reported that info is loading (VA `0x647e08`).
    MessengerLoading,
    /// Row buy at the exe's ten-entry bag cap (VA `0x64a5f0`).
    CartFull,
    /// Row buy repeated a song already in the bag (VA `0x6486a4`).
    DuplicateCartItem,
    /// BUYITEM/GIFTITEM O2CASH shortfall (VA `0x648B38`).
    InsufficientCash,
    /// BUYITEM/GIFTITEM gem shortfall (VA `0x64A66C`).
    InsufficientGem,
}

impl MusicShopNotice {
    /// Pinned CP949 notice text (own-words transcription).
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::FiveSongCap => MSHOP_FIVE_SONG_CAP_NOTICE,
            Self::DeleteFiles => MSHOP_MUSICDELETE_NOTICE,
            Self::CancelDownload => MSHOP_DOWN_CANCEL_NOTICE,
            Self::EmptySearch => MSHOP_EMPTY_SEARCH_NOTICE,
            Self::NoSearchHits => MSHOP_NO_SEARCH_HITS_NOTICE,
            Self::Conference => "",
            Self::MessengerUnavailable => MSHOP_MESSENGER_UNAVAILABLE_NOTICE,
            Self::MessengerLoading => MSHOP_MESSENGER_LOADING_NOTICE,
            Self::CartFull => MSHOP_CART_FULL_NOTICE,
            Self::DuplicateCartItem => MSHOP_DUPLICATE_ITEM_NOTICE,
            Self::InsufficientCash => MSHOP_CASH_SHORTFALL_NOTICE,
            Self::InsufficientGem => MSHOP_GEM_SHORTFALL_NOTICE,
        }
    }

    /// Exe notice id when the press posts one by id rather than by
    /// text. Only CONFERENCE's `0x14` is pinned; no id is invented for
    /// the text-bearing notices (#829).
    #[must_use]
    pub const fn notice_type(self) -> Option<u8> {
        match self {
            Self::Conference => Some(MSHOP_CONFERENCE_NOTICE_ID),
            _ => None,
        }
    }
}

/// First owned-row hit area (`IDC_BUTTON_MY_EX1`); twelve run
/// contiguously through `+0x0B` (block walk + staged dump).
pub const MSHOP_OWNED_FIRST_CODE: u32 = 0x1A01_9047;
/// Row-local owned TITLE cell (`IDC_TEXT_MMY_TITLE`, `(34,0,169,11)`).
pub const MSHOP_OWNED_TITLE_TEXT_CODE: u32 = 0x1A40_0055;
/// Row-local owned TIME/status cell (`IDC_TEXT_MMY_TIME`,
/// `(209,0,96,11)`). The 7.55 entry frame centers its copy in the
/// cell (v3 exe pair, row ink x 665..703 in cell 637..733).
pub const MSHOP_OWNED_TIME_TEXT_CODE: u32 = 0x1A40_0056;
/// Row-local owned COLOR tag (`IDC_BUTTON_MY_EX`, `MShop_MMY_Color.ojs`,
/// staged clone rect `(443,93,17,11)` per row). The body stores five
/// 17x11 faces in tier order GOLD/BLACK/BLUE/RED/SILVER: pixel-compared
/// against the exe entry frame (`~/scratch/references-o2jam/musicshop/
/// exe.png`), frame 0/2/4 match the gold/blue/silver rows with zero
/// differing pixels, so the face index is the song's table-5 tier slot
/// (`category - 1`, `ojn_wheel_slot`).
pub const MSHOP_OWNED_COLOR_CODE: u32 = 0x1A50_0054;
/// Sprite body behind [`MSHOP_OWNED_COLOR_CODE`].
pub const MSHOP_OWNED_COLOR_SPRITE: &str = "MShop_MMY_Color.ojs";
/// Colour-tag face for one owned row: the row's staged tier slot when
/// this placement is the COLOR clone, else `None` (the painter keeps
/// its stored-frame rule). An unstaged label falls back the same way.
#[must_use]
pub fn music_shop_owned_color_frame(code: u32, label_slot: Option<usize>) -> Option<usize> {
    if code != MSHOP_OWNED_COLOR_CODE {
        return None;
    }
    label_slot
}
/// Owner of a service-ended catalog song in the right panel
/// (v3 exe frame, `4f6d9a2f…`; rows without a free flag ink this
/// exact CP949 copy in the TIME cell). The wire field behind it is
/// OPEN; the pixels and the staged control are pinned.
pub const MSHOP_OWNED_SERVICE_ENDED_OWNER: &str = "서버스 종료자";
/// Free owner copy for the two rows marked `Free` in the same frame.
pub const MSHOP_OWNED_FREE_OWNER: &str = "Free";
/// Songs in the entry right panel, top to bottom. Read from the v3
/// exe frame `4f6d9a2f…` (row titles BMP[3M] … the Platinum
/// Waves[3M]) and joined back to the 7.55 `OJNList.dat` ids. The
/// server word that selects this order stays OPEN; the pixel order
/// and the staged row rects do not.
pub const MSHOP_ENTRY_BOARD_SONG_IDS: [u32; 12] =
    [887, 886, 885, 884, 879, 836, 809, 806, 880, 869, 837, 832];
/// Entry rows whose TIME cell reads `Free` in the same frame.
pub const MSHOP_ENTRY_FREE_SONG_IDS: [u32; 2] = [836, 832];
/// Visible owned rows (twelve `MY_EX` hit areas).
pub const MSHOP_OWNED_ROWS: usize = 12;
/// First cart-row hit area (`IDC_BUTTON_MSHOP_CART_EX1`); five run
/// contiguously through `+4` (block walk + staged dump).
pub const MSHOP_CART_TOGGLE_FIRST_CODE: u32 = 0x1A01_B060;
/// Visible cart rows per page (five staged music-cart `CART_EX`
/// hit areas).
pub const MSHOP_CART_ROWS: usize = 5;
/// Cart-row TEXT templates (row-local, tiled over the staged music
/// `CART_EX` slots): position, song title, price (price stays blank
/// — no price source, same OPEN as the list cells).
pub const MSHOP_CART_NUM_CODE: u32 = 0x1A40_0065;
pub const MSHOP_CART_ITEMNAME_CODE: u32 = 0x1A40_0067;
pub const MSHOP_CART_PRICE_CODE: u32 = 0x1A40_0068;
/// Cart page-number IMAGEs (staged absolute): current tens/ones
/// plus total tens/ones.
pub const MSHOP_CART_PAGE_CUR_TENS_CODE: u32 = 0x1A50_006A;
pub const MSHOP_CART_PAGE_CUR_ONES_CODE: u32 = 0x1A50_006B;
pub const MSHOP_CART_PAGE_TOT_TENS_CODE: u32 = 0x1A50_006C;
pub const MSHOP_CART_PAGE_TOT_ONES_CODE: u32 = 0x1A50_006D;
/// Cart buy (`IDC_BUTTON_MSHOP_BUYITEM`): one empty 5015 after the
/// web-busy, bag-count, cash and gem gates (P2 pin, VA `0x4c8505` /
/// file `0xc8505`); no 5010 is queued on this press.
pub const MSHOP_CART_BUY_CODE: u32 = 0x1A20_005D;
/// Shop-list page-number IMAGEs (staged absolute,
/// `MShop_PageNumber.ojs`): current tens/ones plus total tens/ones
/// (current/total pairing ASSUMED — same named next step).
pub const MSHOP_PAGE_CUR_TENS_CODE: u32 = 0x1A50_0025;
/// First of the four owned-list page-number images (`0x1A500029..2C`).
pub const MSHOP_OWNED_PAGE_CUR_TENS_CODE: u32 = 0x1A50_0029;
/// The exe's pager counts twelve songs per page (562 catalog rows →
/// 47 pages in the v3 pair), even though the left board shows five
/// row slots at a time (#814).
pub const MSHOP_PAGER_SONGS_PER_PAGE: usize = 12;
pub const MSHOP_PAGE_CUR_ONES_CODE: u32 = 0x1A50_0026;
pub const MSHOP_PAGE_TOT_TENS_CODE: u32 = 0x1A50_0027;
pub const MSHOP_PAGE_TOT_ONES_CODE: u32 = 0x1A50_0028;
/// Catalog pager digits hidden on the NEW entry face. The baked
/// `State_MShop.ojs` separator stays visible; the v4 paired frame
/// shows no digit bodies until a color filter opens the catalog.
pub const MSHOP_ENTRY_PAGER_DIGIT_CODES: [u32; 4] = [
    MSHOP_PAGE_CUR_TENS_CODE,
    MSHOP_PAGE_CUR_ONES_CODE,
    MSHOP_PAGE_TOT_TENS_CODE,
    MSHOP_PAGE_TOT_ONES_CODE,
];
/// Row TEXT templates in cell order (title, bought flag, artist,
/// editor, genre, tempo).
pub const MSHOP_ROW_TEXT_CODES: [u32; 6] = [
    MSHOP_TITLE_CODE,
    MSHOP_ISBUY_CODE,
    MSHOP_ARTIST_CODE,
    MSHOP_EDITOR_CODE,
    MSHOP_GENRE_CODE,
    MSHOP_BPM_CODE,
];

/// One song-shop row: the catalog song plus its fetched 4031 flags
/// (owned copies so the board outlives the parse borrow).
#[derive(Debug, Clone, PartialEq)]
pub struct MusicShopRow {
    /// Catalog song.
    pub song: LankingSong,
    /// `FreeMusic` server option: every song plays free.
    pub free: bool,
    /// Server catalog carries this song id (chart data present).
    pub listed: bool,
    /// Gem price from `OJNList.dat` table 3 (`param_b`); unknown
    /// words stay `None` and ink no cell.
    pub gem_price: Option<u32>,
    /// Won price from `OJNList.dat` table 3 (`param_a`); unknown
    /// words stay `None` and ink no cell.
    pub won_price: Option<u32>,
    /// Local `o2ma<id>.ojn` chart presence (bit `0x8`, §1). The
    /// server's 4031 row only annotates ownership; this bit names
    /// what this client can actually play.
    pub installed: bool,
}

/// One catalog price pair (`OJNList.dat` table 3, data-verified).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MusicShopPrice {
    /// Gem price (`param_b` on the song's table-3 row).
    pub gem: u32,
    /// Won price (`param_a` on the song's table-3 row).
    pub won: u32,
}

/// Song-shop rows in catalog order with live flags; a missing
/// answer clears both flags without dropping rows. Songs absent
/// from the staged table-3 prices keep both price cells blank.
#[must_use]
pub fn music_shop_rows(
    songs: &[LankingSong],
    answer: Option<&MusicListAnswer>,
    prices: &HashMap<u32, MusicShopPrice>,
    installed: Option<&InstalledMusic>,
) -> Vec<MusicShopRow> {
    songs
        .iter()
        .cloned()
        .map(|song| {
            let (free, listed) = shop_flags_for(song.song_id, answer);
            let price = prices.get(&song.song_id).copied();
            let installed = song_installed(song.song_id, installed);
            MusicShopRow {
                song,
                free,
                listed,
                gem_price: price.map(|entry| entry.gem),
                won_price: price.map(|entry| entry.won),
                installed,
            }
        })
        .collect()
}

/// Bought-flag cell text: the fetched flags in words (`FREE` when
/// the server frees every song, `OWNED` when the server lists the
/// song, else blank — the price cells that would name the cost stay
/// OPEN). Format ours-by-design, values DATA.
#[must_use]
pub fn music_shop_buy_caption(row: &MusicShopRow) -> String {
    if row.free {
        return "FREE".to_owned();
    }
    if row.listed {
        return "OWNED".to_owned();
    }
    String::new()
}

/// One song-shop click the exe codes name: row picks, per-row buys,
/// sorts, the shop-list pager, the cart buy and the preview-plate
/// clear. The TOP100 board arm records its pressed control but
/// carries no ranking data. All other chrome (MYALL pager, search,
/// cart rows, gift, download) lands nowhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicShopAction {
    /// Song-row `MS_EX` hit area picked (0-based on the page).
    SelectRow(usize),
    /// Per-row buy button: slot on the page, gem (`true`) or won.
    BuyRow { slot: usize, gem: bool },
    /// A sort button answered.
    Sort(LankingSort),
    /// A color filter answered; it resets the browsing page and
    /// stages one of the four box-line frames (#813).
    Genre(MusicShopGenreFilter),
    /// An owned-list header sorted the owned rows and cleared their
    /// marks (#816).
    OwnedSort(OwnedSort),
    /// A TOP100 board-chrome control was pressed. Carries the staged
    /// control code (`0x1A20007D..0x84`); the exe press frame pins no
    /// ranking board, so this records a client-only press marker and
    /// never stages standings or queues a wire request (#408).
    Top100Chrome { code: u32 },
    /// Shop-list pager stepped back.
    MsPrev,
    /// Shop-list pager stepped forward.
    MsNext,
    /// Owned-list pager stepped back.
    MyPrev,
    /// Owned-list pager stepped forward.
    MyNext,
    /// One of the two owned face tabs was pressed.
    Face(MusicShopFace),
    /// Owned `MY_EX` row picked (0-based on the owned list).
    OwnedRow(usize),
    /// SELECTALL toggled the owned marks.
    SelectAll,
    /// MUSICDELETE pressed (confirmation, then the marked-row clear).
    MusicDelete,
    /// DOWN_START pressed: queue the marked owned songs.
    DownStart,
    /// DOWN_CANCEL pressed: confirm, then drop the active queue.
    DownCancel,
    /// SEARCH pressed with the current edit text.
    Search,
    /// CASHFILLUP pressed; the web helper has no local path.
    CashFillup,
    /// CONFERENCE pressed (notice id `0x14`, copy OPEN).
    Conference,
    /// MESSENGER pressed (one of two pinned notice strings).
    Messenger,
    /// One music-cart row removed (0-based on the cart page).
    CartRemove(usize),
    /// Cart `BUYITEM` commits the cart.
    CartBuy,
    /// Preview plate `0x1A200003` cleared its staged art and row mark.
    ClearPreview,
    /// Cart `GIFTITEM` (`0x1A200073`) runs the shared payment ladder
    /// with mode 2; neither payment arm queues 5010 (#834, P2 pin).
    CartGift,
    /// Cart-list pager stepped back.
    CartPrev,
    /// Cart-list pager stepped forward.
    CartNext,
    /// EXIT/BACK plate; the caller owns the local side leave.
    BackToLobby,
}

/// Board click under native pixel (`x`, `y`): the staged placement
/// whose parsed `.bnd` rect contains the point and whose exe code
/// names a row, a buy, a sort, the pager, or the cart buy (`None`
/// elsewhere). Row-local buy buttons tile over the staged `MS_EX`
/// slots through the staged slot origins — geometry from parsed
/// rects, never literals.
#[must_use]
pub fn music_shop_action_at(
    placements: &[ScenePlacement],
    x: i32,
    y: i32,
) -> Option<MusicShopAction> {
    if let Some(buy) = music_shop_buy_slot(placements, x, y) {
        return Some(buy);
    }
    placements.iter().find_map(|placed| {
        if !super::paint::rect_hit(&placed.rect, x, y) {
            return None;
        }
        music_shop_action_for_code(placed.code)
    })
}

/// Action behind one hit control code (`None` for the row-local buy
/// buttons — their slots resolve through the staged `MS_EX` slots
/// in [`music_shop_buy_slot`] — and for every unnamed control).
fn music_shop_action_for_code(code: u32) -> Option<MusicShopAction> {
    if let Some(genre) = MusicShopGenreFilter::from_code(code) {
        return Some(MusicShopAction::Genre(genre));
    }
    if let Some(sort) = OwnedSort::from_code(code) {
        return Some(MusicShopAction::OwnedSort(sort));
    }
    if let Some(sort) = music_shop_sort_for_code(code) {
        return Some(MusicShopAction::Sort(sort));
    }
    if code == MSHOP_PREVIEW_PLATE_CODE {
        return Some(MusicShopAction::ClearPreview);
    }
    if code == MSHOP_SELECT_ALL_CODE {
        return Some(MusicShopAction::SelectAll);
    }
    if code == MSHOP_MUSICDELETE_CODE {
        return Some(MusicShopAction::MusicDelete);
    }
    if code == MSHOP_DOWN_START_CODE {
        return Some(MusicShopAction::DownStart);
    }
    if code == MSHOP_DOWN_CANCEL_CODE {
        return Some(MusicShopAction::DownCancel);
    }
    if let Some(slot) = music_shop_cart_row(code) {
        return Some(MusicShopAction::CartRemove(slot));
    }
    if (MSHOP_TOP100_CODE..=MSHOP_TOP100_LAST_CODE).contains(&code) {
        return Some(MusicShopAction::Top100Chrome { code });
    }
    match code {
        MSHOP_TAB_DOWN_CODE => Some(MusicShopAction::Face(MusicShopFace::Download)),
        MSHOP_TAB_DELETE_CODE => Some(MusicShopAction::Face(MusicShopFace::Cart)),
        MSHOP_SEARCH_CODE => Some(MusicShopAction::Search),
        MSHOP_CASH_FILLUP_CODE => Some(MusicShopAction::CashFillup),
        MSHOP_CONFERENCE_CODE => Some(MusicShopAction::Conference),
        MSHOP_MESSENGER_CODE => Some(MusicShopAction::Messenger),
        MSHOP_MSALL_LEFT_CODE => Some(MusicShopAction::MsPrev),
        MSHOP_MSALL_RIGHT_CODE => Some(MusicShopAction::MsNext),
        MSHOP_MYALL_LEFT_CODE => Some(MusicShopAction::MyPrev),
        MSHOP_MYALL_RIGHT_CODE => Some(MusicShopAction::MyNext),
        MSHOP_EXIT_CODE => Some(MusicShopAction::BackToLobby),
        MSHOP_CART_BUY_CODE => Some(MusicShopAction::CartBuy),
        MSHOP_GIFT_CODE => Some(MusicShopAction::CartGift),
        MSHOP_CART_LEFT_CODE => Some(MusicShopAction::CartPrev),
        MSHOP_CART_RIGHT_CODE => Some(MusicShopAction::CartNext),
        _ => music_shop_owned_row(code).or_else(|| music_shop_row(code)),
    }
}

/// Sort behind one `MS_*` button code (`None` elsewhere — PRICE
/// stays display-only with no price source).
fn music_shop_sort_for_code(code: u32) -> Option<LankingSort> {
    match code {
        MSHOP_TITLE_SORT_CODE => Some(LankingSort::Title),
        MSHOP_DIFF_SORT_CODE => Some(LankingSort::Diff),
        MSHOP_BPM_SORT_CODE => Some(LankingSort::Bpm),
        _ => None,
    }
}

/// Removal slot behind one `CART_EX` hit-area code (`None` outside five).
fn music_shop_cart_row(code: u32) -> Option<usize> {
    let slot = code.checked_sub(MSHOP_CART_TOGGLE_FIRST_CODE)?;
    let slot = usize::try_from(slot).ok()?;
    (slot < MSHOP_CART_ROWS).then_some(slot)
}

/// Row pick behind one `MY_EX` owned-list code (`None` outside 12).
fn music_shop_owned_row(code: u32) -> Option<MusicShopAction> {
    let slot = code.checked_sub(MSHOP_OWNED_FIRST_CODE)?;
    let slot = usize::try_from(slot).ok()?;
    (slot < MSHOP_OWNED_ROWS).then_some(MusicShopAction::OwnedRow(slot))
}

/// Row pick behind one `MS_EX` hit-area code (`None` outside the five).
fn music_shop_row(code: u32) -> Option<MusicShopAction> {
    let slot = code.checked_sub(MSHOP_EX_FIRST_CODE)?;
    let slot = usize::try_from(slot).ok()?;
    (slot < MSHOP_SONG_ROWS).then_some(MusicShopAction::SelectRow(slot))
}

/// Staged TOP100 board-chrome rects in code order (the eight
/// `State_MShop.bnd` controls `0x1A20007D..0x84`). Empty when the
/// board arm is unstaged — no fallback literals (ADR-0003).
#[must_use]
pub fn music_shop_top100_rects(placements: &[ScenePlacement]) -> Vec<Rect> {
    let mut rects: Vec<(u32, Rect)> = placements
        .iter()
        .filter(|placed| (MSHOP_TOP100_CODE..=MSHOP_TOP100_LAST_CODE).contains(&placed.code))
        .map(|placed| (placed.code, placed.rect))
        .collect();
    rects.sort_by_key(|(code, _)| *code);
    rects.into_iter().map(|(_, rect)| rect).collect()
}

/// First/last of the seven download caption texts (`0x1A40001B..21`)
/// and the one extra shifted control (`0x1A400071`).
pub const MSHOP_DOWN_CAPTION_FIRST_CODE: u32 = 0x1A40_001B;
pub const MSHOP_DOWN_CAPTION_LAST_CODE: u32 = 0x1A40_0021;
pub const MSHOP_EXTRA_CAPTION_CODE: u32 = 0x1A40_0071;

/// Staged rect with the exe's per-control placement offsets
/// (`FUN_004c72a0`, evidence
/// `ev_5f3fca6dbfdacd694bb430ed098c54fd03447398cc676c5987a0c050139f889b`).
/// All seven captions get y+2 first; the first two are then
/// rewritten to y−1 and the last to y−2. The extra control shifts
/// x−2/y+1/w+2. Other rects keep their parsed geometry.
#[must_use]
pub fn music_shop_caption_rect(placements: &[ScenePlacement], code: u32) -> Option<Rect> {
    let mut rect = placements.iter().find(|placed| placed.code == code)?.rect;
    if (MSHOP_DOWN_CAPTION_FIRST_CODE..=MSHOP_DOWN_CAPTION_LAST_CODE).contains(&code) {
        rect.y = rect.y.saturating_add(2);
        if code <= MSHOP_DOWN_CAPTION_FIRST_CODE + 1 {
            rect.y = rect.y.saturating_sub(3);
        } else if code == MSHOP_DOWN_CAPTION_LAST_CODE {
            rect.y = rect.y.saturating_sub(4);
        }
    } else if code == MSHOP_EXTRA_CAPTION_CODE {
        rect.x = rect.x.saturating_sub(2);
        rect.y = rect.y.saturating_add(1);
        rect.w = rect.w.saturating_add(2);
    }
    Some(rect)
}

/// Staged song-row hit areas in top-to-bottom order (the five
/// `MS_EX` rects tiling the song box).
#[must_use]
pub fn music_shop_slots(placements: &[ScenePlacement]) -> Vec<Rect> {
    let mut slots: Vec<Rect> = placements
        .iter()
        .filter(|placed| {
            placed
                .code
                .checked_sub(MSHOP_EX_FIRST_CODE)
                .is_some_and(|slot| (slot as usize) < MSHOP_SONG_ROWS)
        })
        .map(|placed| placed.rect)
        .collect();
    slots.sort_by(|a, b| a.y.cmp(&b.y).then(a.x.cmp(&b.x)));
    slots
}

/// Song-shop cell rect on the canvas: the row-local template rides
/// the staged slot origin (the `MMS` templates stage row-local —
/// `MMS_BACK` at (0,0) — unlike the lanking templates, which stage
/// at row-zero absolute and shift base-relative).
#[must_use]
pub fn music_shop_tiled_rect(template: Rect, slot: &Rect) -> Rect {
    Rect {
        x: template.x + slot.x,
        y: template.y + slot.y,
        w: template.w,
        h: template.h,
    }
}

/// Per-row buy behind the tiled row-local buy buttons: the staged
/// template shifted by the staged slot origin — the same tiling the
/// painter uses (`None` when the template or the slots are unstaged,
/// or outside every slot).
fn music_shop_buy_slot(placements: &[ScenePlacement], x: i32, y: i32) -> Option<MusicShopAction> {
    let slots = music_shop_slots(placements);
    if slots.is_empty() {
        return None;
    }
    for (slot, area) in slots.iter().enumerate() {
        for (code, gem) in [(MSHOP_GEM_BUY_CODE, true), (MSHOP_WON_BUY_CODE, false)] {
            let Some(template) = placements.iter().find(|placed| placed.code == code) else {
                continue;
            };
            let rect = music_shop_tiled_rect(template.rect, area);
            if super::paint::rect_hit(&rect, x, y) {
                return Some(MusicShopAction::BuyRow { slot, gem });
            }
        }
    }
    None
}

/// Shop-list page-number rects: current-page tens+ones union, then
/// total tens+ones union (`None` when any digit slot is unstaged).
#[must_use]
pub fn music_shop_page_rects(placements: &[ScenePlacement]) -> Option<(Rect, Rect)> {
    let digit = |code| {
        placements
            .iter()
            .find(|placed| placed.code == code)
            .map(|placed| placed.rect)
    };
    let (cur_tens, cur_ones, tot_tens, tot_ones) = (
        digit(MSHOP_PAGE_CUR_TENS_CODE)?,
        digit(MSHOP_PAGE_CUR_ONES_CODE)?,
        digit(MSHOP_PAGE_TOT_TENS_CODE)?,
        digit(MSHOP_PAGE_TOT_ONES_CODE)?,
    );
    Some((
        rect_union(cur_tens, cur_ones),
        rect_union(tot_tens, tot_ones),
    ))
}

/// Digit frame shown by one staged `MShop_PageNumber.ojs` image
/// control. The body stores ten frames `0..9` and the exe selects one
/// per control; stacking all ten would show the last digit on every
/// pager (v3 pair: 9/9/9/9 instead of 01/47).
#[must_use]
pub fn music_shop_page_digit(code: u32, page: usize, pages: usize) -> Option<usize> {
    let current = page.saturating_add(1);
    let first = [
        MSHOP_PAGE_CUR_TENS_CODE,
        MSHOP_OWNED_PAGE_CUR_TENS_CODE,
        MSHOP_CART_PAGE_CUR_TENS_CODE,
    ]
    .into_iter()
    .find(|first| code >= *first && code <= *first + 3)?;
    let slot = code - first;
    let value = if slot < 2 { current } else { pages };
    let digit = if slot.is_multiple_of(2) {
        value / 10
    } else {
        value % 10
    };
    Some(digit.min(9))
}

/// Staged owned-row hit areas in code order (the twelve `MY_EX`
/// rects, top to bottom). Empty when the block is unstaged.
#[must_use]
pub fn music_shop_owned_slots(placements: &[ScenePlacement]) -> Vec<Rect> {
    let mut slots: Vec<(u32, Rect)> = placements
        .iter()
        .filter(|placed| {
            placed
                .code
                .checked_sub(MSHOP_OWNED_FIRST_CODE)
                .is_some_and(|slot| (slot as usize) < MSHOP_OWNED_ROWS)
        })
        .map(|placed| (placed.code, placed.rect))
        .collect();
    slots.sort_by_key(|(code, _)| *code);
    slots.into_iter().map(|(_, rect)| rect).collect()
}

/// Staged music-cart row hit areas in top-to-bottom order (the five
/// music-cart `CART_EX` rects).
#[must_use]
pub fn music_shop_cart_slots(placements: &[ScenePlacement]) -> Vec<Rect> {
    let mut slots: Vec<Rect> = placements
        .iter()
        .filter(|placed| {
            placed
                .code
                .checked_sub(MSHOP_CART_TOGGLE_FIRST_CODE)
                .is_some_and(|slot| (slot as usize) < MSHOP_CART_ROWS)
        })
        .map(|placed| placed.rect)
        .collect();
    slots.sort_by(|a, b| a.y.cmp(&b.y).then(a.x.cmp(&b.x)));
    slots
}

/// Music-cart page-number rects: current-page tens+ones union, then
/// total tens+ones union (`None` when any digit slot is unstaged).
#[must_use]
pub fn music_shop_cart_page_rects(placements: &[ScenePlacement]) -> Option<(Rect, Rect)> {
    let digit = |code| {
        placements
            .iter()
            .find(|placed| placed.code == code)
            .map(|placed| placed.rect)
    };
    let (cur_tens, cur_ones, tot_tens, tot_ones) = (
        digit(MSHOP_CART_PAGE_CUR_TENS_CODE)?,
        digit(MSHOP_CART_PAGE_CUR_ONES_CODE)?,
        digit(MSHOP_CART_PAGE_TOT_TENS_CODE)?,
        digit(MSHOP_CART_PAGE_TOT_ONES_CODE)?,
    );
    Some((
        rect_union(cur_tens, cur_ones),
        rect_union(tot_tens, tot_ones),
    ))
}

/// One music-shop song (`OJNList.dat`): id, title, artist, genre, tempo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MusicShopSong<'a> {
    /// Song id (matches the `o2ma###` file number).
    pub song_id: u32,
    /// Song title.
    pub title: &'a str,
    /// Song artist.
    pub artist: &'a str,
    /// Category id (`u32` at +16; raw value, semantics TBD).
    pub genre: u32,
    /// Tempo in BPM.
    pub bpm: f32,
}

/// Music-shop songs in file order, dead slots filtered out
/// ([`OjnListEntry::is_song`]); empty without catalog data.
#[must_use]
pub fn music_shop_songs<'a>(entries: &'a [OjnListEntry<'a>]) -> Vec<MusicShopSong<'a>> {
    entries
        .iter()
        .filter(|entry| entry.is_song())
        .map(|entry| MusicShopSong {
            song_id: entry.song_id,
            title: &entry.title,
            artist: &entry.artist,
            genre: entry.genre,
            bpm: entry.bpm,
        })
        .collect()
}

/// One music-shop row with live shop flags (`GetMusicList` 4031
/// answer): catalog identity from `OJNList.dat`, availability from
/// the server. No flag invents a song: empty catalog stays empty.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MusicShopListing<'a> {
    /// Catalog song.
    pub song: MusicShopSong<'a>,
    /// `FreeMusic` server option: every song plays free.
    pub free: bool,
    /// Server catalog carries this song id (chart data present).
    pub listed: bool,
}

/// Music-shop rows in catalog order with live flags; a missing
/// answer clears both flags without dropping rows.
#[must_use]
pub fn music_shop_listings<'a>(
    entries: &'a [OjnListEntry<'a>],
    answer: Option<&MusicListAnswer>,
) -> Vec<MusicShopListing<'a>> {
    music_shop_songs(entries)
        .into_iter()
        .map(|song| listing_for_song(song, answer))
        .collect()
}

/// Attach live flags to one catalog song.
fn listing_for_song<'a>(
    song: MusicShopSong<'a>,
    answer: Option<&MusicListAnswer>,
) -> MusicShopListing<'a> {
    let (free, listed) = shop_flags_for(song.song_id, answer);
    MusicShopListing { song, free, listed }
}

/// Read the global free flag plus per-song server presence
/// (`None` answer: no flags, rows still paint).
fn shop_flags_for(song_id: u32, answer: Option<&MusicListAnswer>) -> (bool, bool) {
    match answer {
        None => (false, false),
        Some(answer) => (answer.free_music, lists_song(answer, song_id)),
    }
}

/// Whether the server catalog carries this song id.
fn lists_song(answer: &MusicListAnswer, song_id: u32) -> bool {
    let Ok(wanted) = u16::try_from(song_id) else {
        return false;
    };
    answer.entries.iter().any(|entry| entry.id == wanted)
}

/// Song-select dialog block (`CDSelectMusic`, decl `0x7A`, 134 entries).
/// Spelling keeps the in-archive `DAILOG_` typo verbatim.
pub const SELECT_MUSIC_DIALOG_BLOCK: &str = "DAILOG_SELECTMUSIC";
/// Song-select dialog layout (133 rects).
pub const SELECT_MUSIC_BIND_FILE: &str = "Dialog_SelectMusic.bnd";

/// Sprite bodies the song-select dialog names, in block order.
/// Unknown blocks yield no names; the waiting panel then paints
/// its rows without dialog art.
#[must_use]
pub fn select_music_sprite_names(list: &ControlList) -> Vec<String> {
    block_sprite_names(list, SELECT_MUSIC_DIALOG_BLOCK)
}

// --- Song-select dialog data (`reference-musicselect-4x3.png`) ---
//
// The dialog's chrome, its filter buttons, the table header, the INDEX
// letters and the OK pill are all bound OPI sprites that carry their
// own labels (`SelectMusic_Btn_Step1_all.ojs` names its 전체); the art
// paints through [`super::paint::SceneArt::paint_overlay`]. Only live
// content inks here, at slots the `.bnd`/`SET` templates place
// ([`super::select_paint`]). The former reference-measured caption
// anchors were retired with the scrim plates they drew on (ticket
// #272, `docs/geometry-audit.md`).

/// Difficulty-slot letters for the search-result icon column:
/// `Ex`/`Nx`/`Hx` map to `E`/`N`/`H` (the Easy/Normal/Hard order the
/// life-bar deltas already use). The letters themselves are baked into
/// the row's note icon (`SelectMusic_Diff.ojs` frames); the frame the
/// exe selects per chart stays OPEN.
pub const SELECT_DIFFICULTY_LETTERS: [&str; OJN_LEVEL_COUNT] = ["E", "N", "H"];

/// Genre captions, top to bottom: the pointer table at `0x6455bc`
/// (`전체`, `발라드`, `락`, `댄스`, `힙합/R&B`, `재즈/펑크`, `클래식`,
/// `기타`; fresh REA `ev_282cae2f7a98d7f3f14387907ec94de4a3b9449665d9a308ea1bd45a2b16e85a`).
pub const SELECT_GENRE_FILTERS: [&str; 8] = [
    "전체",
    "발라드",
    "락",
    "댄스",
    "힙합/R&B",
    "재즈/펑크",
    "클래식",
    "기타",
];

// --- Song-dialog filters (ticket #273, `docs/select-filters.md`) ---
//
// The dialog carries three filter columns of bound OPI buttons. Each
// column is a radio group: a click stores the button's value (code
// minus the family base) in a dialog state word, then reruns the
// filter chain master list -> level -> label -> genre, so the table
// narrows at once. The rules below are the chain's own predicates
// (AngelO2Jam.exe 7.55, sha256 `83a04541…`; static pins, offsets in
// `docs/select-filters.md`).

/// Level-band buttons (left column, `IDC_BUTTON_DSMUSIC_STEP1_*`,
/// codes `0x2720101C..0x27201020`, top to bottom).
///
/// Band `n` keeps the rows whose chart level (select-entry `+0x212`,
/// the level of that row's difficulty) passes the exe's compare:
/// `1 <= level < 8`, `8 <= level < 19`, `19 <= level < 27`, then
/// `level >= 27` (5-arm jump table VA `0x447038`, file `0x47038`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectLevelBand {
    /// `IDC_BUTTON_DSMUSIC_STEP1_ALL` — every level.
    #[default]
    All,
    /// `IDC_BUTTON_DSMUSIC_STEP1_EASY` — levels 1..=7.
    Easy,
    /// `IDC_BUTTON_DSMUSIC_STEP1_INTERMEDIATE` — levels 8..=18.
    Intermediate,
    /// `IDC_BUTTON_DSMUSIC_STEP1_HIGH` — levels 19..=26.
    High,
    /// `IDC_BUTTON_DSMUSIC_STEP1_HIGHEST` — levels 27 and up.
    Highest,
}

impl SelectLevelBand {
    /// Whether a chart level falls in this band.
    #[must_use]
    pub fn keeps(self, level: u16) -> bool {
        match self {
            Self::All => true,
            Self::Easy => (1..8).contains(&level),
            Self::Intermediate => (8..19).contains(&level),
            Self::High => (19..27).contains(&level),
            Self::Highest => level >= 27,
        }
    }
}

/// Label-bucket buttons (middle column, `IDC_BUTTON_DSMUSIC_STEP2_*`,
/// codes `0x2720B021..0x2720B026`, top to bottom).
///
/// Button `n` keeps the rows whose bucket (select-entry `+0x4`, the
/// `OJNList.dat` table-5 category copied from `song+0x194`) equals
/// `n`: GOLD 1, BLACK 2, BLUE 3, RED 4, SILVER 5 (6-arm jump table VA
/// `0x447718`, file `0x47718`). The banner row that names these
/// buttons is off by one against them — observed exe behavior kept
/// OPEN (`o2jam_file::ojn_step2_banner_entry`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectLabelFilter {
    /// `IDC_BUTTON_DSMUSIC_STEP2_ALL` — every bucket.
    #[default]
    All,
    /// `IDC_BUTTON_DSMUSIC_STEP2_GOLD` — bucket 1.
    Gold,
    /// `IDC_BUTTON_DSMUSIC_STEP2_BLACK` — bucket 2.
    Black,
    /// `IDC_BUTTON_DSMUSIC_STEP2_BLUE` — bucket 3.
    Blue,
    /// `IDC_BUTTON_DSMUSIC_STEP2_RED` — bucket 4.
    Red,
    /// `IDC_BUTTON_DSMUSIC_STEP2_SILVER` — bucket 5.
    Silver,
}

impl SelectLabelFilter {
    /// Table-5 bucket this button keeps (`None` for the ALL button).
    fn bucket(self) -> Option<u16> {
        match self {
            Self::All => None,
            Self::Gold => Some(1),
            Self::Black => Some(2),
            Self::Blue => Some(3),
            Self::Red => Some(4),
            Self::Silver => Some(5),
        }
    }

    /// Whether a song's bucket survives this button. A song without a
    /// bucket stores 0, which no button keeps (the exe compares the
    /// entry word against `n` in 1..=5).
    fn keeps(self, label: Option<u16>) -> bool {
        self.bucket().is_none_or(|bucket| label == Some(bucket))
    }
}

/// Genre buttons (right column, `IDC_BUTTON_DSMUSIC_STEP3_*`, codes
/// `0x2720B027..0x2720B02E`, top to bottom).
///
/// Each button keeps a pinned genre-id set (select-entry `+0x214`, the
/// catalog's genre word low half; 8-arm jump table VA `0x447e50`, file
/// `0x47e50`). Dance takes 2/3/9 and ETC takes 10 because the shipped
/// catalog uses those ids.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectGenreFilter {
    /// `IDC_BUTTON_DSMUSIC_STEP3_ALL` — every genre.
    #[default]
    All,
    /// `IDC_BUTTON_DSMUSIC_STEP3_BALLAD` — genre 0.
    Ballad,
    /// `IDC_BUTTON_DSMUSIC_STEP3_ROCK` — genre 1.
    Rock,
    /// `IDC_BUTTON_DSMUSIC_STEP3_DANCE` — genres 2, 3 and 9.
    Dance,
    /// `IDC_BUTTON_DSMUSIC_STEP3_HIPHOP_SOUL` — genres 4 and 5.
    HipHopSoul,
    /// `IDC_BUTTON_DSMUSIC_STEP3_JAZZ_FUNK` — genres 6 and 7.
    JazzFunk,
    /// `IDC_BUTTON_DSMUSIC_STEP3_CLASSIC` — genre 8.
    Classic,
    /// `IDC_BUTTON_DSMUSIC_STEP3_ETC` — genre 10.
    Etc,
}

impl SelectGenreFilter {
    /// Whether a song's genre id survives this button.
    #[must_use]
    pub fn keeps(self, genre: u16) -> bool {
        match self {
            Self::All => true,
            Self::Ballad => genre == 0,
            Self::Rock => genre == 1,
            Self::Dance => matches!(genre, 2 | 3 | 9),
            Self::HipHopSoul => matches!(genre, 4 | 5),
            Self::JazzFunk => matches!(genre, 6 | 7),
            Self::Classic => genre == 8,
            Self::Etc => genre == 10,
        }
    }
}

/// One clicked filter button, with the choice it stores.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectFilterChoice {
    /// A level-band button.
    Level(SelectLevelBand),
    /// A label-bucket button.
    Label(SelectLabelFilter),
    /// A genre button.
    Genre(SelectGenreFilter),
}

/// Live filter states of the song dialog, one per column.
///
/// The exe keeps three dialog state words (level `+0x6BC`, label
/// `+0x6C0`, genre `+0x6C4`) and chains them: level picks from the
/// master list, label from the level result, genre from the label
/// result — a logical AND in that order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SelectMusicFilter {
    /// Level-band column choice.
    pub level: SelectLevelBand,
    /// Label-bucket column choice.
    pub label: SelectLabelFilter,
    /// Genre column choice.
    pub genre: SelectGenreFilter,
}

impl SelectMusicFilter {
    /// No filter chosen: the dialog's opening state (the exe ctor's
    /// sentinels 5/6/8, VAs `0x43d324`/`0x43d331`/`0x43d33e`, which no
    /// button reaches).
    pub const ALL: Self = Self {
        level: SelectLevelBand::All,
        label: SelectLabelFilter::All,
        genre: SelectGenreFilter::All,
    };

    /// Store one clicked button, applying the exe's cascade rule: a
    /// click clears the filters chained *after* it, because the chain
    /// reruns from the clicked column with the later states reset to
    /// ALL (level click: store VA `0x446d08`..`0x446d14`; label click:
    /// VA `0x4473d3`..`0x4473df`). Filters are therefore combined in
    /// click order, level first.
    pub fn choose(&mut self, choice: SelectFilterChoice) {
        match choice {
            SelectFilterChoice::Level(band) => {
                self.level = band;
                self.label = SelectLabelFilter::All;
                self.genre = SelectGenreFilter::All;
            }
            SelectFilterChoice::Label(label) => {
                self.label = label;
                self.genre = SelectGenreFilter::All;
            }
            SelectFilterChoice::Genre(genre) => self.genre = genre,
        }
    }

    /// Whether one chart row survives all three columns.
    #[must_use]
    pub fn keeps(self, song: &SelectMusicSong, slot: usize) -> bool {
        self.level.keeps(song.chart_level(slot))
            && self.label.keeps(song.label)
            && self.genre.keeps(song.genre)
    }
}

/// Staged catalog song: the identity fields the search table names,
/// the filter inputs (`OJNList.dat` record) and the availability the
/// install scan answers (`docs/music-availability.md` §1); owned copies
/// so the catalog outlives the parse borrow.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectMusicSong {
    /// Song id (matches the `o2ma###` file number).
    pub song_id: u32,
    /// Song title.
    pub title: String,
    /// First three CP949 title bytes, signed as the exe's row reads them
    /// (`row+8..+0xa`; `FUN_0043c720` compares three `MOVSX` bytes before
    /// the difficulty word).
    pub title_prefix: [i8; 3],
    /// Song artist.
    pub artist: String,
    /// First three CP949 artist bytes, signed as `row+0x10c..+0x10e`
    /// (`FUN_0043c930` uses the same three-byte compare).
    pub artist_prefix: [i8; 3],
    /// Per-difficulty chart levels (`entry+0x212` input): the record's
    /// `level_flags` low half (Easy), high half (Normal), then
    /// `stable_minor` low half (Hard). The exe indexes exactly these
    /// three words by the chosen difficulty (VA `0x444268`/`0x44426e`,
    /// ev `b5c3094a…`).
    pub levels: [u16; OJN_LEVEL_COUNT],
    /// Chart genre id (`entry+0x214`): the catalog record's genre word
    /// low half (0..10 on the 7.55 file).
    pub genre: u16,
    /// Song-wheel label bucket (`entry+0x4`): the `OJNList.dat`
    /// table-5 category 1..=5, `None` while no bucket is staged.
    pub label: Option<u16>,
    /// Per-difficulty chart presence (song table `entry+0x15c` bits
    /// 0-2, §1). A song whose `o2ma<id>.ojn` is missing carries no
    /// chart bit at all.
    pub charts: ChartMask,
    /// Whether the song's chart file is on disk. `false` is the exe's
    /// "not downloaded" state: the row paints the notice and refuses
    /// the pick (§3).
    pub installed: bool,
    /// Lane count the catalog names for this song (`3`/`5`/`7`), the
    /// in-exe catalog byte at record `+0x1b0` read by the auto-pick
    /// arm (`FUN_004b42d0`, file `0xb42d0`). `0` means the local catalog
    /// has no lane source staged, so the row stays eligible for any
    /// room key mode instead of claiming an exe lane value.
    pub lanes: u8,
    /// Rank bytes the result grade chooser files for each difficulty
    /// (exe rank table, six bytes per song: `u16` id plus one rank byte
    /// per chart; `FUN_004c4dd0`, ev_48eb56fbf8ef10674388b13e0039a60272f84c2f8fb1317a7244a5b2d180e94c).
    /// The row writer reads the byte for the row's slot and stores it as
    /// the `u16` at select row `+0x21c` (`FUN_004441f0`, file `0x441f0`).
    pub ranks: [u8; OJN_LEVEL_COUNT],
    /// Six date bytes from the catalog record `+0x164..+0x169`, copied
    /// to select row `+0x230..+0x235` by the same row builder. The
    /// shipped `OJNList.dat` trailer never stamps them
    /// (`docs/ojnlist-trailer.md`), so they stay zero until staged.
    pub date: [u8; 6],
    /// Group word of the `OJNList.dat` middle table 1 (catalog record
    /// `+0x148`, printed as `record[0x52]` by Ghidra). The `NEW` arm
    /// copies rows whose word is `1` (`FUN_004515a0`, file `0x4515a0`).
    pub is_new: bool,
}

impl SelectMusicSong {
    /// Chart level of one difficulty slot (0 outside the staged
    /// [`OJN_LEVEL_COUNT`] slots, which no row asks for).
    #[must_use]
    pub fn chart_level(&self, slot: usize) -> u16 {
        self.levels.get(slot).copied().unwrap_or(0)
    }

    /// Stage the install scan's answer for this song (`true`: its
    /// `o2ma<id>.ojn` exists). An installed song carries all three
    /// charts — the value the music-list handler stamps for a song the
    /// server lists (§1) and the set a local chart file provides.
    pub fn set_installed(&mut self, installed: bool) {
        self.installed = installed;
        self.charts = if installed {
            ChartMask::ALL
        } else {
            ChartMask::NONE
        };
    }

    /// File one result grade into the rank table seat for a song and
    /// chart (`FUN_004c4dd0`, file `0xc4dd0`, assembly
    /// ev_48eb56fbf8ef10674388b13e0039a60272f84c2f8fb1317a7244a5b2d180e94c):
    /// `rank` is the grade plate 1..=8; `0` names no rank and leaves the
    /// seat alone; a lower or equal frame never overwrites a higher one
    /// (`CMP`/`JNC` before the byte store).
    pub fn set_rank(&mut self, slot: usize, rank: u8) -> bool {
        if rank == 0 {
            return false;
        }
        match self.ranks.get_mut(slot) {
            Some(seat) if *seat < rank => {
                *seat = rank;
                true
            }
            _ => false,
        }
    }

    /// One six-byte rank-table record for this song (`FUN_004c4dd0`,
    /// ev_48eb56fbf8ef10674388b13e0039a60272f84c2f8fb1317a7244a5b2d180e94c;
    /// insert helper `FUN_004c5940`,
    /// ev_7f1b8518f334a79d9d0b8e508bcbf101f2845eb7b151db30e8c136b67ebab1e5):
    /// u16 key at bytes 0..2, then one grade byte per difficulty at
    /// offset `2 + difficulty`. The shell stores three chart ranks
    /// (`OJN_LEVEL_COUNT`); the unused trailing byte stays zero.
    #[must_use]
    pub fn rank_record(&self) -> [u8; RANK_TABLE_RECORD_BYTES] {
        let mut record = [0u8; RANK_TABLE_RECORD_BYTES];
        let key = u16::try_from(self.song_id & 0xffff).unwrap_or(0);
        record[..2].copy_from_slice(&key.to_le_bytes());
        for (slot, rank) in self.ranks.iter().enumerate() {
            if let Some(byte) = record.get_mut(2 + slot) {
                *byte = *rank;
            }
        }
        record
    }
}

/// Exe rank-table record stride (`FUN_004c5940`, six bytes per song).
pub const RANK_TABLE_RECORD_BYTES: usize = 6;

/// The three select-row fields the exe's entry builder writes from a
/// catalog record and the rank table (`FUN_004441f0`, file `0x441f0`;
/// static export `ev_7080f79e6a9358be33188dc69138faccce3c501fb0ede413d7f7df02a19bf833`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectRowFields {
    /// Row `+0x21c`: the rank byte widened to `u16`.
    pub rank: u16,
    /// Row `+0x230..+0x235`: six raw date bytes.
    pub date: [u8; 6],
    /// Catalog record `+0x148 == 1`: the `NEW` button's picked class.
    pub picked: bool,
}

/// Write one row's rank, date and picked fields. Every reader of the
/// three interactive residuals goes through this writer, so the
/// offsets live in one place and the sort arms cannot drift apart.
#[must_use]
pub fn select_row_fields(song: &SelectMusicSong, slot: usize) -> SelectRowFields {
    SelectRowFields {
        rank: u16::from(song.ranks.get(slot).copied().unwrap_or(0)),
        date: song.date,
        picked: song.is_new,
    }
}

/// Middle-table-1 group that the exe treats as the new-song class.
pub const SELECT_NEW_GROUP: u32 = 1;

/// Resolve one catalog song's group word (`FUN_00479f90`, file
/// `0x79f90` reads table 1 at 16 bytes per entry and files the group
/// into catalog record `+0x148`).
#[must_use]
pub fn select_song_is_new(song_id: u32, groups: &[OjnMidGroupEntry]) -> bool {
    groups
        .iter()
        .any(|group| group.song_id == song_id && group.group == SELECT_NEW_GROUP)
}

/// Stage the parsed group words onto the staged catalog songs.
pub fn stage_select_song_groups(songs: &mut [SelectMusicSong], groups: &[OjnMidGroupEntry]) {
    for song in songs {
        song.is_new = select_song_is_new(song.song_id, groups);
    }
}

/// Stage six raw date bytes for one catalog song. The shipped 7.55
/// file's date reader is dead (`docs/ojnlist-trailer.md`), so no boot
/// path supplies them yet; the comparator is pinned at this seam.
pub fn stage_select_song_date(songs: &mut [SelectMusicSong], song_id: u32, date: [u8; 6]) -> bool {
    match songs.iter_mut().find(|song| song.song_id == song_id) {
        Some(song) => {
            song.date = date;
            true
        }
        None => false,
    }
}

/// Caption the select dialog shows for a song the install does not
/// carry: the exe's not-downloaded notice (VA `0x645ae0`, §3; set on
/// the shared notice dialog through VA `0x50bfb0`). Own-words
/// transcription of the pinned CP949 text.
pub const SELECT_NOT_DOWNLOADED_NOTICE: &str =
    "This song is not downloaded. Click the [Download] icon to download it.";

/// Whether one catalog song's chart file is installed.
///
/// Exe statics: `FUN_0047c510` scans `\music\*.ojn` and stores ids
/// through `FUN_00540150` with bit `0x8000` (`FUN_00540130` count);
/// `FUN_0047ce40` compares the catalog list with `DAT_0077cd38` and
/// writes the installed result into record `+0x12c`/`+0x130`
/// (`ev_87b21e7a071de2db46e9a992c94d0643fcd9fcf47e4b7b960d18ba89023497f6`,
/// `ev_600fbae7c2abdf151739de6a2d878db358f920a900a3093e7547dcd3726634a9`).
/// `installed` is the pure scan (§1). `None` means no scan ran — the
/// install carries no `Music` folder, as on a machine without game
/// data — so the client has no local knowledge and the song keeps the
/// pre-#276 selectable answer; a real install always carries the
/// folder, so the live client always has the scan.
#[must_use]
pub fn song_installed(song_id: u32, installed: Option<&InstalledMusic>) -> bool {
    match installed {
        None => true,
        Some(seat) => u16::try_from(song_id).is_ok_and(|id| seat.is_installed(id)),
    }
}

/// First-three-byte sort key for a test title or artist. The exe compares
/// signed CP949 bytes (`FUN_0043c720`, `FUN_0043c930`,
/// ev_e8663db260fd7d73fff38951ac9cd96f4085a2c4c6ae2fdabf565f3f4f24e78e);
/// parsed catalog rows take the original record bytes instead.
#[must_use]
pub fn select_text_prefix(text: &str) -> [i8; 3] {
    let bytes = text.as_bytes();
    std::array::from_fn(|index| bytes.get(index).copied().unwrap_or(0) as i8)
}

/// First three bytes of one CP949 text field in a raw `OJNList.dat`
/// record, cut at the NUL like the row builder's C-string copy
/// (`FUN_004441f0`, ev_6466fb601611587ba8b115df68fa1343f365bc71255ce89615a2e8a312f73fbb).
fn cp949_prefix(raw: &[u8], offset: usize) -> [i8; 3] {
    let mut key = [0i8; 3];
    for (index, seat) in key.iter_mut().enumerate() {
        let byte = raw.get(offset + index).copied().unwrap_or(0);
        if byte == 0 {
            break;
        }
        *seat = byte as i8;
    }
    key
}

/// Catalog songs in file order, dead slots filtered out exactly like
/// [`music_shop_songs`]; empty without catalog data. Label buckets
/// stay unstaged: use [`select_music_songs_with_labels`] when the
/// table-5 tags are parsed. `installed` is the install scan's answer
/// (§1); `None` means no local knowledge, so every song stays
/// selectable.
#[must_use]
pub fn select_music_songs(
    entries: &[OjnListEntry<'_>],
    installed: Option<&InstalledMusic>,
) -> Vec<SelectMusicSong> {
    select_music_songs_with_labels(entries, &[], installed)
}

/// Catalog songs with their table-5 label buckets attached (the STEP2
/// filter input) and the install scan's availability. A song id absent
/// from `labels` keeps no bucket.
#[must_use]
pub fn select_music_songs_with_labels(
    entries: &[OjnListEntry<'_>],
    labels: &[o2jam_file::OjnMidTagEntry],
    installed: Option<&InstalledMusic>,
) -> Vec<SelectMusicSong> {
    entries
        .iter()
        .filter(|entry| entry.is_song())
        .map(|entry| {
            let mut song = SelectMusicSong {
                song_id: entry.song_id,
                title: entry.title.clone(),
                title_prefix: cp949_prefix(entry.raw, 112),
                artist: entry.artist.clone(),
                artist_prefix: cp949_prefix(entry.raw, 176),
                levels: [
                    low_word(entry.level_flags),
                    high_word(entry.level_flags),
                    low_word(entry.stable_minor),
                ],
                genre: low_word(entry.genre),
                label: label_bucket(labels, entry.song_id),
                charts: ChartMask::NONE,
                installed: false,
                lanes: 0,
                ranks: [0; OJN_LEVEL_COUNT],
                date: [0; 6],
                is_new: false,
            };
            song.set_installed(song_installed(entry.song_id, installed));
            song
        })
        .collect()
}

/// Low `u16` of a catalog word (checked narrowing, PERF-07).
fn low_word(word: u32) -> u16 {
    u16::try_from(word & 0xFFFF).unwrap_or(0)
}

/// High `u16` of a catalog word.
fn high_word(word: u32) -> u16 {
    u16::try_from(word >> 16).unwrap_or(0)
}

/// Table-5 bucket for one song id (`None` while no tag carries it).
fn label_bucket(labels: &[o2jam_file::OjnMidTagEntry], song_id: u32) -> Option<u16> {
    labels
        .iter()
        .find(|tag| tag.song_id == song_id)
        .and_then(|tag| u16::try_from(tag.category).ok())
}

/// Catalog song fixture for the shell's dialog tests: the `First`/`Band`
/// identity those tests assert, levels 1/2/3 (one per difficulty slot),
/// genre 0, no label bucket, and installed with all three charts.
#[cfg(test)]
pub(crate) fn staged_song(song_id: u32) -> SelectMusicSong {
    SelectMusicSong {
        song_id,
        title: "First".to_owned(),
        title_prefix: select_text_prefix("First"),
        artist: "Band".to_owned(),
        artist_prefix: select_text_prefix("Band"),
        levels: [1, 2, 3],
        genre: 0,
        label: None,
        charts: o2jam_file::ChartMask::ALL,
        installed: true,
        lanes: 0,
        ranks: [0; OJN_LEVEL_COUNT],
        date: [0; 6],
        is_new: false,
    }
}

/// Catalog blob that splits across every filter column (ticket #273):
/// song 101 (levels 3/5/7, ballad, GOLD), song 102 (levels 10/15/20,
/// rock, BLACK), song 103 (levels 28/30/40, ETC, no bucket).
#[cfg(test)]
pub(crate) fn filter_catalog_blob() -> Vec<u8> {
    let mut blob = 3u32.to_le_bytes().to_vec();
    blob.extend_from_slice(&filter_song_record(101, [3, 5, 7], 0));
    blob.extend_from_slice(&filter_song_record(102, [10, 15, 20], 1));
    blob.extend_from_slice(&filter_song_record(103, [28, 30, 40], 10));
    blob
}

/// One catalog record with the filter inputs the dialog reads:
/// per-difficulty levels (record +24 low/high halves, +28) and the
/// genre id (+16).
#[cfg(test)]
fn filter_song_record(song_id: u32, levels: [u32; 3], genre: u32) -> Vec<u8> {
    let token = format!("o2ma{song_id}.ojm");
    let mut rec = vec![0u8; 300];
    rec[0..4].copy_from_slice(&song_id.to_le_bytes());
    rec[4..7].copy_from_slice(b"ojn");
    rec[16..20].copy_from_slice(&124.0f32.to_le_bytes());
    rec[108..114].copy_from_slice(b"Titled");
    rec[172..176].copy_from_slice(b"Band");
    rec[236..236 + token.len()].copy_from_slice(token.as_bytes());
    rec[20..24].copy_from_slice(&(levels[0] | (levels[1] << 16)).to_le_bytes());
    rec[24..28].copy_from_slice(&levels[2].to_le_bytes());
    rec[12..16].copy_from_slice(&genre.to_le_bytes());
    rec
}

/// Fifteen synthetic catalog records with distinct titles and two
/// artists: 45 rows, enough to exercise the result pager and the
/// search column without game data (#285).
#[cfg(test)]
pub(crate) fn select_chrome_catalog_blob() -> Vec<u8> {
    let mut blob = 15u32.to_le_bytes().to_vec();
    for index in 0..15u32 {
        let mut record = filter_song_record(200 + index, [1, 2, 3], 0);
        let title = format!("Title{index:02}");
        let artist = if index % 2 == 0 { "Band" } else { "Other" };
        record[108..108 + title.len()].copy_from_slice(title.as_bytes());
        record[172..172 + artist.len()].copy_from_slice(artist.as_bytes());
        blob.extend_from_slice(&record);
    }
    blob
}

/// Table-5 buckets of [`filter_catalog_blob`]: GOLD for song 101,
/// BLACK for song 102, none for song 103.
#[cfg(test)]
pub(crate) fn filter_catalog_labels() -> Vec<o2jam_file::OjnMidTagEntry> {
    vec![
        o2jam_file::OjnMidTagEntry {
            song_id: 101,
            category: 1,
        },
        o2jam_file::OjnMidTagEntry {
            song_id: 102,
            category: 2,
        },
    ]
}

/// [`filter_catalog_blob`] staged as songs plus its label buckets.
#[cfg(test)]
pub(crate) fn filter_catalog_songs() -> Vec<SelectMusicSong> {
    let blob = filter_catalog_blob();
    let entries = o2jam_file::parse_ojn_list(&blob).expect("fixture parses");
    select_music_songs_with_labels(&entries, &filter_catalog_labels(), None)
}

/// The dialog's 19 filter buttons at their `Dialog_SelectMusic.bnd`
/// rects (three columns of 94x29 cells, 29-pixel pitch).
#[cfg(test)]
pub(crate) fn filter_button_placements() -> Vec<ScenePlacement> {
    fn column(ids: &[&str], x: i32) -> Vec<ScenePlacement> {
        ids.iter()
            .enumerate()
            .map(|(row, id)| ScenePlacement {
                role: super::super::avatar::PlacementRole::Single,
                id: (*id).to_owned(),
                code: 0,
                sprite: None,
                rect: Rect {
                    x,
                    y: 118 + 29 * i32::try_from(row).unwrap_or(0),
                    w: 94,
                    h: 29,
                },
            })
            .collect()
    }
    const LEVEL: [&str; 5] = [
        "IDC_BUTTON_DSMUSIC_STEP1_ALL",
        "IDC_BUTTON_DSMUSIC_STEP1_EASY",
        "IDC_BUTTON_DSMUSIC_STEP1_INTERMEDIATE",
        "IDC_BUTTON_DSMUSIC_STEP1_HIGH",
        "IDC_BUTTON_DSMUSIC_STEP1_HIGHEST",
    ];
    const LABEL: [&str; 6] = [
        "IDC_BUTTON_DSMUSIC_STEP2_ALL",
        "IDC_BUTTON_DSMUSIC_STEP2_GOLD",
        "IDC_BUTTON_DSMUSIC_STEP2_BLACK",
        "IDC_BUTTON_DSMUSIC_STEP2_BLUE",
        "IDC_BUTTON_DSMUSIC_STEP2_RED",
        "IDC_BUTTON_DSMUSIC_STEP2_SILVER",
    ];
    const GENRE: [&str; 8] = [
        "IDC_BUTTON_DSMUSIC_STEP3_ALL",
        "IDC_BUTTON_DSMUSIC_STEP3_BALLAD",
        "IDC_BUTTON_DSMUSIC_STEP3_ROCK",
        "IDC_BUTTON_DSMUSIC_STEP3_DANCE",
        "IDC_BUTTON_DSMUSIC_STEP3_HIPHOP_SOUL",
        "IDC_BUTTON_DSMUSIC_STEP3_JAZZ_FUNK",
        "IDC_BUTTON_DSMUSIC_STEP3_CLASSIC",
        "IDC_BUTTON_DSMUSIC_STEP3_ETC",
    ];
    let mut placements = column(&LEVEL, 24);
    placements.extend(column(&LABEL, 125));
    placements.extend(column(&GENRE, 226));
    placements
}

/// One search-result row: one song at one difficulty slot. The
/// reference table repeats the song per chart (`H`/`N`/`E` letters);
/// the staged catalog carries [`OJN_LEVEL_COUNT`] level slots per
/// record.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SelectMusicRow<'a> {
    /// Catalog song this row plays.
    pub song: &'a SelectMusicSong,
    /// Difficulty slot (`0..OJN_LEVEL_COUNT`).
    pub slot: usize,
}

impl SelectMusicRow<'_> {
    /// Icon-column letter ([`SELECT_DIFFICULTY_LETTERS`]).
    #[must_use]
    pub fn letter(self) -> &'static str {
        SELECT_DIFFICULTY_LETTERS[self.slot]
    }

    /// Per-chart level from this row's catalog record (`entry+0x212`
    /// in the exe's select entry, file `0x44268`). A zeroed word names
    /// no chart, so the cell keeps its dash rather than printing zero.
    #[must_use]
    pub fn level(self) -> Option<u8> {
        u8::try_from(self.song.chart_level(self.slot))
            .ok()
            .filter(|level| *level > 0)
    }

    /// Personal grade: never staged (no score table ships with the
    /// client), so the cell draws blank.
    #[must_use]
    pub fn grade(self) -> Option<u8> {
        None
    }

    /// Whether this row's chart is playable: the song's file is
    /// installed and its difficulty bit is set (§1). The exe sends
    /// `4000 SetRoomMusic` only for such a row and shows the
    /// not-downloaded notice otherwise (§3).
    #[must_use]
    pub fn playable(self) -> bool {
        self.song.installed && self.song.charts.has_chart(self.slot)
    }
}

/// Search-result rows in catalog order, easy-first, narrowed by the
/// dialog's filter columns; empty without songs. Every slot draws: the
/// exe lists a song the install does not carry too, and the row's
/// not-downloaded state is what tells the player why (the pick
/// refuses, §3). [`SelectMusicRow::playable`] carries the per-chart
/// gate.
#[must_use]
pub fn select_music_rows(
    songs: &[SelectMusicSong],
    filter: SelectMusicFilter,
) -> Vec<SelectMusicRow<'_>> {
    select_music_rows_matching(songs, filter, |_| true)
}

/// Search-result rows narrowed to one ownership set as well as the
/// dialog columns. The Waiting picker passes the ids decoded from
/// seated members' `0x540db0` words; the set holds the low twelve bits
/// only, because the paired high bits are a category word with no
/// pinned picker rule (ev `0cb8.7310…0078`).
///
/// An empty set must not empty the table. The exe builds the dialog's
/// rows from the local `OJNList` song table (`FUN_004441f0`, file
/// `0x441f0`, REA `ev_212e3f02…`); the music-list handler only stamps
/// chart bits on entries it already knows (`FUN_00560d70`, file
/// `0x160d70`, REA `ev_98d2cb23…`). The member words are sent to the
/// server as `SendMusicList` 2024 (`FUN_00492980`, file `0x492980`,
/// REA `ev_d7d2e412…`), not read as a row source. With no owned words
/// on the wire, the local catalog therefore stays visible (the
/// 2a24652 behavior lost at 247ff10). NON-EMPTY narrowing is ASSUMED
/// wire-side behavior; OPEN next step: tap a 5027
/// `SyncMemberMusicList` while opening the dialog on the Wine rig and
/// compare the painted rows before keeping that arm.
#[must_use]
pub fn select_music_rows_owned_by<'a>(
    songs: &'a [SelectMusicSong],
    filter: SelectMusicFilter,
    owned_ids: &HashSet<u16>,
) -> Vec<SelectMusicRow<'a>> {
    if owned_ids.is_empty() {
        return select_music_rows(songs, filter);
    }
    select_music_rows_matching(songs, filter, |song| {
        u16::try_from(song.song_id).is_ok_and(|id| owned_ids.contains(&id))
    })
}

/// Shared row walk for the full catalog and the owned-id subset.
fn select_music_rows_matching(
    songs: &[SelectMusicSong],
    filter: SelectMusicFilter,
    mut keeps_song: impl FnMut(&SelectMusicSong) -> bool,
) -> Vec<SelectMusicRow<'_>> {
    let mut rows = Vec::with_capacity(songs.len().saturating_mul(OJN_LEVEL_COUNT));
    for song in songs {
        if !keeps_song(song) {
            continue;
        }
        for slot in 0..OJN_LEVEL_COUNT {
            if filter.keeps(song, slot) {
                rows.push(SelectMusicRow { song, slot });
            }
        }
    }
    rows
}

/// Level-band buttons of the staged dialog, top to bottom.
const SELECT_LEVEL_BUTTONS: [(&str, SelectLevelBand); 5] = [
    ("IDC_BUTTON_DSMUSIC_STEP1_ALL", SelectLevelBand::All),
    ("IDC_BUTTON_DSMUSIC_STEP1_EASY", SelectLevelBand::Easy),
    (
        "IDC_BUTTON_DSMUSIC_STEP1_INTERMEDIATE",
        SelectLevelBand::Intermediate,
    ),
    ("IDC_BUTTON_DSMUSIC_STEP1_HIGH", SelectLevelBand::High),
    ("IDC_BUTTON_DSMUSIC_STEP1_HIGHEST", SelectLevelBand::Highest),
];

/// Label-bucket buttons of the staged dialog, top to bottom.
const SELECT_LABEL_BUTTONS: [(&str, SelectLabelFilter); 6] = [
    ("IDC_BUTTON_DSMUSIC_STEP2_ALL", SelectLabelFilter::All),
    ("IDC_BUTTON_DSMUSIC_STEP2_GOLD", SelectLabelFilter::Gold),
    ("IDC_BUTTON_DSMUSIC_STEP2_BLACK", SelectLabelFilter::Black),
    ("IDC_BUTTON_DSMUSIC_STEP2_BLUE", SelectLabelFilter::Blue),
    ("IDC_BUTTON_DSMUSIC_STEP2_RED", SelectLabelFilter::Red),
    ("IDC_BUTTON_DSMUSIC_STEP2_SILVER", SelectLabelFilter::Silver),
];

/// Genre buttons of the staged dialog, top to bottom.
const SELECT_GENRE_BUTTONS: [(&str, SelectGenreFilter); 8] = [
    ("IDC_BUTTON_DSMUSIC_STEP3_ALL", SelectGenreFilter::All),
    ("IDC_BUTTON_DSMUSIC_STEP3_BALLAD", SelectGenreFilter::Ballad),
    ("IDC_BUTTON_DSMUSIC_STEP3_ROCK", SelectGenreFilter::Rock),
    ("IDC_BUTTON_DSMUSIC_STEP3_DANCE", SelectGenreFilter::Dance),
    (
        "IDC_BUTTON_DSMUSIC_STEP3_HIPHOP_SOUL",
        SelectGenreFilter::HipHopSoul,
    ),
    (
        "IDC_BUTTON_DSMUSIC_STEP3_JAZZ_FUNK",
        SelectGenreFilter::JazzFunk,
    ),
    (
        "IDC_BUTTON_DSMUSIC_STEP3_CLASSIC",
        SelectGenreFilter::Classic,
    ),
    ("IDC_BUTTON_DSMUSIC_STEP3_ETC", SelectGenreFilter::Etc),
];

/// Staged control id of one chosen filter button (`None` when the
/// choice names no button in its column). The inverse of
/// [`select_filter_choice_at`], so a live state can select the same
/// `.bnd`-paired body the click would store (#272 frame state).
#[must_use]
pub fn select_filter_button_id(choice: SelectFilterChoice) -> Option<&'static str> {
    match choice {
        SelectFilterChoice::Level(band) => SELECT_LEVEL_BUTTONS
            .iter()
            .find(|(_, value)| *value == band)
            .map(|(id, _)| *id),
        SelectFilterChoice::Label(label) => SELECT_LABEL_BUTTONS
            .iter()
            .find(|(_, value)| *value == label)
            .map(|(id, _)| *id),
        SelectFilterChoice::Genre(genre) => SELECT_GENRE_BUTTONS
            .iter()
            .find(|(_, value)| *value == genre)
            .map(|(id, _)| *id),
    }
}

/// Filter button under a staged-dialog click (`None` outside every
/// filter band, and while the dialog stages no filter buttons).
#[must_use]
pub fn select_filter_choice_at(
    placements: &[ScenePlacement],
    x: i32,
    y: i32,
) -> Option<SelectFilterChoice> {
    button_choice_at(placements, &SELECT_LEVEL_BUTTONS, x, y)
        .map(SelectFilterChoice::Level)
        .or_else(|| {
            button_choice_at(placements, &SELECT_LABEL_BUTTONS, x, y).map(SelectFilterChoice::Label)
        })
        .or_else(|| {
            button_choice_at(placements, &SELECT_GENRE_BUTTONS, x, y).map(SelectFilterChoice::Genre)
        })
}

/// The clicked button's value from one column table.
fn button_choice_at<T: Copy>(
    placements: &[ScenePlacement],
    buttons: &[(&str, T)],
    x: i32,
    y: i32,
) -> Option<T> {
    buttons
        .iter()
        .find(|(id, _)| {
            placements
                .iter()
                .find(|placed| placed.id == *id)
                .is_some_and(|placed| super::paint::rect_hit(&placed.rect, x, y))
        })
        .map(|(_, value)| *value)
}

// --- Song-dialog chrome (ticket #285, `docs/select-chrome.md`) ---
//
// The controls below share the sheet with the row table and the three
// filter columns. Codes and click arms are pinned in
// `docs/select-chrome.md`; geometry always comes from the staged
// `.bnd` placements, never from literals in this dispatcher.

/// Which of the song dialog's two selection panels is live.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectMusicMode {
    /// Search-result rows and the STEP1 level column (opening state).
    #[default]
    SongSelect,
    /// Random-panel buttons at the same `.bnd` rects as STEP1.
    Random,
}

/// Which help sheet the `?` buttons show.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectHelpSheet {
    /// No guide sheet (opening state, pinned reference capture).
    #[default]
    None,
    /// STEP2 bucket guide behind `LABELQUESTION`.
    Label,
    /// Search-row guide behind `SEARCHQUESTION`.
    Search,
    /// Playlist guide shared by the result/playlist tabs.
    List,
}

/// Column the next search applies to (`+0x188` in the exe).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectSearchField {
    /// Song title (search-field code 0).
    #[default]
    Title,
    /// Song artist (search-field code 1).
    Artist,
}

/// Text of the column a search or chosung key reads.
#[must_use]
pub fn select_row_column_text<'a>(row: SelectMusicRow<'a>, field: SelectSearchField) -> &'a str {
    match field {
        SelectSearchField::Title => row.song.title.as_str(),
        SelectSearchField::Artist => row.song.artist.as_str(),
    }
}

/// Identity of one staged playlist/check row. The exe keys its row
/// vectors by the entry's first word and difficulty word (stride
/// `0x238`, `FUN_004515a0`/`FUN_00451c80`, file `0x4515a0`/
/// `0x451c80`), so a pick is a song id plus chart slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SelectMusicPick {
    /// `OJNList.dat` song id.
    pub song_id: u32,
    /// Chart slot (`0..OJN_LEVEL_COUNT`).
    pub slot: u8,
}

impl SelectMusicRow<'_> {
    /// Pick key of this row, as the exe's row-vector identity.
    #[must_use]
    pub fn pick(self) -> SelectMusicPick {
        SelectMusicPick {
            song_id: self.song.song_id,
            slot: u8::try_from(self.slot).unwrap_or(0),
        }
    }
}

/// Column a sort button selects. The exe stores `code - 0x2720003b`
/// in `dialog+0x1ac` and walks that column's comparator (`FUN_0044e4d0`,
/// file `0x4e4d0`; comparators `FUN_0043c6d0`, `FUN_0043cb40`,
/// `FUN_0043c720`, `FUN_0043c930`, `FUN_0043cc20`, `FUN_0043cda0`,
/// `FUN_0043ce30`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectSortKey {
    /// `COLOR 0x2720003b` — entry label bucket `+4`.
    Label,
    /// `DIFF 0x2720003c` — chosen difficulty `+0x210`, then level.
    Difficulty,
    /// `TITLE 0x2720003d` — first three signed title bytes at `+8`,
    /// then difficulty `+0x210`.
    Title,
    /// `ARTIST 0x2720003e` — first three signed artist bytes at
    /// `+0x10c`, then difficulty `+0x210`.
    Artist,
    /// `DIFF_LEVEL 0x2720003f` — level `+0x212`, then difficulty.
    ChartLevel,
    /// `ISDOWN 0x27200040` — download flag `+0x218`, then the title
    /// comparator under the title column's direction byte `+2`.
    Downloaded,
    /// `RANK 0x27200041` — rank word `+0x21c`. No rank source is
    /// staged in this client, so this column stays OPEN.
    Rank,
}

/// Count of sort columns in the exe's `dialog+0x1ac` switch.
pub const SELECT_SORT_KEY_COUNT: usize = 7;

impl SelectSortKey {
    /// Index into the exe's per-column direction array `0x7683b0`.
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Self::Label => 0,
            Self::Difficulty => 1,
            Self::Title => 2,
            Self::Artist => 3,
            Self::ChartLevel => 4,
            Self::Downloaded => 5,
            Self::Rank => 6,
        }
    }

    /// Ascending comparison of one column exactly as its comparator
    /// orders rows: title/artist use the three signed CP949 bytes then
    /// the difficulty word (`FUN_0043c720`/`FUN_0043c930`); the other
    /// columns follow their pinned words (`ev_e8663db2…`).
    fn ascending<'a>(self, left: SelectMusicRow<'a>, right: SelectMusicRow<'a>) -> Ordering {
        match self {
            Self::Label => left.song.label.cmp(&right.song.label),
            Self::Difficulty => left.slot.cmp(&right.slot).then(
                left.song
                    .chart_level(left.slot)
                    .cmp(&right.song.chart_level(right.slot)),
            ),
            Self::Title => left
                .song
                .title_prefix
                .cmp(&right.song.title_prefix)
                .then(left.slot.cmp(&right.slot)),
            Self::Artist => left
                .song
                .artist_prefix
                .cmp(&right.song.artist_prefix)
                .then(left.slot.cmp(&right.slot)),
            Self::ChartLevel => left
                .song
                .chart_level(left.slot)
                .cmp(&right.song.chart_level(right.slot))
                .then(left.slot.cmp(&right.slot)),
            Self::Downloaded => left.song.installed.cmp(&right.song.installed),
            Self::Rank => select_row_fields(left.song, left.slot)
                .rank
                .cmp(&select_row_fields(right.song, right.slot).rank),
        }
    }

    /// Directed comparison using the exe's per-column direction array
    /// `DAT_007683b0[column]` (`FUN_0044e4d0`, file `0x4e4d0`). The
    /// downloaded column's equal-flag arm calls the title comparator
    /// (`FUN_0043c720`), which reads the *title* column's direction byte
    /// `DAT_007683b8`, not the downloaded byte (`ev_32e9eca1…`,
    /// `ev_e8663db2…`).
    fn compare<'a>(
        self,
        left: SelectMusicRow<'a>,
        right: SelectMusicRow<'a>,
        directions: [bool; SELECT_SORT_KEY_COUNT],
    ) -> Ordering {
        let order = self.ascending(left, right);
        if self == Self::Downloaded && order == Ordering::Equal {
            return Self::Title.compare(left, right, directions);
        }
        if directions[self.index()] {
            order.reverse()
        } else {
            order
        }
    }
}

/// Map one raw date byte the way `FUN_0043ce00` (file `0x3ce00`) does:
/// a zero byte reads as `0x1ff`, every other byte as itself.
fn select_date_order(byte: u8) -> u16 {
    if byte == 0 {
        0x1ff
    } else {
        u16::from(byte)
    }
}

/// Sort result rows by newest date, the `SORT_NEW 0x27200035` arm.
/// The exe's `FUN_0043ce30` comparator (file `0x3ce30`) reads row bytes
/// `+0x230`, `+0x232`, `+0x234` (date byte 0, 2, 4), then the row id,
/// all descending (`ev_a643fe9b…`). `FUN_00454d40` (file `0x454d40`)
/// calls it once, with no direction toggle; equal rows keep their
/// incoming order.
#[must_use]
pub fn select_rows_newest<'a>(mut rows: Vec<SelectMusicRow<'a>>) -> Vec<SelectMusicRow<'a>> {
    rows.sort_by(|left, right| {
        let left_date = select_row_fields(left.song, left.slot).date;
        let right_date = select_row_fields(right.song, right.slot).date;
        select_date_order(right_date[0])
            .cmp(&select_date_order(left_date[0]))
            .then_with(|| select_date_order(right_date[2]).cmp(&select_date_order(left_date[2])))
            .then_with(|| select_date_order(right_date[4]).cmp(&select_date_order(left_date[4])))
            .then_with(|| right.song.song_id.cmp(&left.song.song_id))
    });
    rows
}

/// Reorder result rows by one exe sort column. A repeated press reverses
/// that column only; the exe toggles `DAT_007683b0[key]` on each press,
/// and each comparator reads its own direction flag (files `0x4e4d0`,
/// `0x43ff07`, `0x43c6d0`..`0x43ce30`).
#[must_use]
pub fn select_rows_sorted<'a>(
    rows: Vec<SelectMusicRow<'a>>,
    key: SelectSortKey,
    directions: [bool; SELECT_SORT_KEY_COUNT],
) -> Vec<SelectMusicRow<'a>> {
    let mut rows = rows;
    rows.sort_by(|left, right| key.compare(*left, *right, directions));
    rows
}

/// Random-panel buttons. The four difficulty buttons toggle `1`, `2`,
/// `4`, `8` of the mask byte at `dialog+0x1b4` and rebuild the random
/// list (`FUN_004500d0`, file `0x500d0`; dispatch file `0x3e9b0` cases
/// `0x2720104f..0x27201052` arm at VAs `0x4400d7`, `0x4401e8`,
/// `0x4402f9`, `0x440409`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectRandomChoice {
    /// `ALL 0x2720004e`: walk the four difficulty controls (VA `0x43ff59`).
    All,
    /// `EASY 0x2720104f`.
    Easy,
    /// `INTERMEDIATE 0x27201050`.
    Intermediate,
    /// `HIGH 0x27201051`.
    High,
    /// `HIGHEST 0x27201052`.
    Highest,
}

impl SelectRandomChoice {
    /// Mask of one difficulty button (`1 << (code - 0x2720104f)`, the
    /// exe's `pow(2, n)` at VA `0x440142`); `None` for `ALL`, which owns
    /// no bit of its own.
    #[must_use]
    pub fn bit(self) -> Option<u8> {
        match self {
            Self::All => None,
            Self::Easy => Some(1),
            Self::Intermediate => Some(2),
            Self::High => Some(4),
            Self::Highest => Some(8),
        }
    }
}

/// All four difficulty bits (`0xf`, decimal 15): what the `ALL` arm sets
/// when no difficulty is on.
pub const SELECT_RANDOM_ALL_BITS: u8 = 0x0f;

/// Difficulty control codes the `ALL` arm walks, in scan order
/// (`0x2720104f..=0x27201052`, VAs `0x43ff59` and `0x43ffcd`).
pub const SELECT_RANDOM_DIFFICULTY_CODES: [u32; SELECT_RANDOM_DIFFICULTY_COUNT] = [
    SELECT_RANDOM_CODE_BASE + 0x4f,
    SELECT_RANDOM_CODE_BASE + 0x50,
    SELECT_RANDOM_CODE_BASE + 0x51,
    SELECT_RANDOM_CODE_BASE + 0x52,
];

/// Count of the difficulty controls the `ALL` arm walks.
pub const SELECT_RANDOM_DIFFICULTY_COUNT: usize = 4;

/// Random-panel state after one press: the difficulty mask at
/// `dialog+0x1b4` and the `ALL` latch at `dialog+0x1b8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SelectRandomPress {
    /// Difficulty bits (bit 0 = EASY .. bit 3 = HIGHEST).
    pub mask: u8,
    /// `ALL` latch word; a press stores its inverted scan here.
    pub latch: bool,
}

/// Which of the four difficulty controls the staged dialog holds. The
/// `ALL` arm skips a code whose control the dialog does not own (VAs
/// `0x43ff99` and `0x4000d`).
#[must_use]
pub fn select_random_difficulties_staged(placements: &[ScenePlacement]) -> [bool; 4] {
    std::array::from_fn(|index| {
        placements
            .iter()
            .any(|placed| placed.code == SELECT_RANDOM_DIFFICULTY_CODES[index])
    })
}

/// Random-panel button bodies, in code order (`0x2720004e`,
/// `0x2720104f..=0x27201052`). The difficulty faces light while their mask
/// bit is set: the dialog's per-frame sync writes each control's flag from
/// the mask byte at `dialog+0x1b4` (`FUN_0044f8a0`, VA `0x44f8a0`, which
/// calls `FUN_004f72b0` for every staged bit).
const SELECT_RANDOM_BUTTONS: [(&str, SelectRandomChoice); 5] = [
    ("IDC_BUTTON_DSMUSIC_RANDOM1_ALL", SelectRandomChoice::All),
    ("IDC_BUTTON_DSMUSIC_RANDOM1_EASY", SelectRandomChoice::Easy),
    (
        "IDC_BUTTON_DSMUSIC_RANDOM1_INTERMEDIATE",
        SelectRandomChoice::Intermediate,
    ),
    ("IDC_BUTTON_DSMUSIC_RANDOM1_HIGH", SelectRandomChoice::High),
    (
        "IDC_BUTTON_DSMUSIC_RANDOM1_HIGHEST",
        SelectRandomChoice::Highest,
    ),
];

/// Staged ids of the difficulty bodies whose pressed face the mask lights
/// (`dialog+0x1b4`, one bit per difficulty).
#[must_use]
pub fn select_random_pressed_ids(mask: u8) -> Vec<&'static str> {
    SELECT_RANDOM_BUTTONS
        .iter()
        .filter(|(_, choice)| choice.bit().is_some_and(|bit| mask & bit != 0))
        .map(|(id, _)| *id)
        .collect()
}

/// Apply one random-panel press. A difficulty button flips its own bit;
/// `ALL` walks the four controls instead (VA `0x43ff59`..file `0x400d6`).
#[must_use]
pub fn select_random_press_after(
    state: SelectRandomPress,
    staged_difficulties: [bool; 4],
    choice: SelectRandomChoice,
) -> SelectRandomPress {
    choice.bit().map_or_else(
        || select_random_all_after(state, staged_difficulties),
        |bit| SelectRandomPress {
            mask: state.mask ^ bit,
            ..state
        },
    )
}

/// The `ALL` arm. It first scans the four difficulty controls: a control
/// the four difficulty controls (`0x2720004e` at VA `0x43ff59..0x4400d6`,
/// jumps verified in `ev_4330878121f07a2a6b70790d5ccfc404f5bc52f4761d32dec7c08899d6056953`).
/// Scan 1 stores latch `dialog+0x1b8 = 0` and breaks on the first unlit
/// difficulty flag (`+0x60 == 0`) and stores 1 on every lit flag (so latch
/// ends 1 iff all staged controls are lit). Loop 2 lights unlit controls
/// when scan latch is 0 and unlights lit controls when scan latch is 1,
/// then the arm flips `+0x1b8` for the stored result.
#[must_use]
fn select_random_all_after(
    state: SelectRandomPress,
    staged_difficulties: [bool; 4],
) -> SelectRandomPress {
    let mut all_on = state.latch;
    for (index, staged) in staged_difficulties.iter().enumerate() {
        if !staged {
            continue;
        }
        all_on = state.mask & (1u8 << index) != 0;
        if !all_on {
            break;
        }
    }
    let mut mask = state.mask;
    for (index, staged) in staged_difficulties.iter().enumerate() {
        if !staged {
            continue;
        }
        let bit = 1u8 << index;
        if !all_on && mask & bit == 0 {
            mask |= bit;
        } else if all_on && mask & bit != 0 {
            mask ^= bit;
        }
    }
    SelectRandomPress {
        mask,
        latch: !all_on,
    }
}

/// Bulk row actions. The exe's `REMOVEALL` and `CHECKALL` arms sit at
/// files `0x44d500` and `0x44ac50`; `SORT_NEW` re-sorts by the date
/// bytes at row `+0x230..0x232` through `FUN_00454d40` (file
/// `0x454d40`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectBulkAction {
    /// `0x27200035`: newest-date rebuild (OPEN: no date source).
    SortNewest,
    /// `0x2720003a`: clear every check flag and rebuild the playlist.
    RemoveAll,
    /// `0x27201038`: toggle all check flags.
    CheckAll,
}

/// Special search buttons. Both switch to the result tab, then add
/// rows to the playlist through `FUN_004515a0`/`FUN_00451c80`
/// (dispatch files `0x441560`/`0x4415ea`, arm files `0x4515a0`/
/// `0x451c80`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectSpecialSearch {
    /// `0x2720b082`: add rows whose id appears in the staged picked set.
    New,
    /// `0x2720b083`: add rows whose artist equals the special name.
    Artist,
}

/// Artist string compared by the `SPECIAL1` arm (CP949 at VA
/// `0x645a3c`, `ev_5ca0e87610f685d1d25a825d79693694731dc44b7cdfdff10bbe58d2cc0a8eed`).
pub const SELECT_SPECIAL_ARTIST: &str = "에픽하이";

/// `SPECIAL1` row predicate: the arm compares the artist field at
/// `entry+0x10c` with the string above (`FUN_00451c80`, file `0x451c80`).
#[must_use]
pub fn select_special_artist_matches(row: SelectMusicRow<'_>) -> bool {
    row.song.artist == SELECT_SPECIAL_ARTIST
}

/// `NEW 0x2720b082` row predicate: `FUN_004515a0` (file `0x4515a0`)
/// copies a row only when the matching catalog record's picked word
/// at `+0x148` is `1`, never from the row check flag at `+0x228`.
#[must_use]
pub fn select_new_row_matches(row: SelectMusicRow<'_>) -> bool {
    select_row_fields(row.song, row.slot).picked
}

/// Direction of one pager or playlist-reorder press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectPagerStep {
    /// Toward the first row/page.
    Previous,
    /// Toward the last row/page.
    Next,
}

/// Which result list the song dialog shows (`dialog+0x1a0` in the
/// exe; tab handlers `0x2760002F`/`0x27600030`, file `0x43e1f0`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectDialogTab {
    /// Search-result rows (the opening tab).
    #[default]
    Result,
    /// Picked-playlist rows. No picked-list source is staged yet.
    Playlist,
}

/// One actionable song-dialog chrome press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectChromeAction {
    /// Switch the result/playlist tab.
    Tab(SelectDialogTab),
    /// Switch between the song and random panels.
    Mode(SelectMusicMode),
    /// Show one help sheet.
    Help(SelectHelpSheet),
    /// Reorder a playlist row (inert on the result tab).
    Reorder(SelectPagerStep),
    /// Turn one result page.
    Page(SelectPagerStep),
    /// Choose the title or artist search column.
    SearchField(SelectSearchField),
    /// Run the search with the staged draft.
    Search,
    /// Enter one chosung key from the INDEX grid (0..=41).
    SearchIndex(u8),
    /// Sort the result rows by one of the seven exe columns.
    Sort(SelectSortKey),
    /// Toggle one random-selection difficulty bit.
    Random(SelectRandomChoice),
    /// Bulk check/remove/newest action.
    Bulk(SelectBulkAction),
    /// One of the two special search/playlist buttons.
    Special(SelectSpecialSearch),
}

const SELECT_TAB_IMAGES: [(&str, SelectDialogTab); 2] = [
    ("IDC_IMAGE_DSMUSIC_TABRESULT", SelectDialogTab::Result),
    ("IDC_IMAGE_DSMUSIC_TABPLAYLIST", SelectDialogTab::Playlist),
];
const SELECT_MODE_BUTTONS: [(&str, SelectMusicMode); 2] = [
    (
        "IDC_BUTTON_DSMUSIC_MUISCSELECT",
        SelectMusicMode::SongSelect,
    ),
    ("IDC_BUTTON_DSMUSIC_RANDOMSELECT", SelectMusicMode::Random),
];
const SELECT_HELP_BUTTONS: [(&str, SelectHelpSheet); 2] = [
    ("IDC_BUTTON_DSMUSIC_LABELQUESTION", SelectHelpSheet::Label),
    ("IDC_BUTTON_DSMUSIC_SEARCHQUESTION", SelectHelpSheet::Search),
];
const SELECT_PAGER_BUTTONS: [(&str, SelectPagerStep); 4] = [
    ("IDC_BUTTON_DSMUSIC_UP", SelectPagerStep::Previous),
    ("IDC_BUTTON_DSMUSIC_DOWN", SelectPagerStep::Next),
    ("IDC_BUTTON_DSMUSIC_LEFT", SelectPagerStep::Previous),
    ("IDC_BUTTON_DSMUSIC_RIGHT", SelectPagerStep::Next),
];
const SELECT_SEARCH_BUTTONS: [(&str, SelectSearchField); 2] = [
    ("IDC_BUTTON_DSMUSIC_SEARCH_TITLE", SelectSearchField::Title),
    (
        "IDC_BUTTON_DSMUSIC_SEARCH_ARTIST",
        SelectSearchField::Artist,
    ),
];

/// Sort buttons in code order (`0x2720003b..=0x27200041`). Hit tests
/// read the staged control code, as the exe dispatch does, so authoring
/// names do not become runtime semantics.
const SELECT_CODE_BASE: u32 = 0x2720_0000;
const SELECT_RANDOM_CODE_BASE: u32 = 0x2720_1000;
const SELECT_SPECIAL_CODE_BASE: u32 = 0x2720_b000;

const SELECT_SORT_BUTTON_CODES: [(u32, SelectSortKey); SELECT_SORT_KEY_COUNT] = [
    (SELECT_CODE_BASE + 0x3b, SelectSortKey::Label),
    (SELECT_CODE_BASE + 0x3c, SelectSortKey::Difficulty),
    (SELECT_CODE_BASE + 0x3d, SelectSortKey::Title),
    (SELECT_CODE_BASE + 0x3e, SelectSortKey::Artist),
    (SELECT_CODE_BASE + 0x3f, SelectSortKey::ChartLevel),
    (SELECT_CODE_BASE + 0x40, SelectSortKey::Downloaded),
    (SELECT_CODE_BASE + 0x41, SelectSortKey::Rank),
];

/// Random-mask buttons (`0x2720004e`, `0x2720104f..=0x27201052`).
const SELECT_RANDOM_BUTTON_CODES: [(u32, SelectRandomChoice); 5] = [
    (SELECT_CODE_BASE + 0x4e, SelectRandomChoice::All),
    (SELECT_RANDOM_CODE_BASE + 0x4f, SelectRandomChoice::Easy),
    (
        SELECT_RANDOM_CODE_BASE + 0x50,
        SelectRandomChoice::Intermediate,
    ),
    (SELECT_RANDOM_CODE_BASE + 0x51, SelectRandomChoice::High),
    (SELECT_RANDOM_CODE_BASE + 0x52, SelectRandomChoice::Highest),
];

/// Bulk buttons (`0x27200035`, `0x2720003a`, `0x27201038`).
const SELECT_BULK_BUTTON_CODES: [(u32, SelectBulkAction); 3] = [
    (SELECT_CODE_BASE + 0x35, SelectBulkAction::SortNewest),
    (SELECT_CODE_BASE + 0x3a, SelectBulkAction::RemoveAll),
    (SELECT_RANDOM_CODE_BASE + 0x38, SelectBulkAction::CheckAll),
];

/// Special search buttons (`0x2720b082`, `0x2720b083`).
const SELECT_SPECIAL_BUTTON_CODES: [(u32, SelectSpecialSearch); 2] = [
    (SELECT_SPECIAL_CODE_BASE + 0x82, SelectSpecialSearch::New),
    (SELECT_SPECIAL_CODE_BASE + 0x83, SelectSpecialSearch::Artist),
];

/// Count of chosung INDEX buttons (`0x27200058..=0x27200081`).
pub const SELECT_SEARCH_INDEX_COUNT: u8 = 42;

/// Key-name strings of the 42 INDEX buttons, in code order. The first
/// 19 are compatibility jamo (`ㄱ..ㅎ` then the five doubled forms),
/// then five Korean level/ALL words and the ASCII letters A..R. Read
/// from the exe's key table at VA `0x6454d8` (file `0x254d8`), whose
/// own strings sit at VAs `0x64541c..0x6454d0`.
const SELECT_INDEX_KEYS: [&str; SELECT_SEARCH_INDEX_COUNT as usize] = [
    "ㄱ", "ㄴ", "ㄷ", "ㄹ", "ㅁ", "ㅂ", "ㅅ", "ㅇ", "ㅈ", "ㅊ", "ㅋ", "ㅌ", "ㅍ", "ㅎ", "ㄲ", "ㄸ",
    "ㅃ", "ㅆ", "ㅉ", "전체", "최고", "고급", "중급", "초급", "A", "B", "C", "D", "E", "F", "G",
    "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R",
];

/// Hangul syllable leading consonants in Unicode order: the key
/// names of the first 19 INDEX buttons.
const CHOSEONG: [&str; 19] = [
    "ㄱ", "ㄲ", "ㄴ", "ㄷ", "ㄸ", "ㄹ", "ㅁ", "ㅂ", "ㅃ", "ㅅ", "ㅆ", "ㅇ", "ㅈ", "ㅉ", "ㅊ", "ㅋ",
    "ㅌ", "ㅍ", "ㅎ",
];

const HANGUL_SYLLABLE_FIRST: u32 = 0xAC00;
const HANGUL_SYLLABLE_LAST: u32 = 0xD7A3;
const SYLLABLES_PER_INITIAL: u32 = 588;

/// One INDEX button's staged placement id (ordinal `0x27200058 + n`).
#[must_use]
pub fn select_index_button_id(index: u8) -> String {
    format!("IDC_BUTTON_DSMUSIC_SERACH_INDEX{index}")
}

/// Key name of one INDEX button (`None` outside 0..=41).
#[must_use]
pub fn select_index_key(index: u8) -> Option<&'static str> {
    SELECT_INDEX_KEYS.get(usize::from(index)).copied()
}

/// Leading consonant of a Hangul syllable, `None` for other letters.
#[must_use]
fn hangul_initial(character: char) -> Option<&'static str> {
    let code = u32::from(character);
    (HANGUL_SYLLABLE_FIRST..=HANGUL_SYLLABLE_LAST)
        .contains(&code)
        .then(|| {
            let position = ((code - HANGUL_SYLLABLE_FIRST) / SYLLABLES_PER_INITIAL) as usize;
            CHOSEONG.get(position).copied()
        })
        .flatten()
}

/// Whether one keyed row survives an INDEX press. The exe compares the
/// first two CP949 bytes of the title/artist against the key name
/// (`FUN_00444630`, file `0x44630`): a jamo key matches the song's
/// leading Hangul consonant, the five words match a literal prefix,
/// and the ASCII keys match the first letter. The doubled jamo also
/// match keys 0/2/5/6/8 (VA `0x645498` and neighbours).
#[must_use]
pub fn select_index_matches(index: u8, text: &str) -> bool {
    let Some(key) = select_index_key(index) else {
        return false;
    };
    let Some(first) = text.chars().next() else {
        return false;
    };
    let position = usize::from(index);
    if position < 19 {
        let Some(initial) = hangul_initial(first) else {
            return false;
        };
        return initial == key
            || matches!(
                (position, initial),
                (0, "ㄲ") | (2, "ㄸ") | (5, "ㅃ") | (6, "ㅆ") | (8, "ㅉ")
            );
    }
    if position < 24 {
        return key.starts_with(first);
    }
    key.chars()
        .next()
        .is_some_and(|letter| first.eq_ignore_ascii_case(&letter))
}

/// Chrome action under a staged-dialog click (`None` on a display-only
/// body or outside every actionable band).
#[must_use]
pub fn select_chrome_action_at(
    placements: &[ScenePlacement],
    x: i32,
    y: i32,
) -> Option<SelectChromeAction> {
    tab_action_at(placements, x, y)
        .map(SelectChromeAction::Tab)
        .or_else(|| {
            button_choice_at(placements, &SELECT_MODE_BUTTONS, x, y).map(SelectChromeAction::Mode)
        })
        .or_else(|| {
            button_choice_at(placements, &SELECT_HELP_BUTTONS, x, y).map(SelectChromeAction::Help)
        })
        .or_else(|| pager_action_at(placements, x, y))
        .or_else(|| {
            button_choice_at(placements, &SELECT_SEARCH_BUTTONS, x, y)
                .map(SelectChromeAction::SearchField)
        })
        .or_else(|| {
            staged_button_hit(placements, "IDC_BUTTON_DSMUSIC_SERACH", x, y)
                .then_some(SelectChromeAction::Search)
        })
        .or_else(|| index_action_at(placements, x, y))
        .or_else(|| {
            code_choice_at(placements, &SELECT_SORT_BUTTON_CODES, x, y)
                .map(SelectChromeAction::Sort)
        })
        .or_else(|| {
            code_choice_at(placements, &SELECT_RANDOM_BUTTON_CODES, x, y)
                .map(SelectChromeAction::Random)
        })
        .or_else(|| {
            code_choice_at(placements, &SELECT_BULK_BUTTON_CODES, x, y)
                .map(SelectChromeAction::Bulk)
        })
        .or_else(|| {
            code_choice_at(placements, &SELECT_SPECIAL_BUTTON_CODES, x, y)
                .map(SelectChromeAction::Special)
        })
}

/// Tab image under a staged-dialog click (`None` outside both rects).
fn tab_action_at(placements: &[ScenePlacement], x: i32, y: i32) -> Option<SelectDialogTab> {
    button_choice_at(placements, &SELECT_TAB_IMAGES, x, y)
}

/// Pager press at a staged button: UP/DOWN reorder, LEFT/RIGHT page.
fn pager_action_at(placements: &[ScenePlacement], x: i32, y: i32) -> Option<SelectChromeAction> {
    for (id, step) in SELECT_PAGER_BUTTONS {
        if staged_button_hit(placements, id, x, y) {
            let action = if id.ends_with("UP") || id.ends_with("DOWN") {
                SelectChromeAction::Reorder(step)
            } else {
                SelectChromeAction::Page(step)
            };
            return Some(action);
        }
    }
    None
}

/// First chosung INDEX button whose staged rect contains the click.
fn index_action_at(placements: &[ScenePlacement], x: i32, y: i32) -> Option<SelectChromeAction> {
    (0..SELECT_SEARCH_INDEX_COUNT).find_map(|index| {
        staged_button_hit(placements, &select_index_button_id(index), x, y)
            .then_some(SelectChromeAction::SearchIndex(index))
    })
}

/// First staged control with the given code whose rect contains the
/// click. Codes come from the `.opi` control list; the exe dispatches
/// on the same words, not on authoring names.
fn code_choice_at<T: Copy>(
    placements: &[ScenePlacement],
    codes: &[(u32, T)],
    x: i32,
    y: i32,
) -> Option<T> {
    placements.iter().find_map(|placed| {
        codes
            .iter()
            .find(|(code, _)| *code == placed.code)
            .and_then(|(_, action)| super::paint::rect_hit(&placed.rect, x, y).then_some(*action))
    })
}

/// Whether one named control's staged `.bnd` rect contains the click.
fn staged_button_hit(placements: &[ScenePlacement], id: &str, x: i32, y: i32) -> bool {
    placements
        .iter()
        .find(|placed| placed.id == id)
        .is_some_and(|placed| super::paint::rect_hit(&placed.rect, x, y))
}

/// Ordered id fragments that classify every bound control. The
/// first match wins, so narrow families (OK, chosung, sort) sit before
/// broad ones (display images).
const SELECT_CHROME_FAMILY_NEEDLES: [(&str, &str); 25] = [
    ("BUTTON_DSMUSIC_OK", "confirm"),
    ("BUTTON_DSMUSIC_CANCEL", "cancel"),
    ("EXTEND", "row"),
    ("INDEX", "search-key"),
    ("SERACH_NEW", "search-key"),
    ("SERACH_SPECIAL", "search-key"),
    ("MUISCSELECT", "mode"),
    ("RANDOMSELECT", "mode"),
    ("QUESTION", "help"),
    ("GUIDIMG", "help"),
    ("STEP1_", "level/random"),
    ("RANDOM1", "level/random"),
    ("STEP2_", "filter"),
    ("STEP3_", "filter"),
    ("BUTTON_DSMUSIC_UP", "pager/reorder"),
    ("BUTTON_DSMUSIC_DOWN", "pager/reorder"),
    ("BUTTON_DSMUSIC_LEFT", "pager/reorder"),
    ("BUTTON_DSMUSIC_RIGHT", "pager/reorder"),
    ("SEARCH_TITLE", "search"),
    ("SEARCH_ARTIST", "search"),
    ("BUTTON_DSMUSIC_SERACH", "search"),
    ("EDIT_DSMUSIC_SEARCH", "search"),
    ("TAB", "tab"),
    ("TEXT", "display"),
    ("IDC_IMAGE_", "display"),
];

/// Inventory family of one bound control. Every control in
/// `DAILOG_SELECTMUSIC` resolves to a family; wiring states are listed
/// in `docs/select-chrome.md`.
#[must_use]
pub fn select_chrome_family(id: &str) -> Option<&'static str> {
    if id.starts_with("IDC_BACK_") || id == "IDC_DIALOG_SELECTMUSIC" {
        return Some("display");
    }
    if id.contains("CHECKALL")
        || id.contains("REMOVEALL")
        || id.contains("SORT_NEW")
        || id.contains("POPULAR")
        || matches!(
            id,
            "IDC_BUTTON_DSMUSIC_COLOR"
                | "IDC_BUTTON_DSMUSIC_DIFF"
                | "IDC_BUTTON_DSMUSIC_TITLE"
                | "IDC_BUTTON_DSMUSIC_ARTIST"
                | "IDC_BUTTON_DSMUSIC_DIFF_LEVEL"
                | "IDC_BUTTON_DSMUSIC_ISDOWN"
                | "IDC_BUTTON_DSMUSIC_RANK"
        )
    {
        return Some("playlist-sort");
    }
    SELECT_CHROME_FAMILY_NEEDLES
        .iter()
        .find(|(needle, _)| id.contains(needle))
        .map(|(_, family)| *family)
}

/// Search-tab caption for the row count: the exe format
/// `검색결과 (%d곡)` at VA `0x645ab8` (`FUN_00447e70`, fresh REA
/// `ev_4541e85029772c697cada8eedcd0e4efcf29459a236cd03bd77ed7053b6b8aa2`,
/// `ev_282cae2f7a98d7f3f14387907ec94de4a3b9449665d9a308ea1bd45a2b16e85a`).
#[must_use]
pub fn select_search_caption(row_count: usize) -> String {
    format!("검색결과 ({row_count}곡)")
}

/// Picked-tab caption: the exe format `선곡결과 (%d곡)` at VA
/// `0x645aa8`, with the shell's staged picked count zero (no picked
/// list is modelled).
#[must_use]
pub fn select_picked_caption() -> &'static str {
    "선곡결과 (0곡)"
}

/// Status line under the rows: the exe's two-filter search banner
/// `%s -> %s 검색 결과입니다.` (VA `0x645a64`, `FUN_00447050`), with
/// both slots reading the ALL entry `전체` of the STEP1/STEP2 name
/// tables (`0x645524`/`0x6455a0`; fresh REA
/// `ev_84cfab6e127c8d22c2fec2ec266691e8d509563d852d9cce3d3aed9c580bd530`,
/// `ev_282cae2f7a98d7f3f14387907ec94de4a3b9449665d9a308ea1bd45a2b16e85a`).
#[must_use]
pub fn select_status_line() -> &'static str {
    "전체 -> 전체 검색 결과입니다."
}

/// Pager caption `page/pages`: ten rows per page, formatted with the
/// exe's `%3d/%3d` (VA `0x645aa0`, `FUN_00447e70`), so each field is
/// right-aligned to width 3. The page index sits beside the count in
/// `dialog+0x6b4`/`+0x6b8`, and an empty table still names page 1
/// (fresh REA
/// `ev_4541e85029772c697cada8eedcd0e4efcf29459a236cd03bd77ed7053b6b8aa2`,
/// `ev_282cae2f7a98d7f3f14387907ec94de4a3b9449665d9a308ea1bd45a2b16e85a`).
#[must_use]
pub fn select_pager_caption(row_count: usize, page: usize) -> String {
    let pages = row_count.div_ceil(SELECT_VISIBLE_ROWS).max(1);
    let shown = page.saturating_add(1).min(pages);
    format!("{shown:>3}/{pages:>3}")
}

/// Status line after a search (exe banner `%s 검색 결과입니다.`,
/// VA `0x645a50`): names the column and the submitted text.
#[must_use]
pub fn select_search_status(field: SelectSearchField, query: &str) -> String {
    let column = match field {
        SelectSearchField::Title => "TITLE",
        SelectSearchField::Artist => "ARTIST",
    };
    format!("{column}: {query} SEARCH RESULT.")
}

/// Search-table click band (native pixels): first row top, row pitch,
/// visible rows, and the horizontal band the rows answer on. FILE
/// values — `IDC_BUTTON_DSMUSIC_EXTEND1..10` pair `Dialog_SelectMusic.bnd`
/// rects 3–12 (331,150)-(762,173), pitch 23 — kept as the click inverse
/// for [`select_row_hit`]; the painter reads the staged bands instead
/// ([`super::select_paint`]).
pub const SELECT_ROW_TOP: i32 = 150;
pub const SELECT_ROW_PITCH: i32 = 23;
pub const SELECT_VISIBLE_ROWS: usize = 10;
pub const SELECT_TABLE_LEFT: i32 = 344;
pub const SELECT_TABLE_WIDTH: u32 = 437;

/// Search-table row under a native-space click (`None` outside the
/// table band or past the staged rows). Inverse of the
/// [`SELECT_ROW_TOP`]/[`SELECT_ROW_PITCH`] bands; mouse clicks arrive
/// pre-mapped to native space. Only the first [`SELECT_VISIBLE_ROWS`]
/// rows answer.
#[must_use]
pub fn select_row_hit(x: i32, y: i32, row_count: usize) -> Option<usize> {
    let width = i32::try_from(SELECT_TABLE_WIDTH).unwrap_or(0);
    if !(SELECT_TABLE_LEFT..SELECT_TABLE_LEFT + width).contains(&x) {
        return None;
    }
    let slot = y - SELECT_ROW_TOP;
    if slot < 0 {
        return None;
    }
    let index = usize::try_from(slot / SELECT_ROW_PITCH).unwrap_or(usize::MAX);
    (index < row_count.min(SELECT_VISIBLE_ROWS)).then_some(index)
}

/// Chosung grid geometry counted from staged dialog placements: the
/// INDEX-button inventory (`IDC_BUTTON_DSMUSIC_SERACH_INDEX*`,
/// ordinals 87–128 of `Dialog_SelectMusic.bnd`) gives the row cell
/// counts and the x-pitch — both FILE per `docs/geometry-audit.md`,
/// and both proven against the genuine bind by the shots guard. The
/// INDEX buttons carry their own jamo/letter/word stamps, so the
/// painter draws no letters: this layout only feeds the inventory
/// proof.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectChosungLayout {
    /// INDEX buttons per grid row, top row first.
    pub row_cells: Vec<usize>,
    /// X pitch between adjacent cells (native pixels).
    pub pitch: i32,
}

/// Count the chosung grid from the staged INDEX buttons: group them
/// by rect top (row), sort each row left to right, and take the
/// smallest positive x-step as the pitch. `None` while no INDEX
/// button stages.
#[must_use]
pub fn select_chosung_layout(placements: &[ScenePlacement]) -> Option<SelectChosungLayout> {
    let index_rects = index_button_rects(placements);
    if index_rects.is_empty() {
        return None;
    }
    let rows = rows_by_top(index_rects);
    let pitch = rows.iter().filter_map(|row| row_pitch(row)).min()?;
    Some(SelectChosungLayout {
        row_cells: rows.iter().map(Vec::len).collect(),
        pitch,
    })
}

/// Rects of the staged chosung INDEX buttons (ordinals 87–128).
fn index_button_rects(placements: &[ScenePlacement]) -> Vec<Rect> {
    placements
        .iter()
        .filter(|placement| {
            let ordinal = (placement.code & 0xFFF).saturating_sub(1);
            (87..=128).contains(&ordinal)
        })
        .map(|placement| placement.rect)
        .collect()
}

/// Group row rects by their top edge, rows sorted top-to-bottom and
/// each row's rects sorted left-to-right.
fn rows_by_top(mut rects: Vec<Rect>) -> Vec<Vec<Rect>> {
    rects.sort_by_key(|rect| (rect.y, rect.x));
    let mut rows: Vec<Vec<Rect>> = Vec::new();
    for rect in rects {
        match rows.last_mut() {
            Some(row) if row[0].y == rect.y => row.push(rect),
            _ => rows.push(vec![rect]),
        }
    }
    rows
}

/// Smallest positive x-step between adjacent cells of one row.
fn row_pitch(row: &[Rect]) -> Option<i32> {
    row.windows(2)
        .map(|pair| pair[1].x - pair[0].x)
        .filter(|step| *step > 0)
        .min()
}

/// Catalog title for one song id (`None` for dead slots and unknown ids).
/// Dead-slot filtering matches [`music_shop_songs`]: only song entries resolve.
#[must_use]
pub fn waiting_song_title<'a>(entries: &'a [OjnListEntry<'a>], music_id: u16) -> Option<&'a str> {
    entries
        .iter()
        .find(|entry| is_waiting_song(entry, music_id))
        .map(|entry| entry.title.as_str())
}

/// Whether one catalog entry is the wanted waiting song.
fn is_waiting_song(entry: &OjnListEntry<'_>, music_id: u16) -> bool {
    entry.is_song() && entry.song_id == u32::from(music_id)
}

/// Equipped my-room rows in well-slot order. `FUN_004a3730` (VA
/// `0x4a3730`,
/// `ev_4ae39bcf9579e7153c467209ca34f67cf6a531d687bc3f62dd1b13e65ce7d8e3`,
/// `ev_283d26a304018e3c503052d803d6d09d7b518cd516d1b73592056b2daa5ddfd1`)
/// scans the equipment item words, looks up each record and stores the
/// item at the record byte `+0x18` when that byte is below 17; a later
/// entry for the same slot overwrites. It does not join by the
/// equipment-array ordinal.
#[must_use]
pub fn my_room_equipment<'a>(
    table: &'a AvatarItemTable,
    equipment: &[i32],
) -> Vec<ShopItemView<'a>> {
    let mut slots: [Option<&'a AvatarItemRow>; 17] = [None; 17];
    for id in equipment {
        let Some(item_id) = u32::try_from(*id).ok() else {
            continue;
        };
        if item_id == 0 {
            continue;
        }
        let Some(row) = avatar_item_by_id(table, item_id) else {
            continue;
        };
        let slot = usize::from(myroom_record_slot(row));
        if slot < slots.len() {
            slots[slot] = Some(row);
        }
    }
    slots.into_iter().flatten().map(shop_item_view).collect()
}

/// Borrow one equipped id as a shop view (`None` for zero/unknown ids).
fn equipped_item_view(table: &AvatarItemTable, id: i32) -> Option<ShopItemView<'_>> {
    let item_id = u32::try_from(id).ok()?;
    if item_id == 0 {
        return None;
    }
    avatar_item_by_id(table, item_id).map(shop_item_view)
}

/// My-room rows from fetched character data (`GetCharacterInfo`
/// 2001): the same record-byte `+0x18` join as [`my_room_equipment`],
/// in well-slot order.
#[must_use]
pub fn my_room_equipment_from_character<'a>(
    table: &'a AvatarItemTable,
    character: &CharacterInfo,
) -> Vec<ShopItemView<'a>> {
    my_room_equipment(table, &character.equipment)
}

/// Solo-mission difficulty band: one per `.ojn` level slot (the
/// lifecycle §12 HARD/NORMAL/EASY buttons; `FREE` picks any song).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlanetBand {
    /// Level slot 0.
    Easy,
    /// Level slot 1.
    Normal,
    /// Level slot 2.
    Hard,
}

impl PlanetBand {
    /// Button label (lifecycle §12).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Easy => "EASY",
            Self::Normal => "NORMAL",
            Self::Hard => "HARD",
        }
    }

    /// `.ojn` level slot this band plays.
    #[must_use]
    pub const fn level(self) -> usize {
        match self {
            Self::Easy => 0,
            Self::Normal => 1,
            Self::Hard => 2,
        }
    }

    /// Band for a `.ojn` level slot (`None` outside `0..3`).
    #[must_use]
    pub const fn of_level(level: usize) -> Option<Self> {
        match level {
            0 => Some(Self::Easy),
            1 => Some(Self::Normal),
            2 => Some(Self::Hard),
            _ => None,
        }
    }
}

/// Bands in button order (one per `.ojn` level slot).
pub const PLANET_BANDS: [PlanetBand; OJN_LEVEL_COUNT] =
    [PlanetBand::Easy, PlanetBand::Normal, PlanetBand::Hard];
/// Free-pick button label: the exe `TEXT FREE` (`0x1940000A`)
/// CP949 text is `튜토리얼` at file `0x247ad4` (VA `0x647ad4`); ASCII
/// `FREE` does not occur in the mapped image. Evidence:
/// `ev_757d22ecde9ec513a6272a4a8695bb82ee247c9e3943d816d65a81e3f59749bf`,
/// `ev_fae1e1b6e4c57c716460c1ab21e3c93b4f0bb5268f601041f3968b228ac6f6c1`.
pub const PLANET_FREE_LABEL: &str = "튜토리얼";

/// One planet mission: a song offered at one difficulty band.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanetMission<'a> {
    /// Difficulty band.
    pub band: PlanetBand,
    /// Song id.
    pub song_id: u32,
    /// Song title.
    pub title: &'a str,
}

/// Planet missions in song order, bands easy-first; empty without
/// catalog data.
#[must_use]
pub fn planet_missions<'a>(entries: &'a [OjnListEntry<'a>]) -> Vec<PlanetMission<'a>> {
    let mut missions = Vec::with_capacity(entries.len().saturating_mul(PLANET_BANDS.len()));
    for entry in entries.iter().filter(|entry| entry.is_song()) {
        for band in PLANET_BANDS {
            missions.push(PlanetMission {
                band,
                song_id: entry.song_id,
                title: &entry.title,
            });
        }
    }
    missions
}

/// Distinct catalog songs behind the planet board (dead slots filtered
/// out exactly like [`planet_missions`]): every band offers each song,
/// so this is also the per-band mission count.
#[must_use]
pub fn planet_song_count(entries: &[OjnListEntry<'_>]) -> usize {
    entries.iter().filter(|entry| entry.is_song()).count()
}

/// Planet missions for one band, in song order; empty without catalog
/// data. One band draws one third of [`planet_missions`].
#[must_use]
pub fn planet_missions_for_band<'a>(
    entries: &'a [OjnListEntry<'a>],
    band: PlanetBand,
) -> Vec<PlanetMission<'a>> {
    entries
        .iter()
        .filter(|entry| entry.is_song())
        .map(|entry| mission_for_band(entry, band))
        .collect()
}

/// Offer one catalog song at one band.
fn mission_for_band<'a>(entry: &'a OjnListEntry<'a>, band: PlanetBand) -> PlanetMission<'a> {
    PlanetMission {
        band,
        song_id: entry.song_id,
        title: &entry.title,
    }
}

/// One band plus its mission count: every band offers the whole catalog,
/// so each count equals [`planet_song_count`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanetBandCensus {
    /// Difficulty band.
    pub band: PlanetBand,
    /// Missions offered at this band.
    pub song_count: usize,
}

/// Per-band mission counts in button order ([`PLANET_BANDS`]).
#[must_use]
pub fn planet_band_census(entries: &[OjnListEntry<'_>]) -> [PlanetBandCensus; OJN_LEVEL_COUNT] {
    let song_count = planet_song_count(entries);
    PLANET_BANDS.map(|band| PlanetBandCensus { band, song_count })
}

/// Band button caption with its mission count (`EASY (12)`).
#[must_use]
pub fn planet_band_caption(census: &PlanetBandCensus) -> String {
    format!("{} ({})", census.band.name(), census.song_count)
}

/// Free-pick caption over the whole catalog (`튜토리얼 (12)`): the
/// exe `TEXT FREE` label is [`PLANET_FREE_LABEL`] and takes any song
/// at any band, so the count is the full catalog, never one band.
#[must_use]
pub fn planet_free_caption(song_count: usize) -> String {
    format!("{PLANET_FREE_LABEL} ({song_count})")
}

/// One clickable board element of the planet scene. Only the five
/// difficulty/mode buttons resolve here (fully pinned `.bnd`
/// geometry); the MENU discs and promotion cells resolve through
/// the control-code dispatch table ([`planet_action_at`]) instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanetHit {
    /// HARD button (`신의손`).
    Hard,
    /// NORMAL button (`고수손`).
    Normal,
    /// EASY button (`사람손`).
    Easy,
    /// FREE button (tutorial, backend never wired — P0).
    Free,
    /// DRUM button (quest, backend never wired — P0).
    Drum,
}

impl PlanetHit {
    /// Selectable difficulty band behind this hit (`FREE`/`DRUM` name
    /// no band — their backends were never wired, P0).
    #[must_use]
    pub const fn band(self) -> Option<PlanetBand> {
        match self {
            Self::Hard => Some(PlanetBand::Hard),
            Self::Normal => Some(PlanetBand::Normal),
            Self::Easy => Some(PlanetBand::Easy),
            Self::Free | Self::Drum => None,
        }
    }
}

/// HARD button rect, pinned by the `State_Planet.bnd` walk (rect 1:
/// (313,32)-(459,144); `docs/planet.md`). The buttons do NOT run
/// left-to-right in file order — HARD sits center.
pub const PLANET_HARD_RECT: Rect = Rect {
    x: 313,
    y: 32,
    w: 146,
    h: 112,
};
/// NORMAL button rect, pinned by the `.bnd` walk (rect 2).
pub const PLANET_NORMAL_RECT: Rect = Rect {
    x: 206,
    y: 32,
    w: 99,
    h: 112,
};
/// EASY button rect, pinned by the `.bnd` walk (rect 3).
pub const PLANET_EASY_RECT: Rect = Rect {
    x: 87,
    y: 32,
    w: 99,
    h: 112,
};
/// FREE button rect, pinned by the `.bnd` walk (rect 4).
pub const PLANET_FREE_RECT: Rect = Rect {
    x: 614,
    y: 32,
    w: 99,
    h: 112,
};
/// DRUM button rect, pinned by the `.bnd` walk (rect 5).
pub const PLANET_DRUM_RECT: Rect = Rect {
    x: 510,
    y: 32,
    w: 99,
    h: 112,
};

/// Pinned button rect of one selectable band.
#[must_use]
pub const fn planet_band_rect(band: PlanetBand) -> Rect {
    match band {
        PlanetBand::Hard => PLANET_HARD_RECT,
        PlanetBand::Normal => PLANET_NORMAL_RECT,
        PlanetBand::Easy => PLANET_EASY_RECT,
    }
}

/// Hover plate-band width/height (native px): the Wine sweep measures
/// the same 84x18 revealed band on all three lit emblems
/// (`docs/hover.md` changed-pixel bboxes 94,44-178,62 /
/// 213,44-297,62 / 343,44-427,62). Sweep-measured rendering shape —
/// the `.bnd` carries no plate rect — so the position always rides
/// the staged button rect below, never a board-absolute literal.
const EMBLEM_PLATE_W: u32 = 84;
const EMBLEM_PLATE_H: u32 = 18;
/// Plate-band top inset below the staged button top (native px):
/// sweep-measured, same on all three lit emblems (`docs/hover.md`).
const EMBLEM_PLATE_INSET_Y: i32 = 12;
/// Plate-band left inset inside the staged button (native px):
/// sweep-measured per family width (`docs/hover.md`): the 99-wide
/// EASY/NORMAL buttons reveal the band 7 px in, the 146-wide HARD
/// button 30 px in.
const EMBLEM_PLATE_INSET_X: i32 = 7;
const EMBLEM_PLATE_INSET_X_WIDE: i32 = 30;

/// Hover plate band of one lit emblem family: the sweep-measured
/// plate shape laid over the staged button rect (parsed `.bnd` by
/// control code — the rect position is archive geometry, only the
/// intra-button shape above is measured). QUEST/TUTORIAL are not
/// bands (their plates stay static, `docs/hover.md`).
#[must_use]
pub fn planet_plate_clip(button: &Rect, band: PlanetBand) -> Rect {
    let inset_x = match band {
        PlanetBand::Easy | PlanetBand::Normal => EMBLEM_PLATE_INSET_X,
        PlanetBand::Hard => EMBLEM_PLATE_INSET_X_WIDE,
    };
    Rect {
        x: button.x + inset_x,
        y: button.y + EMBLEM_PLATE_INSET_Y,
        w: EMBLEM_PLATE_W,
        h: EMBLEM_PLATE_H,
    }
}

/// Board element under native pixel (`x`, `y`): the pinned `.bnd`
/// button rects, right/bottom edges exclusive (`rect_hit`). `None`
/// everywhere else — MENU discs and promotion cells resolve through
/// [`planet_action_at`], never here.
#[must_use]
pub fn planet_hit(x: i32, y: i32) -> Option<PlanetHit> {
    for (rect, hit) in [
        (PLANET_HARD_RECT, PlanetHit::Hard),
        (PLANET_NORMAL_RECT, PlanetHit::Normal),
        (PLANET_EASY_RECT, PlanetHit::Easy),
        (PLANET_FREE_RECT, PlanetHit::Free),
        (PLANET_DRUM_RECT, PlanetHit::Drum),
    ] {
        if super::paint::rect_hit(&rect, x, y) {
            return Some(hit);
        }
    }
    None
}

/// Live difficulty selection on the planet board. `None` until the
/// player picks a band; `FREE`/`DRUM` clicks never change it (their
/// backends were never wired — P0 in `docs/parity/planet.md`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlanetSelection {
    band: Option<PlanetBand>,
}

impl PlanetSelection {
    /// No pick yet.
    #[must_use]
    pub const fn new() -> Self {
        Self { band: None }
    }

    /// Picked difficulty band, if any.
    #[must_use]
    pub const fn band(self) -> Option<PlanetBand> {
        self.band
    }

    /// Board click at native pixel (`x`, `y`). HARD/NORMAL/EASY record
    /// the pick; FREE/DRUM hit their pinned rects but stay unbound and
    /// change nothing (P0). Returns the hit (`None` outside every
    /// pinned rect).
    pub fn click(&mut self, x: i32, y: i32) -> Option<PlanetHit> {
        let hit = planet_hit(x, y)?;
        if let Some(band) = hit.band() {
            self.band = Some(band);
        }
        Some(hit)
    }

    /// Record a family pick without hit-testing: the dispatch-table
    /// path ([`planet_action_at`]) already resolved the control, so
    /// the game records the band the action names. `FREE`/`DRUM`
    /// never reach here (their action carries no band — P0).
    pub fn select_band(&mut self, band: PlanetBand) {
        self.band = Some(band);
    }
}

/// Planet board control codes (`ControlList_Interface.txt`
/// `STATE_PLANET`, lines 790–805): the five emblem buttons
/// (`0X19201002..06`), the promotion cells (`0X1920000D..0F` —
/// dispatch, carousel semantics OPEN), and the MENU-bar EXIT/OPTION discs
/// (`0X19200010`/`0X19200011`, art `Planet_Btn_Exit.ojs` /
/// `Planet_Btn_Option.ojs`).
pub const PLANET_BUTTON_HARD_CODE: u32 = 0x1920_1002;
/// NORMAL emblem button code (above).
pub const PLANET_BUTTON_NORMAL_CODE: u32 = 0x1920_1003;
/// EASY emblem button code (above).
pub const PLANET_BUTTON_EASY_CODE: u32 = 0x1920_1004;
/// FREE emblem button code (tutorial, backend never wired — P0).
pub const PLANET_BUTTON_FREE_CODE: u32 = 0x1920_1005;
/// DRUM emblem button code (quest, backend never wired — P0).
pub const PLANET_BUTTON_DRUM_CODE: u32 = 0x1920_1006;
/// Promotion carousel LEFT cell code: steps the banner back (exe
/// handler VA `0x48e0eb`, wrap — `docs/planet.md`). Pinned rect rect 12 (353,511)-(379,535) via ordinal
/// `(code & 0xFFF) − 1` — geometry rides staged placements only
/// (ADR-0003: no fallback literals), never this constant.
pub const PLANET_PROMO_LEFT_CODE: u32 = 0x1920_000D;
/// Promotion carousel STOP cell code: halts the banner rotation
/// (press records; semantics OPEN as above). `0X1920C00F`
/// (`IDC_BUTTON_SPLANET_PROMOTION_PLAYSTOP`,
/// `Planet_Btn_Promotion_PlayStop.ojs`): the `0xC` bit matters —
/// `0X1920000E` is the RIGHT cell, so the old `0x...0E` value
/// crossed the two cells (`docs/hover.md`, `docs/planet.md`).
/// Pinned rect rect 14 (387,511)-(413,535) via ordinal
/// `(code & 0xFFF) − 1` (`0xF − 1 = 14`); geometry rides staged
/// placements only.
pub const PLANET_PROMO_STOP_CODE: u32 = 0x1920_C00F;
/// Promotion carousel RIGHT cell code: steps the banner forward
/// (press records; semantics OPEN as above). `0X1920000E`
/// (`IDC_BUTTON_SPLANET_PROMOTION_RIGHT`): the old `0x...0F` value
/// named a code the block never declares (`docs/planet.md`).
/// Pinned rect rect 13 (421,511)-(447,535); geometry rides staged
/// placements only.
pub const PLANET_PROMO_RIGHT_CODE: u32 = 0x1920_000E;
/// Power disc code: opens the quit-confirm popup (capture-pinned,
/// `docs/planet.md` "Real board structure"; message + OK/CANCEL in
/// [`QUIT_MESSAGE_CP949`]).
pub const PLANET_EXIT_CODE: u32 = 0x1920_0010;
/// Gear disc code: opens the options dialog (live-pinned: the gear
/// opens the 옵션 dialog and Escape closes it, `docs/wine-boot.md`
/// input probes; the first-open tab stays OPEN below).
pub const PLANET_OPTION_CODE: u32 = 0x1920_0011;
/// HARD caption code (`IDC_TEXT_SPLANET_HARD`).
pub const PLANET_TEXT_HARD_CODE: u32 = 0x1940_0007;
/// NORMAL caption code (`IDC_TEXT_SPLANET_NORMAL`).
pub const PLANET_TEXT_NORMAL_CODE: u32 = 0x1940_0008;
/// EASY caption code (`IDC_TEXT_SPLANET_EASY`).
pub const PLANET_TEXT_EASY_CODE: u32 = 0x1940_0009;
/// FREE caption code (`IDC_TEXT_SPLANET_FREE`).
pub const PLANET_TEXT_FREE_CODE: u32 = 0x1940_000A;
/// DRUM caption code (`IDC_TEXT_SPLANET_DRUM`).
pub const PLANET_TEXT_DRUM_CODE: u32 = 0x1940_000B;

/// Promotion banner image code: `IDC_IMAGE_SPLANET_PROMOTION`
/// (`Planet_Promotion.ojs`, three raw 701x333 records sharing the
/// (49,163) anchor — the three carousel frames). Pinned by the
/// archive (`ControlList_Interface.txt` STATE_PLANET) and the exe's
/// single immediate push (file `0x8de2d`, VA `0x48de2d`, the Planet
/// state mount: control handle to `dialog+0x84`). Geometry rides
/// staged placements only (owner rule `f38f3`), never this constant.
pub const PLANET_PROMO_IMAGE_CODE: u32 = 0x1950_000C;
/// Carousel rotation period in milliseconds: the exe's per-frame
/// tick (VA `0x48e3b0`) advances one banner frame per `0xBB8` (3000)
/// elapsed milliseconds (push at file `0x8d3d0`, VA `0x48d3d0`)
/// while the rotation flag (`this+0x90`) is set, then repaints
/// through the refresh arm (VA `0x48e4b0`). The shell core carries
/// no wall clock, so the cadence gate lives in the clocked paint
/// path — see [`PlanetPromoCarousel::step_forward`] and
/// `ScreenGame::tick_planet_promo_at`, pulsed by the windowed
/// heartbeat — keeping the core deterministic on frame time.
pub const PLANET_PROMO_TICK_MS: u32 = 3000;
/// One pressed promotion-carousel cell: which banner control
/// answered the click (LEFT steps back, STOP halts rotation,
/// RIGHT steps forward — the carousel arms are exe-pinned,
/// `docs/planet.md`). Geometry never lives here: it rides the
/// staged `.bnd` placements (owner rule `f38f3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanetPromo {
    /// LEFT cell (`0X1920000D`, rect 12).
    Left,
    /// PLAYSTOP cell (`0X1920C00F`, rect 14).
    Stop,
    /// RIGHT cell (`0X1920000E`, rect 13).
    Right,
}

/// Promotion-carousel state: the 1-based banner frame plus the
/// rotation flag (exe `CStatePlanet` words `this+0x80`/`this+0x90`,
/// `docs/planet.md`). Boot opens on frame 1 with rotation enabled
/// (constructor VAs `0x48dc4c`/`0x48dc8c`); the staged banner body
/// supplies the frame count (`Planet_Promotion.ojs` carries three
/// frames). Frame/flag words are `u32`/bool here — the exe words
/// are read by comparison only, never by address width.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanetPromoCarousel {
    /// Visible banner frame, 1-based (exe `this+0x80`).
    index: u32,
    /// Rotation enabled (exe `this+0x90` nonzero).
    spinning: bool,
}

/// Boot state (first banner, rotation on) is the default: a fresh
/// carousel is a booted board.
impl Default for PlanetPromoCarousel {
    fn default() -> Self {
        Self::new()
    }
}

impl PlanetPromoCarousel {
    /// Boot state: first banner, rotation on.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            index: 1,
            spinning: true,
        }
    }

    /// Visible banner frame, 1-based.
    #[must_use]
    pub const fn index(self) -> u32 {
        self.index
    }

    /// Whether the rotation tick advances the banner.
    #[must_use]
    pub const fn spinning(self) -> bool {
        self.spinning
    }

    /// LEFT arm (VA `0x48e0eb`): one frame back, wrapping frame 1
    /// to the last frame. With no staged frames the wrap lands on
    /// 0 and paints nothing (the exe skips its refresh with no
    /// image control mounted).
    pub fn step_back(&mut self, frames: u32) {
        if self.index <= 1 {
            self.index = frames;
        } else {
            self.index -= 1;
        }
    }

    /// RIGHT arm and rotation-tick arm (VAs `0x48e13c`/`0x48e3b0`):
    /// one frame forward, wrapping the last frame to the first.
    pub fn step_forward(&mut self, frames: u32) {
        if self.index >= frames {
            self.index = 1;
        } else {
            self.index += 1;
        }
    }

    /// PLAYSTOP arm (VA `0x48e190`): toggles rotation `0 <-> 1`
    /// with no immediate repaint (the tick reads the flag).
    pub fn toggle(&mut self) {
        self.spinning = !self.spinning;
    }
}

/// One planet-board action: the control-code → action dispatch
/// table's output ([`planet_action_for_code`]). Board input routes
/// here, never through per-button literals at the call site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanetAction {
    /// Emblem pressed: `Some(band)` for the lit families
    /// (HARD/NORMAL/EASY — family pick), `None` for the dimmed
    /// QUEST/TUTORIAL emblems (unbound, P0: no backend ever
    /// existed, the pick changes nothing).
    Emblem {
        /// Family band, or `None` for the unbound emblems.
        band: Option<PlanetBand>,
    },
    /// Promotion-carousel cell pressed: the press records (see
    /// [`PlanetPromo`]) and drives the carousel (see
    /// [`PlanetPromoCarousel`]).
    Promo {
        /// Which banner control answered the click.
        cell: PlanetPromo,
    },
    /// Power disc: open the quit-confirm popup.
    QuitConfirm,
    /// Gear disc: open the options dialog.
    OptionsDialog,
}

/// Action for one planet control code (`None` for every other
/// code: BACK, self — the promo arms name their cell and drive the
/// carousel, `docs/planet.md`). The emblem arm is the
/// family-select half of the exe handler (E1,
/// `docs/overnight-evidence/e1-channel-dialog-trigger.md`:
/// family-index write + reconnect); the dialog-open half is the
/// shell's OPEN stand-in link (see `ScreenGame::click_planet`).
#[must_use]
pub const fn planet_action_for_code(code: u32) -> Option<PlanetAction> {
    match code {
        PLANET_BUTTON_HARD_CODE => Some(PlanetAction::Emblem {
            band: Some(PlanetBand::Hard),
        }),
        PLANET_BUTTON_NORMAL_CODE => Some(PlanetAction::Emblem {
            band: Some(PlanetBand::Normal),
        }),
        PLANET_BUTTON_EASY_CODE => Some(PlanetAction::Emblem {
            band: Some(PlanetBand::Easy),
        }),
        PLANET_BUTTON_FREE_CODE | PLANET_BUTTON_DRUM_CODE => {
            Some(PlanetAction::Emblem { band: None })
        }
        PLANET_EXIT_CODE => Some(PlanetAction::QuitConfirm),
        PLANET_OPTION_CODE => Some(PlanetAction::OptionsDialog),
        PLANET_PROMO_LEFT_CODE => Some(PlanetAction::Promo {
            cell: PlanetPromo::Left,
        }),
        PLANET_PROMO_STOP_CODE => Some(PlanetAction::Promo {
            cell: PlanetPromo::Stop,
        }),
        PLANET_PROMO_RIGHT_CODE => Some(PlanetAction::Promo {
            cell: PlanetPromo::Right,
        }),
        _ => None,
    }
}

/// EXIT disc rect, pinned by the `State_Planet.bnd` walk (rect 15:
/// (750,561)-(788,599); `docs/planet.md` ordinal pairing). The
/// S0.3 plan's "bnd rect 26" cannot exist: the bind file carries
/// 17 rects (0..16), and ordinal `(code & 0xFFF) − 1` pairs EXIT
/// (`0X19200010`) to rect 15 and OPTION (`0X19200011`) to rect 16
/// — both rects verified against the shipped bytes 2026-11-10.
pub const PLANET_EXIT_RECT: Rect = Rect {
    x: 750,
    y: 561,
    w: 38,
    h: 38,
};
/// OPTION disc rect, pinned by the `.bnd` walk (rect 16:
/// (710,561)-(748,599); `docs/planet.md`; see [`PLANET_EXIT_RECT`]
/// for the rect-26 correction).
pub const PLANET_OPTION_RECT: Rect = Rect {
    x: 710,
    y: 561,
    w: 38,
    h: 38,
};

/// Board action under native pixel (`x`, `y`): staged `.bnd`
/// rects first (the placement whose code dispatches and whose
/// rect contains the point), the pinned rect table when nothing
/// is staged (art-less parity, like [`planet_hit`]). `None`
/// everywhere else — promotion cells resolve through staged
/// placements only (no fallback literals, ADR-0003), so unstaged
/// promo clicks land nowhere.
#[must_use]
pub fn planet_action_at(placements: &[ScenePlacement], x: i32, y: i32) -> Option<PlanetAction> {
    planet_control_code_at(placements, x, y).and_then(planet_action_for_code)
}

/// Board control code under native pixel (APIs above), using the same
/// staged-first / pinned-rect fallback order as [`planet_action_at`].
#[must_use]
pub fn planet_control_code_at(placements: &[ScenePlacement], x: i32, y: i32) -> Option<u32> {
    placements
        .iter()
        .find_map(|placed| {
            planet_action_for_code(placed.code)
                .filter(|_| super::paint::rect_hit(&placed.rect, x, y))
                .map(|_| placed.code)
        })
        .or_else(|| planet_control_code_fallback_at(x, y))
}

/// Five-family index `DAT_0076fc38` that the Planet handler stores for
/// one emblem code (`FUN_0048e280`, VA `0x48e280`, file `0x48e280`):
/// the code minus `0x19201002`, covering HARD `0` through DRUM `4`.
/// `None` for every other control.
#[must_use]
pub const fn planet_family_index_for_code(code: u32) -> Option<u8> {
    match code.wrapping_sub(PLANET_BUTTON_HARD_CODE) {
        index @ 0..=4 => Some(index as u8),
        _ => None,
    }
}

/// Fallback arm of [`planet_control_code_at`]: the pinned `.bnd` rects
/// (buttons from [`PLANET_HARD_RECT`]/kin, discs from
/// [`PLANET_EXIT_RECT`]/[`PLANET_OPTION_RECT`]) for stages without
/// placements. The values are the parsed bind rects verbatim (the
/// audit-DONE pattern); staged art always wins when present.
fn planet_control_code_fallback_at(x: i32, y: i32) -> Option<u32> {
    for (rect, code) in [
        (PLANET_HARD_RECT, PLANET_BUTTON_HARD_CODE),
        (PLANET_NORMAL_RECT, PLANET_BUTTON_NORMAL_CODE),
        (PLANET_EASY_RECT, PLANET_BUTTON_EASY_CODE),
        (PLANET_FREE_RECT, PLANET_BUTTON_FREE_CODE),
        (PLANET_DRUM_RECT, PLANET_BUTTON_DRUM_CODE),
        (PLANET_EXIT_RECT, PLANET_EXIT_CODE),
        (PLANET_OPTION_RECT, PLANET_OPTION_CODE),
    ] {
        if super::paint::rect_hit(&rect, x, y) {
            return Some(code);
        }
    }
    None
}

/// One emblem caption: the `TEXT` control code plus its runtime
/// string (CP949 bytes, decoded through `o2jam-text`). The five
/// strings ship composed in the exe (`docs/planet.md` "Emblem
/// caption strings EXE-PINNED"); positions ride the staged
/// `.bnd` rects (ordinals 6..10), never literals here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanetCaption {
    /// `TEXT` control code (`0X19400007..0B`).
    pub code: u32,
    /// Runtime string, CP949 bytes.
    pub cp949: &'static [u8],
}

/// Emblem captions in code order (HARD, NORMAL, EASY, FREE, DRUM):
/// `신의손 (고급)` at file `0x247b00` (VA `0x647b00`),
/// `고수손 (중급)` at `0x247af0`, `사람손 (초급)` at `0x247ae0`,
/// `튜토리얼` at `0x247ad4`, `퀘스트` at `0x247acc` (all
/// `docs/planet.md`). Bytes are the CP949 encodings of those
/// strings (decoded and asserted in the side tests).
pub const PLANET_CAPTIONS: [PlanetCaption; 5] = [
    PlanetCaption {
        code: PLANET_TEXT_HARD_CODE,
        cp949: &[
            0xBD, 0xC5, 0xC0, 0xC7, 0xBC, 0xD5, 0x20, 0x28, 0xB0, 0xED, 0xB1, 0xDE, 0x29,
        ],
    },
    PlanetCaption {
        code: PLANET_TEXT_NORMAL_CODE,
        cp949: &[
            0xB0, 0xED, 0xBC, 0xF6, 0xBC, 0xD5, 0x20, 0x28, 0xC1, 0xDF, 0xB1, 0xDE, 0x29,
        ],
    },
    PlanetCaption {
        code: PLANET_TEXT_EASY_CODE,
        cp949: &[
            0xBB, 0xE7, 0xB6, 0xF7, 0xBC, 0xD5, 0x20, 0x28, 0xC3, 0xCA, 0xB1, 0xDE, 0x29,
        ],
    },
    PlanetCaption {
        code: PLANET_TEXT_FREE_CODE,
        cp949: &[0xC6, 0xA9, 0xC5, 0xE4, 0xB8, 0xAE, 0xBE, 0xF3],
    },
    PlanetCaption {
        code: PLANET_TEXT_DRUM_CODE,
        cp949: &[0xC4, 0xF9, 0xBD, 0xBA, 0xC6, 0xAE],
    },
];

/// Caption for one `TEXT` control code (`None` for every other
/// code). The painter looks the code up in the staged placements
/// to find its `.bnd` rect — geometry only ever comes from the
/// parsed bind file (owner rule `f38f3`).
#[must_use]
pub const fn planet_caption_for_code(code: u32) -> Option<PlanetCaption> {
    let mut index = 0;
    while index < PLANET_CAPTIONS.len() {
        let caption = PLANET_CAPTIONS[index];
        if caption.code == code {
            return Some(caption);
        }
        index += 1;
    }
    None
}

/// Options-dialog tab: one per `Dialog_Option_*` block
/// (`ControlList_Interface.txt`; the blocks name each other's
/// tab buttons for switching). The gear opens the dialog
/// (live-pinned, `docs/wine-boot.md`) on the Sound sheet
/// (b3/b4 exe captures; see [`PLANET_OPTION_FIRST_TAB`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanetOptionTab {
    /// Key bindings (`DIALOG_OPTION_KEY`, line 1242).
    Key,
    /// Sound sliders (`DIALOG_OPTION_SOUND`, line 1281).
    Sound,
    /// Game effects (`DIALOG_OPTION_GAME`, line 1611).
    Game,
}

impl PlanetOptionTab {
    /// `ControlList` block for this tab.
    #[must_use]
    pub const fn block_name(self) -> &'static str {
        match self {
            Self::Key => "DIALOG_OPTION_KEY",
            Self::Sound => "DIALOG_OPTION_SOUND",
            Self::Game => "DIALOG_OPTION_GAME",
        }
    }

    /// `.bnd` layout file for this tab.
    #[must_use]
    pub const fn bind_file(self) -> &'static str {
        match self {
            Self::Key => "Dialog_Option_Key.bnd",
            Self::Sound => "Dialog_Option_Sound.bnd",
            Self::Game => "Dialog_Option_Game.bnd",
        }
    }

    /// Dialog EXIT code for this tab (`Option_Exit.ojs` buttons:
    /// `0X25200017` / `0X26200012` / `0X2F20000F`, lines 1274 /
    /// 1302 / 1629). Pressing it closes the dialog without saving
    /// (Escape closes it too — live-pinned, `docs/wine-boot.md`);
    /// the tab SAVE button commits to `option.ini`.
    #[must_use]
    pub const fn exit_code(self) -> u32 {
        match self {
            Self::Key => 0x2520_0017,
            Self::Sound => 0x2620_0012,
            Self::Game => 0x2F20_000F,
        }
    }

    /// Dialog SAVE code for this tab (`Option_Save.ojs` buttons:
    /// `0X25200016` / `0X26200011` / `0X2F20000E`). Pressing it
    /// persists the settings beside the install root (the write
    /// path mirrors the exe `WritePrivateProfileStringA` writers —
    /// same section/key/file names, decimal ints).
    #[must_use]
    pub const fn save_code(self) -> u32 {
        match self {
            Self::Key => 0x2520_0016,
            Self::Sound => 0x2620_0011,
            Self::Game => 0x2F20_000E,
        }
    }

    /// Dialog DEFAULT code for this tab (`Option_Default.ojs`
    /// buttons: `0X25200015` / `0X26200010` / `0X2F20000D`).
    /// Pressing it restores the exe defaults for the tab's keys.
    #[must_use]
    pub const fn default_code(self) -> u32 {
        match self {
            Self::Key => 0x2520_0015,
            Self::Sound => 0x2620_0010,
            Self::Game => 0x2F20_000D,
        }
    }

    /// Tab-switch code this tab answers (`SOUNDSET`/`GAMESET` /
    /// `KEYSET` buttons, spriteless entries riding their `.bnd`
    /// rects): the switched-to tab for `code`, if this tab owns it.
    #[must_use]
    pub const fn switch_tab(self, code: u32) -> Option<PlanetOptionTab> {
        match (self, code) {
            (Self::Key, OPTION_KEY_SOUNDSET) => Some(PlanetOptionTab::Sound),
            (Self::Key, OPTION_KEY_GAMESET) => Some(PlanetOptionTab::Game),
            (Self::Sound, OPTION_SOUND_KEYSET) => Some(PlanetOptionTab::Key),
            (Self::Sound, OPTION_SOUND_GAMESET) => Some(PlanetOptionTab::Game),
            (Self::Game, OPTION_GAME_KEYSET) => Some(PlanetOptionTab::Key),
            (Self::Game, OPTION_GAME_SOUNDSET) => Some(PlanetOptionTab::Sound),
            _ => None,
        }
    }
}

/// Key-tab `SOUNDSET` switch code (`IDC_BUTTON_DOPTION_SOUNDSET`).
pub const OPTION_KEY_SOUNDSET: u32 = 0x2560_0018;
/// Key-tab `GAMESET` switch code (`IDC_BUTTON_DOPTION_GAMESET`).
pub const OPTION_KEY_GAMESET: u32 = 0x2560_0019;
/// Sound-tab `KEYSET` switch code (`IDC_IMAGE_DOPTIONSOUND_KEYSET`).
pub const OPTION_SOUND_KEYSET: u32 = 0x2660_000E;
/// Sound-tab `GAMESET` switch code (`IDC_IMAGE_DOPTIONSOUND_GAMESET`).
pub const OPTION_SOUND_GAMESET: u32 = 0x2660_000F;
/// Game-tab `KEYSET` switch code (`IDC_BUTTON_DOPTIONGAME_KEYSET`).
pub const OPTION_GAME_KEYSET: u32 = 0x2F60_0010;
/// Game-tab `SOUNDSET` switch code (`IDC_BUTTON_DOPTIONGAME_SOUNDSET`).
pub const OPTION_GAME_SOUNDSET: u32 = 0x2F60_0011;

/// Key-tab lane buttons `KEY1..KEY7` (`IDC_BUTTON_DOPTION_KEY1..7`,
/// codes `0X2520900C..12`): click arms the lane for rebind, the
/// next mapped key press becomes the lane's key.
pub const OPTION_KEY_LANE_FIRST: u32 = 0x2520_900C;
/// Key-tab 3-key lane buttons (`IDC_BUTTON_DOPTION_3KEY_1..4`,
/// codes `0X25209008..0B`): arm lanes 0..3 the same way
/// (the 3-key lane mapping itself stays OPEN).
pub const OPTION_KEY_3KEY_FIRST: u32 = 0x2520_9008;
/// Key-tab 3-key button (`IDC_BUTTON_DOPTION_3KEY`).
pub const OPTION_KEY_3KEY_MODE: u32 = 0x2520_1003;
/// Key-tab 7-key button (`IDC_BUTTON_DOPTION_7KEY`).
pub const OPTION_KEY_7KEY_MODE: u32 = 0x2520_1004;
/// Key-tab key-test checkbox (`IDC_BUTTON_DOPTION_KEYTEST`).
pub const OPTION_KEY_TEST: u32 = 0x2520_A005;

/// Sound-tab slider codes (`IDC_BUTTON_DOPTIONSOUND_*`): each pair
/// steps its volume down/up by the exe-pinned 4 (`0x43bf30`).
pub const OPTION_SOUND_BG_MUSIC_DOWN: u32 = 0x2620_0002;
/// Sound-tab slider codes (see [`OPTION_SOUND_BG_MUSIC_DOWN`]).
pub const OPTION_SOUND_BG_MUSIC_UP: u32 = 0x2620_0003;
/// Sound-tab slider codes (see [`OPTION_SOUND_BG_MUSIC_DOWN`]).
pub const OPTION_SOUND_BG_EFFECT_DOWN: u32 = 0x2620_0004;
/// Sound-tab slider codes (see [`OPTION_SOUND_BG_MUSIC_DOWN`]).
pub const OPTION_SOUND_BG_EFFECT_UP: u32 = 0x2620_0005;
/// Sound-tab slider codes (see [`OPTION_SOUND_BG_MUSIC_DOWN`]).
pub const OPTION_SOUND_GAME_MUSIC_DOWN: u32 = 0x2620_0006;
/// Sound-tab slider codes (see [`OPTION_SOUND_BG_MUSIC_DOWN`]).
pub const OPTION_SOUND_GAME_MUSIC_UP: u32 = 0x2620_0007;
/// Sound-tab slider codes (see [`OPTION_SOUND_BG_MUSIC_DOWN`]).
pub const OPTION_SOUND_GAME_EFFECT_DOWN: u32 = 0x2620_0008;
/// Sound-tab slider codes (see [`OPTION_SOUND_BG_MUSIC_DOWN`]).
pub const OPTION_SOUND_GAME_EFFECT_UP: u32 = 0x2620_0009;

/// Game-tab effect arms (`IDC_BUTTON_DOPTIONGAME_EFFECTHIGH` /
/// `EFFECTNORMAL` / `EFFECTLOW`, codes `0X2F209002..04`):
/// in-memory selection, no ini key found (OPEN).
pub const OPTION_GAME_EFFECT_HIGH: u32 = 0x2F20_9002;
/// Game-tab effect arms (see [`OPTION_GAME_EFFECT_HIGH`]).
pub const OPTION_GAME_EFFECT_NORMAL: u32 = 0x2F20_9003;
/// Game-tab effect arms (see [`OPTION_GAME_EFFECT_LOW`]).
pub const OPTION_GAME_EFFECT_LOW: u32 = 0x2F20_9004;
/// Game-tab EQ Yes/No (`IDC_BUTTON_DOPTIONGAME_BLENDHALF_YES` /
/// `_NO`): Yes writes 1, No writes 0 (order ours-by-design).
pub const OPTION_GAME_BLEND_YES: u32 = 0x2F20_9005;
/// Game-tab EQ Yes/No (see [`OPTION_GAME_BLEND_YES`]).
pub const OPTION_GAME_BLEND_NO: u32 = 0x2F20_9006;
/// Game-tab note-shape buttons (`IDC_BUTTON_DOPTIONGAME_NOTETYPE1` /
/// `NOTETYPE2`): the dialog itself offers two arms only — value 2
/// stays a dead alias. Button→value order is ours-by-design.
pub const OPTION_GAME_NOTETYPE1: u32 = 0x2F20_9007;
/// Game-tab note-shape buttons (see [`OPTION_GAME_NOTETYPE1`]).
pub const OPTION_GAME_NOTETYPE2: u32 = 0x2F20_9008;
/// Game-tab guide buttons (`IDC_BUTTON_DOPTIONGAME_NOTEGUIDELONG` /
/// `MIDDLE` / `SHORT` / `NOUSE`): button→tail-value order is
/// ours-by-design (Long→3, Middle→2, Short→1, NoUse→0).
pub const OPTION_GAME_GUIDE_LONG: u32 = 0x2F20_9009;
/// Game-tab guide buttons (see [`OPTION_GAME_GUIDE_LONG`]).
pub const OPTION_GAME_GUIDE_MIDDLE: u32 = 0x2F20_900A;
/// Game-tab guide buttons (see [`OPTION_GAME_GUIDE_LONG`]).
pub const OPTION_GAME_GUIDE_SHORT: u32 = 0x2F20_900B;
/// Game-tab guide buttons (see [`OPTION_GAME_GUIDE_LONG`]).
pub const OPTION_GAME_GUIDE_NOUSE: u32 = 0x2F20_900C;
/// Game-tab window buttons (`IDC_BUTTON_DOPTIONGAME_MODEFULL` /
/// `MODEWIN`): Full→1, Win→2 (order ours-by-design; the `1`/`2`
/// arms drive the window apply at file `0x3a06c`).
pub const OPTION_GAME_MODE_FULL: u32 = 0x2F20_9014;
/// Game-tab window buttons (see [`OPTION_GAME_MODE_FULL`]).
pub const OPTION_GAME_MODE_WIN: u32 = 0x2F20_9015;
/// Game-tab long-note buttons
/// (`IDC_BUTTON_DOPTIONGAME_LONGNOTEMODE_USED` / `_NONE`):
/// Used writes 1, None writes 0 (the consumer tests `== 1`).
pub const OPTION_GAME_LONGNOTE_USED: u32 = 0x2F20_9016;
/// Game-tab long-note buttons (see [`OPTION_GAME_LONGNOTE_USED`]).
pub const OPTION_GAME_LONGNOTE_NONE: u32 = 0x2F20_9017;

/// First-open tab: the Sound slider sheet, pinned by the exe
/// b3/b4 gear captures (manifest sha256 `4f0428d0…` / `e2241ab5…`,
/// `options.png` `333f9bae…` / `6d17a781…`): both frames show
/// `배경음악 Vol`, `게임음악/효과음 Vol (F2/F1)`, `게임음악 Vol`,
/// `효과음 Vol` with DEFAULT/SAVE/EXIT. The former Key stand-in
/// (first in `ControlList_Interface.txt` file order) was refuted.
/// Tab switching rides the staged `KEYSET`/`SOUNDSET`/`GAMESET`
/// codes through their `.bnd` rects (no literals).
pub const PLANET_OPTION_FIRST_TAB: PlanetOptionTab = PlanetOptionTab::Sound;

/// Channel-list dialog block (`CDChannelInfo`; `ControlList_Interface.txt`
/// `DIALOG_CHANNEL_INFO`). Host State is Planet: the sheet opens over the
/// planet board. The hover bar (`Dialog_ChannelSelectBar.ojs`) is not a
/// block entry — the exe mounts it at the Dialog object (`+0x8C`) — so it
/// stays hand-staged and OPEN while this row stages the bound sheet.
/// Spelling keeps the in-archive `DIALOG_` prefix verbatim.
pub const CHANNEL_INFO_DIALOG_BLOCK: &str = "DIALOG_CHANNEL_INFO";
/// Quit-confirm dialog block: the `MESSAGE` popup the power disc
/// opens (OK/CANCEL, `docs/planet.md` + capture `exit-state.png`).
/// The block match (OK `0X22200002` / CANCEL `0X22200003` / message
/// `0X22400004` over `Dialog_Question1.ojs`) is the best-effort
/// art source; its mount mechanics stay exe-OPEN like the channel
/// dialog's (reference-measured, `docs/channel-fill.md` method).
pub const QUIT_DIALOG_BLOCK: &str = "DIALOG_QUESTION1";
/// Quit-confirm layout (4 rects).
pub const QUIT_DIALOG_BIND_FILE: &str = "Dialog_Question1.bnd";
/// Quit popup OK code (quits the client).
pub const QUIT_OK_CODE: u32 = 0x2220_0002;
/// Quit popup CANCEL code (back to the bare board).
pub const QUIT_CANCEL_CODE: u32 = 0x2220_0003;
/// Quit popup message TEXT code.
pub const QUIT_MESSAGE_CODE: u32 = 0x2240_0004;
/// Quit message string (CP949 bytes): `게임을 종료하시겠습니까?`
/// Exe bytes at file `0x247258` (VA `0x647258`, used by `0x5a5600`)
/// and duplicate at file `0x2472af`. Evidence:
/// `ev_1215eb0b9ff3146680c84b630c52cc4f66298743119c2249544dcbf66b4c4e51`,
/// `ev_cee8ee7391f397b72ca1b966ec78ca5ebecf7ea7b703d68180d0d4ad60d4b1a1`,
/// `ev_2f478569dee5b5fa170538a1e32715e23d7d52f47d1c2df8cf78ef4d47c4a074`.
pub const QUIT_MESSAGE_CP949: &[u8] = &[
    0xB0, 0xD4, 0xC0, 0xD3, 0xC0, 0xBB, 0x20, 0xC1, 0xBE, 0xB7, 0xE1, 0xC7, 0xCF, 0xBD, 0xC3, 0xB0,
    0xDA, 0xBD, 0xC0, 0xB4, 0xCF, 0xB1, 0xEE, 0x3F,
];

/// Information dialog block (`DIALOG_INFORMATION`, decl `0x03`,
/// `docs/file-formats/opi.md`): the one-OK message sheet the exe
/// posts before the Channel dialog when the relay is unavailable
/// (file `0x474eca`, VA `0x644d98`).
pub const INFORMATION_DIALOG_BLOCK: &str = "DIALOG_INFORMATION";
/// Information OK control code (`0X21200002`, `Dialog_Information.bnd`
/// rect 1 by code-ordinal pairing, `docs/bnd-semantics.md`).
pub const INFORMATION_OK_CODE: u32 = 0x2120_0002;
/// Information message TEXT control code (`0X21400003`, rect 2).
pub const INFORMATION_MESSAGE_CODE: u32 = 0x2140_0003;
/// Relay-unavailable notice, CP949 bytes at exe file `0x244d98`
/// (VA `0x644d98`, 89 B, NUL excluded): three lines, one OK in the
/// qualified capture `~/scratch/p244-capture` (manifest pinned in
/// `docs/parity/channel.md`, ticket #244). Own words: a network
/// problem enables NORMAL mode only and disables LIVE BATTLE.
pub const RELAY_DOWN_MESSAGE_CP949: &[u8] = &[
    0xB3, 0xD7, 0xC6, 0xAE, 0xBF, 0xF6, 0xC5, 0xA9, 0x20, 0xB0, 0xFC, 0xB7, 0xC3, 0x20, 0xB9, 0xAE,
    0xC1, 0xA6, 0xB0, 0xA1, 0x20, 0xB9, 0xDF, 0xBB, 0xFD, 0xC7, 0xCF, 0xBF, 0xA9, 0x20, 0x0A, 0x20,
    0x4E, 0x4F, 0x52, 0x4D, 0x41, 0x4C, 0x20, 0xB8, 0xF0, 0xB5, 0xE5, 0xB8, 0xB8, 0x20, 0xC8, 0xB0,
    0xBC, 0xBA, 0xC8, 0xAD, 0x20, 0xB5, 0xCB, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E, 0x20, 0x0A, 0x20, 0x20,
    0x28, 0x20, 0x4C, 0x49, 0x56, 0x45, 0x20, 0x42, 0x41, 0x54, 0x54, 0x4C, 0x45, 0x20, 0xC0, 0xCC,
    0xBF, 0xEB, 0x20, 0xBA, 0xD2, 0xB0, 0xA1, 0x20, 0x29,
];

/// Room-state no-response notice (`서버로 부터 응답이 없습니다.`),
/// CP949 bytes for the string at exe file `0x24d02c` (VA `0x64d02c`),
/// painted in the same Information sheet's TEXT rect by the watchdog
/// (file `0x158f8b`; `docs/captures/static-367/pin.md`, #367).
pub const NO_RESPONSE_MESSAGE_CP949: &[u8] = &[
    0xBC, 0xAD, 0xB9, 0xF6, 0xB7, 0xCE, 0x20, 0xBA, 0xCE, 0xC5, 0xCD, 0x20, 0xC0, 0xC0, 0xB4, 0xE4,
    0xC0, 0xCC, 0x20, 0xBE, 0xF8, 0xBD, 0xC0, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E,
];

/// Create-room dialog block (`CDCreateRoom`; `ControlList_Interface.txt`
/// `DIALOG_CREATEROOM`, decl `0x09`/`docs/file-formats/opi.md`).
pub const CREATE_ROOM_DIALOG_BLOCK: &str = "DIALOG_CREATEROOM";
/// Create-room layout (`Dialog_CreateRoom.bnd`, 9 rects).
pub const CREATE_ROOM_BIND_FILE: &str = "Dialog_CreateRoom.bnd";
/// Password-entry dialog block (`CDInputPassword`; `DIALOG_INPUTPASSWORD`).
pub const PASSWORD_DIALOG_BLOCK: &str = "DIALOG_INPUTPASSWORD";
/// Password-entry layout (`Dialog_Password.bnd`, 5 rects).
pub const PASSWORD_BIND_FILE: &str = "Dialog_Password.bnd";
/// Create-room CREATE control code (`0X24200002`).
pub const CREATE_ROOM_CREATE_CODE: u32 = 0x2420_0002;
/// Create-room CANCEL control code (`0X24200003`).
pub const CREATE_ROOM_CANCEL_CODE: u32 = 0x2420_0003;
/// Normal-mode toggle code (`0X2420B004`).
pub const CREATE_ROOM_NORMAL_MODE_CODE: u32 = 0x2420_B004;
/// Live-battle-mode toggle code (`0X2420B005`).
pub const CREATE_ROOM_LIVE_MODE_CODE: u32 = 0x2420_B005;
/// 3-key toggle code (`0X2420B006`).
pub const CREATE_ROOM_3KEY_MODE_CODE: u32 = 0x2420_B006;
/// 7-key toggle code (`0X2420B007`).
pub const CREATE_ROOM_7KEY_MODE_CODE: u32 = 0x2420_B007;
/// Title edit code (`0X24300008`).
pub const CREATE_ROOM_TITLE_CODE: u32 = 0x2430_0008;
/// Password edit code (`0X24300009`).
pub const CREATE_ROOM_PASSWORD_CODE: u32 = 0x2430_0009;
/// Room-create button code (`IDC_BUTTON_SROOM_CREATE`, `0X13200007`).
pub const ROOM_CREATE_BUTTON_CODE: u32 = 0x1320_0007;
/// Room-back button code (`IDC_BUTTON_SROOM_BACK`, `0X13200002`,
/// `Room_Back.ojs`): low word `0x002` pairs with `State_Room.bnd`
/// rect 1 (711,569)-(794,593) by code ordinal (never file order),
/// the backdrop `IDC_BACK_SROOM_1` taking rect 0.
pub const ROOM_BACK_BUTTON_CODE: u32 = 0x1320_0002;
/// Room-back button control id (`IDC_BUTTON_SROOM_BACK`).
pub const ROOM_BACK_BUTTON_ID: &str = "IDC_BUTTON_SROOM_BACK";
/// Room-option button code (`IDC_BUTTON_SROOM_OPTION`, `0X1320000B`,
/// `Room_Option.ojs`): low word `0x00B` pairs with `State_Room.bnd`
/// rect 10 (727,1)-(787,33) by code ordinal (never file order) —
/// the top-strip rect the exe's `0x548640` pairing rule
/// (dossier `ev_3a869bb7…`) assigns. `ControlList_Interface.txt`
/// slot 1595, `State_Room.bnd` slot 1349 in 7.55 `Interface1.opi`.
pub const ROOM_OPTION_BUTTON_CODE: u32 = 0x1320_000B;
/// Room-option button control id (`IDC_BUTTON_SROOM_OPTION`).
pub const ROOM_OPTION_BUTTON_ID: &str = "IDC_BUTTON_SROOM_OPTION";
/// Room top-tab side entries. Each low word pairs with its
/// `State_Room.bnd` rect through `(code & 0xFFF) - 1` (dossier
/// `ev_3a869bb7…`, owner rule `0c6c3`), never through file order:
/// `ITEMSHOP` rect 7 `(387,1)-(458,33)`, `MYROOM` rect 8
/// `(484,1)-(555,33)`, `FIRSTSTEP` rect 49 `(660,1)-(720,33)`, and
/// `MUSICSHOP` rect 54 `(314,1)-(385,33)`. The shop-family three also
/// own the empty `EnterShop` 5006 their Room press emits.
pub const ROOM_ITEMSHOP_BUTTON_CODE: u32 = 0x1320_0008;
pub const ROOM_MYROOM_BUTTON_CODE: u32 = 0x1320_0009;
pub const ROOM_FIRSTSTEP_BUTTON_CODE: u32 = 0x1320_0032;
pub const ROOM_MUSICSHOP_BUTTON_CODE: u32 = 0x1320_0037;
/// Password-dialog OK code (`0X28200004`, `Dialog_PasswordOK.ojs`).
pub const PASSWORD_OK_CODE: u32 = 0x2820_0004;
/// Password-dialog CANCEL code (`0X28200005`, `Dialog_PasswordNO.ojs`).
pub const PASSWORD_CANCEL_CODE: u32 = 0x2820_0005;
/// Password-dialog edit code (`0X28300003`).
pub const PASSWORD_EDIT_CODE: u32 = 0x2830_0003;
/// Waiting team-button run start (`IDC_BUTTON_SWAIT_TEAMA`, `0X16201004`).
pub const WAITING_TEAM_FIRST_CODE: u32 = 0x1620_1004;
/// Waiting team-button run end (`TEAMH`, `0X1620100B`).
pub const WAITING_TEAM_LAST_CODE: u32 = 0x1620_100B;
/// Sprite bodies the create-room dialog names, in block order.
#[must_use]
pub fn create_room_sprite_names(list: &ControlList) -> Vec<String> {
    block_sprite_names(list, CREATE_ROOM_DIALOG_BLOCK)
}
/// Sprite bodies the password dialog names, in block order.
#[must_use]
pub fn password_sprite_names(list: &ControlList) -> Vec<String> {
    block_sprite_names(list, PASSWORD_DIALOG_BLOCK)
}
/// Team index for one waiting team-button code (`TEAMA..H` to 0..7).
/// Mirrors the dispatch range check `0x16201003 < code < 0x1620100c`
/// (`FUN_004b22d0`, file `0xb22d0`) and the toggle mapper
/// `FUN_0048c810` (file `0x8c810`): the press maps to
/// `code - 0x16201004` and lights exactly that button. `None` outside
/// the run.
#[must_use]
pub const fn waiting_team_for_code(code: u32) -> Option<u8> {
    match code {
        WAITING_TEAM_FIRST_CODE..=WAITING_TEAM_LAST_CODE => {
            match code.wrapping_sub(WAITING_TEAM_FIRST_CODE) {
                0 => Some(0),
                1 => Some(1),
                2 => Some(2),
                3 => Some(3),
                4 => Some(4),
                5 => Some(5),
                6 => Some(6),
                _ => Some(7),
            }
        }
        _ => None,
    }
}
/// One create-room dialog action: the code-to-action dispatch output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreateRoomAction {
    /// CREATE pressed: commit the dialog (`None` while the title is empty).
    Commit,
    /// CANCEL pressed: close without a commit.
    Cancel,
    /// Normal-mode toggle.
    NormalMode,
    /// Live-battle-mode toggle.
    LiveMode,
    /// 3-key toggle.
    ThreeKey,
    /// 7-key toggle.
    SevenKey,
    /// Title edit focus.
    FocusTitle,
    /// Password edit focus.
    FocusPassword,
}
/// Action for one create-room control code (`None` otherwise).
#[must_use]
pub const fn create_room_action_for_code(code: u32) -> Option<CreateRoomAction> {
    match code {
        CREATE_ROOM_CREATE_CODE => Some(CreateRoomAction::Commit),
        CREATE_ROOM_CANCEL_CODE => Some(CreateRoomAction::Cancel),
        CREATE_ROOM_NORMAL_MODE_CODE => Some(CreateRoomAction::NormalMode),
        CREATE_ROOM_LIVE_MODE_CODE => Some(CreateRoomAction::LiveMode),
        CREATE_ROOM_3KEY_MODE_CODE => Some(CreateRoomAction::ThreeKey),
        CREATE_ROOM_7KEY_MODE_CODE => Some(CreateRoomAction::SevenKey),
        CREATE_ROOM_TITLE_CODE => Some(CreateRoomAction::FocusTitle),
        CREATE_ROOM_PASSWORD_CODE => Some(CreateRoomAction::FocusPassword),
        _ => None,
    }
}
/// One staged dialog child's client-absolute rect: the `.bnd` rect at
/// the dialog origin (pinned #114, `docs/bnd-semantics.md` — the same
/// rect `paint_dialog_scene` inks and `dialog_rect_hit` answers, so
/// paint and dispatch land together; owner rule `f38f3` holds since
/// both the origin and the rect ride staged geometry, never literals).
fn dialog_child_rect(placements: &[ScenePlacement], placed: &ScenePlacement) -> Rect {
    let (origin_x, origin_y) = super::paint::dialog_origin(placements);
    Rect {
        x: placed.rect.x + origin_x,
        y: placed.rect.y + origin_y,
        w: placed.rect.w,
        h: placed.rect.h,
    }
}
/// Create-room action under native pixel (`x`, `y`): the placement
/// whose code dispatches and whose dialog-relative rect contains the
/// point (child rects are parent-relative in storage, pinned #114).
/// `None` while no staged rect covers it.
#[must_use]
pub fn create_room_action_at(
    placements: &[ScenePlacement],
    x: i32,
    y: i32,
) -> Option<CreateRoomAction> {
    placements.iter().find_map(|placed| {
        create_room_action_for_code(placed.code)
            .filter(|_| super::paint::rect_hit(&dialog_child_rect(placements, placed), x, y))
    })
}
/// Whisper-sheet control under native pixel (`x`, `y`): the placement
/// whose code the sheet dispatches and whose dialog-relative rect
/// contains the point (child rects are parent-relative in storage,
/// pinned #114). The sheet's two buttons carry their own
/// `Dialog_Whisper_*.ojs` bodies, so the generic dialog resolver's
/// "Dialog_"-prefix frame filter would drop them; this resolver filters
/// on the dispatched codes instead. `None` off both buttons.
#[must_use]
pub fn whisper_control_at(placements: &[ScenePlacement], x: i32, y: i32) -> Option<u32> {
    placements.iter().find_map(|placed| {
        is_sheet_control(placed.code)
            .then(|| dialog_child_rect(placements, placed))
            .filter(|rect| super::paint::rect_hit(rect, x, y))
            .map(|_rect| placed.code)
    })
}
/// One password-dialog action: the code-to-action dispatch output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasswordAction {
    /// OK pressed: commit the password.
    Commit,
    /// CANCEL pressed: close without a commit.
    Cancel,
}
/// Action for one password-dialog control code (`None` otherwise).
#[must_use]
pub const fn password_action_for_code(code: u32) -> Option<PasswordAction> {
    match code {
        PASSWORD_OK_CODE => Some(PasswordAction::Commit),
        PASSWORD_CANCEL_CODE => Some(PasswordAction::Cancel),
        _ => None,
    }
}
/// Password-dialog action under native pixel (`x`, `y`): the placement
/// whose code dispatches and whose dialog-relative rect contains the
/// point (same #114 parent-relative storage as [`create_room_action_at`]).
#[must_use]
pub fn password_action_at(placements: &[ScenePlacement], x: i32, y: i32) -> Option<PasswordAction> {
    placements.iter().find_map(|placed| {
        password_action_for_code(placed.code)
            .filter(|_| super::paint::rect_hit(&dialog_child_rect(placements, placed), x, y))
    })
}
/// The eight default titles the exe fills into a fresh CREATE ROOM,
/// in table order (CP949 text, OTwo.exe 7.55 `83a04541…`, file
/// `0x244b50`–`0x244bec` behind the pointer table at file `0x244c08`;
/// pin in `docs/dialog-strings.md` §3a).
pub const DEFAULT_ROOM_TITLES: [&str; 8] = [
    "니들이 리듬을 알아?!",
    "자나깨나 두들겨보세!!",
    "신나게 두들겨보자!",
    "키보드는 부수지마!!",
    "따라올테면 따라와봐!",
    "짜릿한 콤보의 쾌감!",
    "신나는 음악을 즐겨봐!",
    "손가락이 부서지도록!",
];
/// Default title `index`, wrapping around the table: the exe picks
/// `rand() % 8` over these eight entries (file `0x436a4b`–`0x436a5d`).
#[must_use]
pub fn default_room_title(index: usize) -> &'static str {
    DEFAULT_ROOM_TITLES[index % DEFAULT_ROOM_TITLES.len()]
}
/// Which arm of the create sheet's dispatch (`FUN_00436360`, VA
/// `0x436360`, file `0x36360`) the mounted sheet commits with.
///
/// The open method `FUN_004351e0` (VA `0x4351e0`, file `0x351e0`)
/// stores its second argument in the sheet's mode word `+0x238`
/// (store at file `0x35241`); the constructor `FUN_00434f10` seeds
/// `7` (store at file `0x34fe8`). Two record posts carry a word:
/// the Room CREATE press `(4<<16)|7` (file `0x8ff4a`) and the
/// master-only Waiting change-title press `(4<<16)|8` (files
/// `0xac4b6`/`0xb26c2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreateSheetMode {
    /// `+0x238 == 7`: a fresh create form that sends `CreateRoom` 2004.
    #[default]
    Create,
    /// `+0x238 == 8`: the form re-opens on the room's own words and
    /// sends `SetRoomParams` 3000.
    ChangeTitle,
}

impl CreateSheetMode {
    /// The sheet mode word the open method stores at `+0x238`.
    #[must_use]
    pub const fn word(self) -> u8 {
        match self {
            Self::Create => 7,
            Self::ChangeTitle => 8,
        }
    }

    /// Whether the two mode faces refuse on this sheet. Both mode arms
    /// of the toggle dispatch (`FUN_00435aa0`, VA `0x435aa0`, file
    /// `0x35aa0`) read the sheet word before they write anything: on
    /// `8` they toggle the pressed face back off and paint the hint
    /// caption, and the mode byte `+0x20e` keeps its seeded value
    /// (compare at VA `0x435b40` / file `0x35b40` for NORMAL, VA
    /// `0x435d5d` / file `0x35d5d` for LIVE BATTLE). On `7` the faces
    /// write the family byte as before.
    #[must_use]
    pub const fn refuses_mode_faces(self) -> bool {
        matches!(self, Self::ChangeTitle)
    }
}

/// The change-mode sheet's mode-face refusal caption, CP949 VA
/// `0x644df4` / file `0x244df4` (48 bytes, read
/// `ev_4ca49d1cea4251fff796d0693097b1be7a5a64ddc64be23b75af88088e3c45ed`).
/// Its only two references in the image are the two mode arms' hint
/// pushes at VA `0x435b72` / file `0x35b72` and VA `0x435d8f` / file
/// `0x35d8f` (reference sweep
/// `ev_6e7ddb1e4fb422f62c5c4444ca73b258089fb79d1b75f7b5dd1aa74ae6925c34`),
/// so the caption belongs to this sheet alone. It reads
/// `방설정 변경에서는 게임모드를 변경할 수 없습니다.` ("the game mode cannot
/// be changed in a room-settings change") and carries no `%`, so it is
/// a fixed literal, not a format.
const CHANGE_TITLE_MODE_HINT: &[u8] = &[
    0xB9, 0xE6, 0xBC, 0xB3, 0xC1, 0xA4, 0x20, 0xBA, 0xAF, 0xB0, 0xE6, 0xBF, 0xA1, 0xBC, 0xAD, 0xB4,
    0xC2, 0x20, 0xB0, 0xD4, 0xC0, 0xD3, 0xB8, 0xF0, 0xB5, 0xE5, 0xB8, 0xA6, 0x20, 0xBA, 0xAF, 0xB0,
    0xE6, 0xC7, 0xD2, 0x20, 0xBC, 0xF6, 0x20, 0xBE, 0xF8, 0xBD, 0xC0, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E,
];

/// A caption the create sheet paints when one of its presses is
/// refused. The exe shows it on the shared notice box `0x77acc8`
/// (`FUN_0050c4b0`, VA `0x50c4b0`, file `0x50c4b0`, with the fixture
/// `(text, 0, 0xffff)` and the box's own anchor), not on the one-OK
/// Information sheet: the box's sheet is not held, so its geometry
/// stays OPEN and the painter uses the Information stand-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreateSheetHint {
    /// A mode face on a change-title sheet: the sheet word `+0x238` is
    /// `8`, so the press paints [`CHANGE_TITLE_MODE_HINT`] and writes
    /// no mode byte.
    ChangeTitleModeFixed,
}

impl CreateSheetHint {
    /// The CP949 caption the pressed sheet paints.
    #[must_use]
    pub const fn message(self) -> &'static [u8] {
        match self {
            Self::ChangeTitleModeFixed => CHANGE_TITLE_MODE_HINT,
        }
    }
}

/// The exe's room-info words: the globals the change-title sheet
/// pre-fills from and the 3000 body names (`FUN_004351e0`, VA
/// `0x4351e0`, file `0x351e0`).
///
/// Two writers reach them. The 3001 answer (`FUN_0055ca00`, VA
/// `0x55ca00`, file `0x15ca00`) rewrites both strings and the five
/// bytes and ORs its answer word's high nibble into bits 28..31 of the
/// room-info dword. The sheet's own arms copy their title and the mode
/// and key bytes back (`FUN_00436360`, files `0x36431`, `0x36520`,
/// `0x36564`). Our client seeds the same words from the 3003 snapshot
/// at room entry, because the scripted boot never runs the exe's own
/// create send.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoomInfoWords {
    /// Room title (`0x778954`).
    pub title: String,
    /// Room password text (`0x778994`).
    pub password: String,
    /// Password flag byte (`0x7789d4`).
    pub password_flagged: bool,
    /// Minimum level limit (`0x7789d5`).
    pub min_level: u8,
    /// Maximum level limit (`0x7789d6`).
    pub max_level: u8,
    /// Key-mode byte (`0x7789e4`): `0` 3KEY, `2` 7KEY, `3` unset.
    pub key_mode: u8,
    /// Game-mode byte (`0x7789e6`): `0` normal, `1` Live.
    pub game_mode: u8,
    /// The room-info dword (`0x7789d8`): low 28 bits are the chosen
    /// song id, bits 28..31 are the 3001 answer's high nibble.
    pub info_word: u32,
}

impl RoomInfoWords {
    /// Mask of the song-id field inside [`Self::info_word`].
    pub const SONG_ID_MASK: u32 = 0x0fff_ffff;

    /// Words a joined room snapshot leaves behind: title, key byte,
    /// mode byte and the room song id.
    #[must_use]
    pub fn from_joined_room(room: &JoinedRoom) -> Self {
        Self {
            title: room.title.clone(),
            password: String::new(),
            password_flagged: false,
            min_level: 0,
            max_level: 0,
            key_mode: room.key_mode,
            game_mode: room.game_mode,
            info_word: u32::from(room.music_id),
        }
    }

    /// Stage the chosen song id in the low 28 bits (`FUN_004351e0`'s
    /// twin write: the select dialog's arm copies the row's first dword,
    /// file `0x3f379`).
    pub fn set_song_id(&mut self, music_id: u16) {
        self.info_word = (self.info_word & !Self::SONG_ID_MASK) | u32::from(music_id);
    }

    /// Fold one 3001 answer: both strings, the five descriptor bytes in
    /// wire order (password flag, level pair, key, mode) and the answer
    /// word's high nibble ORed into bits 28..31 of the room-info dword
    /// (`FUN_0055ca00`, file `0x15ca00`).
    pub fn apply_key_mode_descriptor(&mut self, change: &KeyModeDescriptorChanged) {
        self.title.clone_from(&change.first_string);
        self.password.clone_from(&change.second_string);
        self.password_flagged = change.flag_bytes[0] != 0;
        self.min_level = change.flag_bytes[1];
        self.max_level = change.flag_bytes[2];
        self.key_mode = change.flag_bytes[3];
        self.game_mode = change.flag_bytes[4];
        let nibble = u32::from(change.member_word_flag & 0xf000) << 16;
        self.info_word |= nibble;
    }

    /// Copy the sheet's committed title and mode and key bytes back
    /// into the words, as the mode-7 (2004) arm does before it posts the
    /// close event.
    pub fn adopt_commit(&mut self, title: &str, key_mode: u8, game_mode: u8) {
        self.title = title.to_owned();
        self.key_mode = key_mode;
        self.game_mode = game_mode;
    }

    /// Copy the mode-8 (3000) arm's committed key and mode bytes back
    /// into the words (`FUN_00436360` arm 8 stores the previous key
    /// byte, then `0x7789e6`/`0x7789e4`; it leaves the title word
    /// `0x778954` to the 3001 answer).
    pub fn adopt_change_title_commit(&mut self, key_mode: u8, game_mode: u8) {
        self.key_mode = key_mode;
        self.game_mode = game_mode;
    }
}

/// Create-room form behind the dialog: title/password edits plus the
/// two toggle pairs (Normal/Live battle, 3/7 keys). Caps follow the
/// `CreateRoom` wire (`ROOM_TITLE_CAP` 22 / `ROOM_PASSWORD_CAP` 12).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CreateRoomForm {
    /// Title edit (cap 22).
    pub title: String,
    /// True while the whole title is selected — the state the exe
    /// leaves a freshly prefilled title in (selection reset to
    /// `[0, len]`, file `0x436a8c`), so the next typed char or
    /// backspace replaces all of it (Win32 edit behaviour).
    pub title_selected: bool,
    /// Password edit (cap 12).
    pub password: String,
    /// The sheet's password flag byte `+0x205`. A fresh create form
    /// leaves it clear; the change-title open loads it from the
    /// room-info byte `0x7789d4` (`FUN_004351e0`, file `0x35618`). The
    /// OK validator stamps it to `1` when the password edit holds text,
    /// so [`Self::password_flag`] is the byte both arms read.
    pub password_flagged: bool,
    /// Level-band bytes `+0x212`/`+0x213`: zero on a fresh create form,
    /// loaded from `0x7789d5`/`0x7789d6` when the change-title sheet
    /// opens. No staged edit writes them yet (OPEN: the two level
    /// spinners).
    pub min_level: u8,
    pub max_level: u8,
    /// Committed battle-mode byte `+0x20e`: `None` is the fresh-open
    /// sentinel `2` (`FUN_004351e0`), `Some(false)` is NORMAL byte `0`,
    /// and `Some(true)` is LIVE byte `1`. This byte is independent of
    /// the lit face: a refusal can unlight a face without clearing the
    /// committed byte (`FUN_00433af0`/`FUN_004f72b0(0)` write only the
    /// control's `+0x60`). The OK validator reads this byte.
    pub live_battle: Option<bool>,
    /// Committed key byte `+0x20d`: `None` is the fresh sentinel `3`,
    /// `Some(false)` is 3KEY byte `0`, and `Some(true)` is 7KEY byte
    /// `2`. Independent of the lit key face for the same reason as
    /// [`Self::live_battle`].
    pub seven_key: Option<bool>,
    /// Whether the mode face matching the committed byte is lit
    /// (`+0x60 == 1`). False on fresh open and after a refusal whose
    /// sibling disarm runs; the committed byte stays untouched.
    pub live_battle_lit: bool,
    /// Whether the key face matching the committed byte is lit
    /// (`+0x60 == 1`). False on fresh open and after a lit 7KEY refusal;
    /// the committed byte stays untouched.
    pub seven_key_lit: bool,
    /// Control gate pair `+0x20`/`+0x24` of the key group. Fresh create
    /// open (`FUN_004351e0`, VA `0x4351e0`, file `0x351e0`) zeroes both
    /// gates, so key clicks cannot take a press until the first NORMAL or
    /// LIVE press arms them (`FUN_00435aa0`, VA `0x435aa0`, file
    /// `0x35aa0`). The change-title open restores the room's key
    /// selection and leaves the group usable
    /// (docs/create-room-click-model.md §2-3,
    /// ev_5b4a063dccf1583caaac964ab77bd6d70b62c3d8f11527c799c83d7c2c6da9a5).
    pub key_group_armed: bool,
}
/// The sheet's mode byte `+0x20e` for NORMAL.
pub const GAME_MODE_BYTE_NORMAL: u8 = 0;
/// The sheet's mode byte `+0x20e` for LIVE.
pub const GAME_MODE_BYTE_LIVE: u8 = 1;
/// The sheet's mode byte `+0x20e` before any mode press: the sentinel
/// the fresh open seeds and the OK validator refuses.
pub const GAME_MODE_BYTE_UNSET: u8 = 2;
/// The sheet's key byte `+0x20d` for three keys (the 3KEY face).
pub const KEY_BYTE_THREE_KEYS: u8 = 0;
/// The sheet's key byte `+0x20d` for five keys. The OK validator maps it
/// to five keys (`FUN_00436ac0`, VA `0x436ac0`, file `0x36ac0`), but no
/// staged create-sheet control writes it, so this client never sends it.
pub const KEY_BYTE_FIVE_KEYS: u8 = 1;
/// The sheet's key byte `+0x20d` for seven keys (the 7KEY face); the two
/// seven-key pre-gates read this byte.
pub const KEY_BYTE_SEVEN_KEYS: u8 = 2;
/// The sheet's key byte `+0x20d` before any key face is pressed: the
/// sentinel the fresh open seeds, which the validator refuses.
pub const KEY_BYTE_UNSET: u8 = 3;

impl CreateRoomForm {
    /// Empty form: both toggle pairs still on the fresh open
    /// sentinel (no selected face until a press).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Dialog-open form: `title` prefilled and fully selected, so the
    /// first typed char replaces it (the exe writes one of
    /// [`DEFAULT_ROOM_TITLES`] into the open dialog's title edit and
    /// selects it all, file `0x436a00`).
    #[must_use]
    pub fn with_default_title(title: &str) -> Self {
        Self {
            title: title.to_owned(),
            title_selected: !title.is_empty(),
            ..Self::default()
        }
    }
    /// Type one char into the title edit (cap 22, control chars refused).
    /// A fully selected title is replaced by the first char.
    pub fn push_title_char(&mut self, typed: char) {
        if typed.is_control() {
            return;
        }
        self.clear_selected_title();
        if self.title.chars().count() >= 22 {
            return;
        }
        self.title.push(typed);
    }
    /// Erase one title char: a fully selected title clears at once.
    pub fn pop_title(&mut self) {
        if self.clear_selected_title() {
            return;
        }
        self.title.pop();
    }
    /// Drop a fully selected title, reporting whether it was selected:
    /// the first edit after a prefill replaces the whole default.
    fn clear_selected_title(&mut self) -> bool {
        if !self.title_selected {
            return false;
        }
        self.title.clear();
        self.title_selected = false;
        true
    }
    /// Type one char into the password edit (cap 12, control chars refused).
    pub fn push_password_char(&mut self, typed: char) {
        if typed.is_control() || self.password.chars().count() >= 12 {
            return;
        }
        self.password.push(typed);
    }
    /// Erase one password char.
    pub fn pop_password(&mut self) {
        self.password.pop();
    }
    /// The sheet's password flag byte `+0x205` as the CREATE arm reads
    /// it. Two writers reach the byte: the mode-8 open seeds it from
    /// `0x7789d4` (`FUN_004351e0`, file `0x35618`), and the shared OK
    /// validator stamps it to `1` whenever the password edit holds text
    /// (`FUN_00436ac0`, store at file `0x36be6`). Nothing clears it, so
    /// a commit carries `1` once a password is present, whichever arm
    /// reads the byte. Those two stores are the only `+0x205` writes in
    /// the image (byte sweeps over `.text` for the immediate and the
    /// register forms: `ev_5f400cb7a714ad2a2d82617dbbb0da1a7756d3e81e85f3e42451e20a71ec054d`
    /// and `ev_6f39892dc2ed4bc6a3bdc5c3e55e9589b8ba3390dd347f107eb67d695f94b4fd`),
    /// so no staged create-sheet control owns a private-room toggle.
    #[must_use]
    pub fn password_flag(&self) -> bool {
        self.password_flagged || !self.password.is_empty()
    }

    /// The sheet's committed key byte `+0x20d`: `0` 3KEY, `2` 7KEY,
    /// `3` the untouched sentinel. A face refusal clears only the lit
    /// state and leaves this byte unchanged.
    #[must_use]
    pub const fn key_byte(&self) -> u8 {
        match self.seven_key {
            Some(false) => KEY_BYTE_THREE_KEYS,
            Some(true) => KEY_BYTE_SEVEN_KEYS,
            None => KEY_BYTE_UNSET,
        }
    }

    /// Password bytes the 2004 builder sends. The exe writes `0x31`
    /// into the password string when the lock flag is clear (VA
    /// `0x43644f`, file `0x3644f`), so an unlocked room still carries
    /// the one-character text `1`; the form itself stays empty.
    fn wire_password(&self) -> String {
        if self.password.is_empty() {
            "1".to_owned()
        } else {
            self.password.clone()
        }
    }

    /// Commit body for `CreateRoom` 2004. `None` while the title is
    /// empty or all spaces: the exe OK handler (VA `0x436ac0`) refuses
    /// that state with `방 제목을 입력하세요.` (file `0x244f04`), and
    /// no Wine run ever sent a 2004 (`docs/wine-boot.md`). `None`
    /// while either toggle pair is still on the fresh-open sentinel:
    /// the same handler refuses an unset game mode with
    /// `Game 모드를 선택해 주세요!` (file `0x644f6c`, `+0x20e == 2`)
    /// and an unset key mode with `Key 모드를 선택해 주세요!`
    /// (file `0x644f50`, `+0x20d == 3`). An empty password means no
    /// lock.
    #[must_use]
    pub fn commit(&self) -> Option<CreateRoom> {
        self.validate()?;
        let (key_mode, game_mode) = self.toggle_bytes();
        Some(CreateRoom {
            title: self.title.clone(),
            key_mode,
            game_mode,
            has_password: self.password_flag(),
            password: self.wire_password(),
            // The exe copies the form's `+0x212`/`+0x213` bytes
            // (files `0x36520`/`0x36564`); a fresh dialog leaves both
            // zero, so the old hardcoded 99 bound was wrong.
            min_level: self.min_level,
            max_level: self.max_level,
            premium: false,
        })
    }

    /// Commit body for the sheet's change arm (`FUN_00436360` case
    /// `0x24200002` with sheet word `+0x238 == 8`).
    /// The same validator `FUN_00436ac0` gates it, then the arm builds
    /// title, key, mode, the password flag byte `+0x205`, the password
    /// buffer, the level pair and the room-info word `room_info`
    /// (`0x7789d8`): the 8 arm never writes the `0x31` password
    /// placeholder the 7 arm uses. The two seven-key pre-gates run
    /// before this builder (`super::game::change_title_gate`).
    #[must_use]
    pub fn change_room_info(&self, room_info: u32) -> Option<SetRoomParams> {
        self.validate()?;
        let (key_mode, game_mode) = self.toggle_bytes();
        Some(SetRoomParams {
            title: self.title.clone(),
            key_mode,
            game_mode,
            has_password: self.password_flag(),
            password: self.password.clone(),
            min_level: self.min_level,
            max_level: self.max_level,
            room_info,
        })
    }

    /// Shared gate of both arms: the title must be real text (the exe
    /// tests empty and all-space), and both committed bytes must be off
    /// their fresh-open sentinels. The lit faces do not gate commit.
    fn validate(&self) -> Option<()> {
        if self.title.is_empty() || self.title.chars().all(|c| c == ' ') {
            return None;
        }
        if self.live_battle.is_none() || self.seven_key.is_none() {
            return None;
        }
        Some(())
    }

    /// The two toggle bytes both arms copy out of the form.
    fn toggle_bytes(&self) -> (KeyMode, GameMode) {
        let key_mode = if self.seven_key == Some(true) {
            KeyMode::SevenKeys
        } else {
            KeyMode::ThreeKeys
        };
        let game_mode = if self.live_battle == Some(true) {
            GameMode::Live
        } else {
            GameMode::Normal
        };
        (key_mode, game_mode)
    }

    /// Change-title form: the exe's open method seeds the whole sheet
    /// from the room-info words before any arm can run (`FUN_004351e0`,
    /// VA `0x4351e0`, file `0x351e0`): mode byte `+0x20e` from
    /// `0x7789e6`, key byte `+0x20d` from `0x7789e4`, title buffer
    /// `+0x185` from `0x778954`, password buffer `+0x1c5` from
    /// `0x778994`, password flag `+0x205` from `0x7789d4`, level bytes
    /// `+0x212`/`+0x213` from `0x7789d5`/`0x7789d6`. It then writes the
    /// title into the edit and selects all of it, and relights the
    /// faces that match: mode `0` lights NORMAL, mode `1` lights LIVE,
    /// key `0` lights 3KEY and key `2` lights 7KEY. Any other byte
    /// leaves its pair dark, exactly as the exe's two compares do.
    #[must_use]
    pub fn for_change_title(info: &RoomInfoWords) -> Self {
        let live_battle = match info.game_mode {
            GAME_MODE_BYTE_NORMAL => Some(false),
            GAME_MODE_BYTE_LIVE => Some(true),
            _ => None,
        };
        let seven_key = match info.key_mode {
            KEY_BYTE_THREE_KEYS => Some(false),
            KEY_BYTE_SEVEN_KEYS => Some(true),
            _ => None,
        };
        Self {
            title: info.title.clone(),
            title_selected: !info.title.is_empty(),
            password: info.password.clone(),
            password_flagged: info.password_flagged,
            min_level: info.min_level,
            max_level: info.max_level,
            live_battle,
            seven_key,
            live_battle_lit: live_battle.is_some(),
            seven_key_lit: seven_key.is_some(),
            key_group_armed: true,
        }
    }
}
/// Password-entry form behind the join dialog (cap 12, control chars refused).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PasswordForm {
    /// Password edit (cap 12).
    pub password: String,
}
impl PasswordForm {
    /// Empty form.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Type one char (cap 12, control chars refused).
    pub fn push_char(&mut self, typed: char) {
        if typed.is_control() || self.password.chars().count() >= 12 {
            return;
        }
        self.password.push(typed);
    }
    /// Erase one char.
    pub fn pop(&mut self) {
        self.password.pop();
    }
}
/// Room-dialog modal over the Room lobby (create-room, password entry, or
/// the whisper peer picker).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomDialog {
    /// Create-room dialog (`DIALOG_CREATEROOM`).
    CreateRoom,
    /// Password dialog for one locked room number.
    Password {
        /// Room number the password gates.
        number: i32,
    },
    /// Whisper peer picker (`DIALOG_WHISPER`): the chat tab's type-`0x9`
    /// mount, which takes a nickname and no message body.
    Whisper,
    /// Conference sheet (`DIALOG_CONFERENCE`): the Room CONFERENCE
    /// button's type-`0x14` mount. It carries no edit; its one arm is
    /// the CLOSE chrome (`FUN_0045f4e0`, file `0x5f4e0`).
    Conference,
}

/// One lanking board row: catalog position, not a score. No score
/// table ships with the client, and the rank-notification path (the
/// 2029/4029 family) has no `o2jam-net` decoder — no new opcode is
/// staged here — so the board lists songs in catalog order and numbers
/// only the position; live 4015 bytes ride [`live_rank_rows`] instead.
/// Never a score: positions and wire bytes only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LankingRow<'a> {
    /// 1-based catalog position.
    pub position: u32,
    /// Song id.
    pub song_id: u32,
    /// Song title.
    pub title: &'a str,
}

/// Lanking rows in catalog order, dead slots filtered out; empty
/// without catalog data.
#[must_use]
pub fn lanking_rows<'a>(entries: &'a [OjnListEntry<'a>]) -> Vec<LankingRow<'a>> {
    entries
        .iter()
        .filter(|entry| entry.is_song())
        .enumerate()
        .filter_map(|(index, entry)| lanking_row(index, entry))
        .collect()
}

/// Number one catalog entry by its order (`None` past `u32` range).
fn lanking_row<'a>(index: usize, entry: &'a OjnListEntry<'a>) -> Option<LankingRow<'a>> {
    let position = u32::try_from(index.checked_add(1)?).ok()?;
    Some(LankingRow {
        position,
        song_id: entry.song_id,
        title: &entry.title,
    })
}

/// One live rank row (`GameStatsUpdate` 4015 broadcast): member slot
/// plus its live rank byte. Catalog scores never ship with the
/// client, so only these wire bytes feed the board — never invented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveRankRow {
    /// Member slot (0-based, broadcast order).
    pub slot: u8,
    /// Live rank byte for that slot.
    pub rank: u8,
}

/// Live rank rows in slot order, zero bytes skipped (empty seats);
/// `None` yields no rows: the board paints its art without rows.
#[must_use]
pub fn live_rank_rows(update: Option<&GameStatsUpdate>) -> Vec<LiveRankRow> {
    let Some(update) = update else {
        return Vec::new();
    };
    update
        .ranks
        .iter()
        .enumerate()
        .filter_map(|(index, rank)| live_rank_row(index, *rank))
        .collect()
}

/// Number one broadcast byte (`None` for empty seats and
/// out-of-range slots).
fn live_rank_row(index: usize, rank: u8) -> Option<LiveRankRow> {
    if rank == 0 {
        return None;
    }
    let slot = u8::try_from(index).ok()?;
    Some(LiveRankRow { slot, rank })
}

/// Board caption with the row count (`RANKING (12)`); empty catalogs
/// still name the board with zero rows.
#[must_use]
pub fn lanking_caption(row_count: usize) -> String {
    format!("RANKING ({row_count})")
}

/// One song's catalog position (`None` for dead slots and unknown ids).
/// Dead-slot filtering matches [`lanking_rows`]: only song entries resolve.
#[must_use]
pub fn lanking_row_for_song<'a>(
    entries: &'a [OjnListEntry<'a>],
    song_id: u32,
) -> Option<LankingRow<'a>> {
    entries
        .iter()
        .filter(|entry| entry.is_song())
        .enumerate()
        .find(|(_, entry)| entry.song_id == song_id)
        .and_then(|(index, entry)| lanking_row(index, entry))
}

// --- Lanking board parity (ticket #20) ---
//
// The board is two lists (`docs/lanking.md` block walk, all codes
// exe-pinned there, rects confirmed on the staged 73-placement
// dump): the left `LVIEW` shows five catalog songs per page under
// the `LVIEW_EX_1`..`_5` hit areas (`0x23`..`0x27`, 353x86 each
// tiling the song box) with sort buttons TITLE/DIFF/BPM/ARTIST
// (`0x0F`..`0x12`) and its `LPAGE` pager (`0x15`/`0x16`); the
// right `RVIEW` shows the fetched `2028 MusicPlayRankingAnswer`
// lines — the viewer's own line on `RVIEW_EX_1`, ten board lines
// on `RVIEW_EX_2`..`_11` (`0x35`..`0x3F`, corroborated by the
// answer's self-plus-ten shape and the zero-count ten-fill rule,
// `docs/overnight-evidence/u4-ranking-packs.md`) — with
// `RANK`/`NICKNAME`/`BATTLE_CONT`/`WIN_COUNT`/`WIN_PERSENT`/`UPDOWM`
// texts under its `RPAGE` pager (`0x17`/`0x18`). The row LANK
// button (`0x31`) and the `LVIEW_EX` hit areas pick the song row;
// the picked title inks the `MUSICNAME` text (`0x34`). The
// `RVIEW_EX` toggles stay display-only OPEN (no consumer pins
// them — next step: live row-click capture): row picks ride the
// left hit areas. Everything else on the screen (BATTLE/TOP100,
// tier buttons, search, REFRESH, GEM/CASH texts) stays
// display-only OPEN with the rig capture as its next step.
//
// Sort directions, the LPAGE/RPAGE left/right pairing, and the
// self-line-on-`RVIEW_EX_1` read are ASSUMED (no live click
// capture yet): the codes, hit areas, and counts are exe proof,
// the rest names its next step (SendInput sweep on the live board
// per the `~/scratch/planet-verify/` recipe).

/// Sort-button codes (`IDC_BUTTON_LANKING_TITLE/DIFF/BPM/ARTIST`).
pub const LANKING_SORT_TITLE_CODE: u32 = 0x5220_000F;
pub const LANKING_SORT_DIFF_CODE: u32 = 0x5220_0010;
pub const LANKING_SORT_BPM_CODE: u32 = 0x5220_0011;
pub const LANKING_SORT_ARTIST_CODE: u32 = 0x5220_0012;
/// Left pager codes (`IDC_BUTTON_LANKING_LPAGE_LEFT/RIGHT`):
/// left steps back, right steps forward (ASSUMED pairing).
pub const LANKING_LPAGE_PREV_CODE: u32 = 0x5220_0015;
pub const LANKING_LPAGE_NEXT_CODE: u32 = 0x5220_0016;
/// Right pager codes (`IDC_BUTTON_LANKING_RPAGE_LEFT/RIGHT`):
/// same left/right read as the left pager (ASSUMED pairing).
pub const LANKING_RPAGE_PREV_CODE: u32 = 0x5220_0017;
pub const LANKING_RPAGE_NEXT_CODE: u32 = 0x5220_0018;
/// Left-list TEXT template codes (`IDC_TEXT_LVIEW_TITLE` … `DIFF`).
pub const LANKING_LVIEW_TEXT_CODES: [u32; 6] = [
    0x5240_002B,
    0x5240_002C,
    0x5240_002D,
    0x5240_002E,
    0x5240_002F,
    0x5240_0030,
];
/// Right-list TEXT template codes (`IDC_TEXT_RVIEW_LANK` … `UPDOWM`).
pub const LANKING_RVIEW_TEXT_CODES: [u32; 6] = [
    0x5240_0040,
    0x5240_0041,
    0x5240_0042,
    0x5240_0043,
    0x5240_0044,
    0x5240_0045,
];
/// Picked-song caption (`IDC_TEXT_LANKING_MUSICNAME`).
pub const LANKING_MUSICNAME_CODE: u32 = 0x5240_0034;
/// Per-row LANK button (`IDC_IMAGE_LVIEW_LANK`): one staged
/// template rect tiled over the staged left slots.
pub const LANKING_ROW_LANK_CODE: u32 = 0x5220_0031;
/// First left-row hit area (`IDC_BUTTON_LVIEW_EX_1`); the five run
/// contiguously through `+4` (block walk + staged 353x86 tiling).
pub const LANKING_LVIEW_TOGGLE_FIRST_CODE: u32 = 0x5204_1023;
/// Left-row hit areas on the board (five staged `LVIEW_EX` rects).
pub const LANKING_LVIEW_TOGGLE_COUNT: usize = 5;
/// First right-row hit area (`IDC_BUTTON_RVIEW_EX_1`); the eleven
/// run contiguously through `+10` (block walk + staged dump).
pub const LANKING_RVIEW_TOGGLE_FIRST_CODE: u32 = 0x5204_2035;
/// Right-row hit areas on the board (slot zero: the viewer's own
/// line; slots 1..=10: the board page).
pub const LANKING_RVIEW_TOGGLE_COUNT: usize = 11;
/// Visible song rows (five staged `LVIEW_EX` hit areas).
pub const LANKING_LVIEW_ROWS: usize = 5;
/// Visible board rows past the self line (ten staged `RVIEW_EX`
/// slots, corroborated by the answer's self-plus-ten shape and
/// the zero-count ten-fill rule).
pub const LANKING_RVIEW_ROWS: usize = 10;

/// Left-list sort key, one per exe-named sort button. Sort
/// directions are ASSUMED ascending (no live click capture yet).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LankingSort {
    /// `IDC_BUTTON_LANKING_TITLE` (`0x0F`).
    Title,
    /// `IDC_BUTTON_LANKING_DIFF` (`0x10`): by chart levels.
    Diff,
    /// `IDC_BUTTON_LANKING_BPM` (`0x11`).
    Bpm,
    /// `IDC_BUTTON_LANKING_ARTIST` (`0x12`).
    Artist,
}

impl LankingSort {
    /// Sort key behind one staged control code (`None` elsewhere).
    #[must_use]
    pub const fn from_code(code: u32) -> Option<Self> {
        match code {
            LANKING_SORT_TITLE_CODE => Some(Self::Title),
            LANKING_SORT_DIFF_CODE => Some(Self::Diff),
            LANKING_SORT_BPM_CODE => Some(Self::Bpm),
            LANKING_SORT_ARTIST_CODE => Some(Self::Artist),
            _ => None,
        }
    }
}

/// One board click that the exe codes name: sorts, pagers, and row
/// picks. Anything else (tiers, search, REFRESH, the `RVIEW_EX`
/// toggles) lands nowhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LankingAction {
    /// A sort button answered.
    Sort(LankingSort),
    /// Left pager stepped back.
    LViewPrev,
    /// Left pager stepped forward.
    LViewNext,
    /// Right pager stepped back.
    RViewPrev,
    /// Right pager stepped forward.
    RViewNext,
    /// Left-list visible slot picked (0-based on the page).
    SelectRow(usize),
}

/// Board action under native pixel (`x`, `y`): the staged placement
/// whose parsed `.bnd` rect contains the point and whose exe code
/// names a sort, a pager, a left-row hit area, or the row LANK
/// button (owner rule `f38f3`: geometry from parsed rects, never
/// literals). `None` elsewhere — unnamed controls stay display-only.
#[must_use]
pub fn lanking_action_at(placements: &[ScenePlacement], x: i32, y: i32) -> Option<LankingAction> {
    // The shared row LANK button tiles all eleven rows by the
    // staged pitch, so its slots hit-test before the exact pass
    // (the template rect alone only covers row zero).
    if let Some(slot) = lanking_lank_slot(placements, x, y) {
        return Some(LankingAction::SelectRow(slot));
    }
    placements.iter().find_map(|placed| {
        if !super::paint::rect_hit(&placed.rect, x, y) {
            return None;
        }
        lanking_action_for_code(placed.code)
    })
}

/// Action behind one hit control code (`None` for the shared row
/// LANK button — its slots resolve through the staged left slots
/// in [`lanking_lank_slot`] — and for every unnamed control,
/// including the `RVIEW_EX` toggles, which stay display-only OPEN).
fn lanking_action_for_code(code: u32) -> Option<LankingAction> {
    if let Some(sort) = LankingSort::from_code(code) {
        return Some(LankingAction::Sort(sort));
    }
    match code {
        LANKING_LPAGE_PREV_CODE => Some(LankingAction::LViewPrev),
        LANKING_LPAGE_NEXT_CODE => Some(LankingAction::LViewNext),
        LANKING_RPAGE_PREV_CODE => Some(LankingAction::RViewPrev),
        LANKING_RPAGE_NEXT_CODE => Some(LankingAction::RViewNext),
        _ => lanking_lview_row(code),
    }
}

/// Left-list slot behind one `LVIEW_EX` hit-area code (`None`
/// outside the five).
fn lanking_lview_row(code: u32) -> Option<LankingAction> {
    let slot = code.checked_sub(LANKING_LVIEW_TOGGLE_FIRST_CODE)?;
    let slot = usize::try_from(slot).ok()?;
    (slot < LANKING_LVIEW_TOGGLE_COUNT).then_some(LankingAction::SelectRow(slot))
}

/// Staged left-row hit areas in top-to-bottom order (the five
/// `LVIEW_EX` rects tiling the song box).
#[must_use]
pub fn lanking_lview_slots(placements: &[ScenePlacement]) -> Vec<Rect> {
    lanking_slot_rects(
        placements,
        LANKING_LVIEW_TOGGLE_FIRST_CODE,
        LANKING_LVIEW_TOGGLE_COUNT,
    )
}

/// Staged right-row hit areas in top-to-bottom order (slot zero:
/// the viewer's own line; the rest: the board page).
#[must_use]
pub fn lanking_rview_slots(placements: &[ScenePlacement]) -> Vec<Rect> {
    lanking_slot_rects(
        placements,
        LANKING_RVIEW_TOGGLE_FIRST_CODE,
        LANKING_RVIEW_TOGGLE_COUNT,
    )
}

/// Staged hit areas for one contiguous toggle run, top-to-bottom.
fn lanking_slot_rects(placements: &[ScenePlacement], first: u32, count: usize) -> Vec<Rect> {
    let mut slots: Vec<Rect> = placements
        .iter()
        .filter(|placed| {
            placed
                .code
                .checked_sub(first)
                .is_some_and(|slot| (slot as usize) < count)
        })
        .map(|placed| placed.rect)
        .collect();
    slots.sort_by(|a, b| a.y.cmp(&b.y).then(a.x.cmp(&b.x)));
    slots
}

/// Left-list slot behind the shared row LANK button: the staged
/// template tiled over the staged left slots — the same tiling the
/// painter uses, so painted LANK art answers clicks (`None` when
/// the template or the slots are unstaged, or outside the staged
/// slots).
fn lanking_lank_slot(placements: &[ScenePlacement], x: i32, y: i32) -> Option<usize> {
    let template = placements
        .iter()
        .find(|placed| placed.code == LANKING_ROW_LANK_CODE)?;
    let slots = lanking_lview_slots(placements);
    let base = slots.first()?;
    slots.iter().enumerate().find_map(|(slot, area)| {
        let rect = lanking_tiled_rect(template.rect, base, area);
        super::paint::rect_hit(&rect, x, y).then_some(slot)
    })
}

/// One tiled slot rect: the template shifted by the staged slot
/// origin off the staged base origin (no pitch inference — every
/// slot rides its own staged rect).
#[must_use]
pub fn lanking_tiled_rect(template: Rect, base: &Rect, slot: &Rect) -> Rect {
    Rect {
        x: template.x + slot.x - base.x,
        y: template.y + slot.y - base.y,
        w: template.w,
        h: template.h,
    }
}

/// One left-list song: catalog identity the `LVIEW` texts name
/// (owned copies so the board outlives the parse borrow).
#[derive(Debug, Clone, PartialEq)]
pub struct LankingSong {
    /// Song id (matches the `o2ma###` file number).
    pub song_id: u32,
    /// Song title (`TITLE` cell).
    pub title: String,
    /// Song artist (`ARTIST` cell).
    pub artist: String,
    /// Label area (`EDITOR` cell, e.g. `NoteFactory`).
    pub editor: String,
    /// Category id (`GENRE` cell; names unpinned — see
    /// [`lanking_genre_caption`]).
    pub genre: u32,
    /// Tempo in BPM (`BPM` cell).
    pub bpm: f32,
    /// Chart levels Easy/Normal/Hard (`DIFF` cell and sort key;
    /// the `level_flags` halves plus the `stable_minor` low word —
    /// the chart-file read shape, ASSUMED on the list record).
    pub levels: [u16; 3],
}

/// Left-list songs in catalog order, dead slots filtered out
/// ([`OjnListEntry::is_song`]); empty without catalog data.
#[must_use]
pub fn lanking_songs(entries: &[OjnListEntry<'_>]) -> Vec<LankingSong> {
    entries
        .iter()
        .filter(|entry| entry.is_song())
        .map(|entry| LankingSong {
            song_id: entry.song_id,
            title: entry.title.clone(),
            artist: entry.artist.clone(),
            editor: entry.label.clone(),
            genre: entry.genre,
            bpm: entry.bpm,
            levels: lanking_levels(entry),
        })
        .collect()
}

/// Chart levels off one list record: the `level_flags` halves read
/// Easy/Normal and the `stable_minor` low word reads Hard on the
/// chart file (`crates/o2jam-file/src/ojn.rs`); the same shape here
/// is ASSUMED (values stay list-shaped 0..50, clamped by `u16`).
fn lanking_levels(entry: &OjnListEntry<'_>) -> [u16; 3] {
    let easy = u16::try_from(entry.level_flags & 0xFFFF).unwrap_or(u16::MAX);
    let normal = u16::try_from(entry.level_flags >> 16).unwrap_or(u16::MAX);
    let hard = u16::try_from(entry.stable_minor & 0xFFFF).unwrap_or(u16::MAX);
    [easy, normal, hard]
}

/// Sort one board page in place (stable: ties keep catalog order).
/// Directions are ASSUMED ascending — next step: live sort-click
/// capture per the `~/scratch/planet-verify/` recipe.
pub fn sort_lanking_songs(songs: &mut [LankingSong], sort: LankingSort) {
    match sort {
        LankingSort::Title => songs.sort_by(|a, b| a.title.cmp(&b.title)),
        LankingSort::Artist => songs.sort_by(|a, b| a.artist.cmp(&b.artist)),
        LankingSort::Bpm => songs.sort_by(|a, b| a.bpm.total_cmp(&b.bpm)),
        LankingSort::Diff => songs.sort_by(|a, b| {
            a.levels[2]
                .cmp(&b.levels[2])
                .then(a.levels[1].cmp(&b.levels[1]))
                .then(a.levels[0].cmp(&b.levels[0]))
        }),
    }
}

/// Visible window of a `per_page`-row list on `page` (clamped:
/// past-the-end pages read empty, never wrap).
#[must_use]
pub fn lanking_page_window(len: usize, per_page: usize, page: usize) -> (usize, usize) {
    let start = page.saturating_mul(per_page).min(len);
    let end = start.saturating_add(per_page).min(len);
    (start, end)
}

/// Genre cell text: the reference-transcribed filter caption
/// ([`SELECT_GENRE_FILTERS`]) when the id names one, else the raw
/// id digits (genre names stay unpinned — stand-in, documented
/// with the filters).
#[must_use]
pub fn lanking_genre_caption(genre: u32) -> String {
    let index = usize::try_from(genre).unwrap_or(usize::MAX);
    if (1..SELECT_GENRE_FILTERS.len()).contains(&index) {
        return SELECT_GENRE_FILTERS[index].to_string();
    }
    genre.to_string()
}

/// Left-list `DIFF` cell text (`easy/normal/hard`; format
/// ours-by-design, values catalog DATA).
#[must_use]
pub fn lanking_diff_caption(levels: [u16; 3]) -> String {
    format!("{}/{}/{}", levels[0], levels[1], levels[2])
}

/// Left-list `BPM` cell text (tempo digits, no float compare).
#[must_use]
pub fn lanking_bpm_caption(bpm: f32) -> String {
    format!("{bpm}")
}

/// Right-list row texts off one fetched 2028 rank line, in `RVIEW`
/// text order: rank place, nickname, battles, wins, win rate,
/// movement arrow (`UP`/`DOWN` ASCII stand-ins — arrow rendering
/// unpinned). A zero-rank line is the exe's display fill (the
/// zeroed-row arm, `docs/overnight-evidence/u4-ranking-packs.md`):
/// every cell stays blank.
#[must_use]
pub fn lanking_rank_cells(entry: &RankEntry) -> [String; 6] {
    if entry.rank == 0 {
        return [
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ];
    }
    let arrow = match entry.delta {
        RankDelta::Up => "UP",
        RankDelta::Down => "DOWN",
    };
    [
        entry.rank.to_string(),
        entry.nickname.clone(),
        entry.battles.to_string(),
        entry.wins.to_string(),
        entry.win_rate.to_string(),
        arrow.to_string(),
    ]
}

/// Billing page facts are re-exports of the offset-pinned rows in
/// `o2jam_net::wallet::BILLING_PAGE_TABLE`. No page name or path is
/// copied into this shell file.
pub use o2jam_net::wallet::{GIFT_PAGE, GIFT_URL_PATH, PAYMENT_PAGE, PAYMENT_URL_PATH};

/// Native pixel box of the staged Cash Charge close sprite: its
/// parsed `.bnd` origin plus the sprite's first decoded layer anchor,
/// sized by that layer. No staged art means no close press.
#[must_use]
pub fn cash_charge_close_hit(dialog: &super::paint::SceneArt, x: i32, y: i32) -> bool {
    let Some(placed) = dialog
        .placements
        .iter()
        .find(|placed| placed.code == CASH_CHARGE_CLOSE_CODE)
    else {
        return false;
    };
    let Some(sprite) = placed.sprite.as_deref() else {
        return false;
    };
    let Some(layer) = dialog
        .figures
        .get(sprite)
        .and_then(|figure| figure.layer(0))
    else {
        return false;
    };
    let rect = Rect {
        x: placed.rect.x.saturating_add(layer.dx),
        y: placed.rect.y.saturating_add(layer.dy),
        w: u32::try_from(layer.image.w).unwrap_or(u32::MAX),
        h: u32::try_from(layer.image.h).unwrap_or(u32::MAX),
    };
    super::paint::rect_hit(&rect, x, y)
}

/// One billing view: its `ControlList` block and its web page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaymentLabel {
    /// `ControlList` block this view paints.
    pub block: &'static str,
    /// Billing page suffix (host comes from the web bridge).
    pub page: &'static str,
}

/// Both billing views in block order: payment, then gift.
#[must_use]
pub const fn payment_labels() -> [PaymentLabel; 2] {
    [
        PaymentLabel {
            block: PAYMENT_BLOCK,
            page: PAYMENT_PAGE,
        },
        PaymentLabel {
            block: PAYMENT2_BLOCK,
            page: GIFT_PAGE,
        },
    ]
}

impl PaymentLabel {
    /// Lifecycle-verified URL path for this view (payment vs gift by block).
    #[must_use]
    pub fn url_path(self) -> &'static str {
        if self.block == PAYMENT2_BLOCK {
            GIFT_URL_PATH
        } else {
            PAYMENT_URL_PATH
        }
    }
}

/// View caption pairing the block with its billing path
/// (`STATE_PAYMENT np/billing/payment/payment_input.aspx`).
#[must_use]
pub fn payment_view_caption(label: &PaymentLabel) -> String {
    format!("{} {}", label.block, label.url_path())
}

/// Next evidence step for the dimmed Planet TUTORIAL plate, the only
/// tutorial entry arm still OPEN. Static pin `S-PLAY-B3`
/// (`docs/captures/static-play/pins.md`) shows the plate is disabled at
/// construction and its click path only selects a channel family:
/// Room FIRSTSTEP is pinned by live click and needs no sweep.
pub const PLANET_TUTORIAL_PLATE_NEXT_STEP: &str = "SendInput sweep of the dimmed Planet TUTORIAL plate 0x19201006 in a qualified rig, plus a memory read of its channel-family selection (S-PLAY-B3: no tutorial dispatch exists there)";

/// Chart globals written by the exe's tutorial entry helper
/// `0x495110` (file `0x94110`, `S-PLAY-B3` in
/// `docs/captures/static-play/pins.md`): the Room FIRSTSTEP dispatcher
/// `0x4902bb` calls this helper before `ChangeState(0xb)`.
/// The first six names follow the pinned meanings in
/// `docs/stage-bga.md` and `docs/gameplay.md`; the last two keep their
/// addresses because no evidence names their semantics yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TutorialChartGlobals {
    /// Selected-song id at `0x7789d8` (8888, the tutorial chart).
    pub song_id: u32,
    /// Stage value at `0x7789dc`.
    pub stage: u32,
    /// Click-effect variant at `0x7789e0`.
    pub click_effect_variant: u32,
    /// Room modifier byte at `0x7789e4`.
    pub modifier_byte: u8,
    /// Difficulty byte at `0x7789e7`.
    pub difficulty_byte: u8,
    /// Speed byte at `0x7789e9`.
    pub speed_byte: u8,
    /// Session word at `0x7789ec`; semantics OPEN.
    pub session_word_7789ec: u32,
    /// Session word at `0x7789f4`; semantics OPEN.
    pub session_word_7789f4: u32,
}

/// Exact word values written by helper `0x495110` at file offsets
/// `0x94137`–`0x941b2` (`S-PLAY-B3`). The exe is the oracle: the
/// qualified B7 pack names the live FIRSTSTEP click that reaches it.
pub const TUTORIAL_CHART_GLOBALS: TutorialChartGlobals = TutorialChartGlobals {
    song_id: 0x22b8,
    stage: 1,
    click_effect_variant: 1,
    modifier_byte: 2,
    difficulty_byte: 0,
    speed_byte: 1,
    session_word_7789ec: 1,
    session_word_7789f4: 1,
};

/// Live wallet balances for the payment/result displays, fed only by
/// decoded wire data: the 5029 two-word refresh (`SyncCashPointResponse`)
/// and the 5001 purchase words (`SyncItemPurchasePrefix` plus
/// `SyncItemPurchaseWallets`). Every amount starts unknown so the
/// screen never shows a value without data.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WalletState {
    /// Gem balance (5029 word 1, 5001 prefix word 1).
    pub gem: Option<i32>,
    /// Cash points (5029 word 2, 5001 prefix word 4).
    pub cash_point: Option<i32>,
    /// Distribution points (5001 prefix word 2).
    pub point: Option<i32>,
    /// Premium cash baseline (5001 prefix word 3).
    pub o2_cash: Option<i32>,
    /// Music-shop cash (5001 wallet word 1).
    pub music_cash: Option<i32>,
    /// Item-shop cash (5001 wallet word 2).
    pub item_cash: Option<i32>,
}

impl WalletState {
    /// Fold one 5029 `SyncCashPoint` answer into the wallet pair the
    /// shop paints. The exe handler at VA `0x563900` (file `0x163900`)
    /// reads two `i32` words and writes them to `0x77cd00+0x2c` (gem,
    /// via `0x540090`) and `0x77cd00+0x2128` (cash point, via
    /// `0x540d00`). The relay earn arm at VA `0x58e2d0` writes its
    /// stat words into that same self-member object when mode `2` and
    /// role `1` (setter calls at VAs `0x58e6a5`/`0x58e6b3`/`0x58e6c1`),
    /// so the paired packets cannot drift into different wallets.
    pub fn apply_cash_point(&mut self, response: &SyncCashPointResponse) {
        self.gem = Some(response.gem);
        self.cash_point = Some(response.cash_point);
    }

    /// Fold the 5014 point-sync word into the distribution-point cell
    /// (exe slot `0x768b4c`). The session gate that posts the matching
    /// UI event lives in `OnlineSession`; this seam only stages ink.
    pub fn apply_point_sync_word(&mut self, word: i32) {
        self.point = Some(word);
    }

    /// Fold a 5003 sell refund into the wallet: the success gem word
    /// shares the gem slot the 5029/5001 words update. Error verdicts
    /// carry no gem word, so the balance stays untouched.
    pub fn apply_sell_response(&mut self, response: &SellItemResponse) {
        if let Some(gem) = response.gem {
            self.gem = Some(gem);
        }
    }

    /// Fold the 5001 purchase prefix words into the wallet.
    pub fn apply_purchase_prefix(&mut self, prefix: &SyncItemPurchasePrefix) {
        self.gem = Some(prefix.gem);
        self.point = Some(prefix.point);
        self.o2_cash = Some(prefix.o2_cash);
        self.cash_point = Some(prefix.cash_point);
    }

    /// Fold the 5001 post-list wallet pair into the wallet.
    pub fn apply_purchase_wallets(&mut self, wallets: &SyncItemPurchaseWallets) {
        self.music_cash = Some(wallets.music_cash);
        self.item_cash = Some(wallets.item_cash);
    }

    /// Fold the 5011 music-purchase wallets into the wallet: the six
    /// wire words refresh the same slots the 5029/5001 words update.
    pub fn apply_music_purchase(&mut self, response: &SyncMusicPurchaseResponse) {
        self.gem = Some(response.gem);
        self.point = Some(response.point);
        self.o2_cash = Some(response.o2_cash);
        self.music_cash = Some(response.music_cash);
        self.item_cash = Some(response.item_cash);
        self.cash_point = Some(response.cash_point);
    }

    /// Fold the fetched 2001 character cash into the wallet so the
    /// shell paints one source: the character record feeds, the
    /// wallet owns.
    pub fn apply_character_cash(&mut self, character: &CharacterInfo) {
        self.gem = Some(character.gem);
        self.point = Some(character.point);
        self.o2_cash = Some(character.o2_cash);
        self.music_cash = Some(character.music_cash);
        self.item_cash = Some(character.item_cash);
        self.cash_point = Some(character.cash_point);
    }

    /// Wallet rows in display order: gem first, then cash lines.
    #[must_use]
    pub fn rows(self) -> [WalletRow; WALLET_ROW_COUNT] {
        [
            WalletRow::named(GEM_LABEL, self.gem),
            WalletRow::named(CASH_POINT_LABEL, self.cash_point),
            WalletRow::named(POINT_LABEL, self.point),
            WalletRow::named(O2_CASH_LABEL, self.o2_cash),
            WalletRow::named(MUSIC_CASH_LABEL, self.music_cash),
            WalletRow::named(ITEM_CASH_LABEL, self.item_cash),
        ]
    }
}

/// One wallet row: a label plus its live amount (`None` until the
/// matching wire words arrive).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalletRow {
    /// Row label (a `*_LABEL` constant below).
    pub label: &'static str,
    /// Live amount; `None` means no wire data yet.
    pub amount: Option<i32>,
}

impl WalletRow {
    /// Pair a label with its amount.
    #[must_use]
    pub const fn named(label: &'static str, amount: Option<i32>) -> Self {
        Self { label, amount }
    }
}

/// Wallet rows behind the payment/result displays, in order.
pub const WALLET_ROW_COUNT: usize = 6;
/// Gem row label (TOTAL GEM bar and first wallet row). The 7.55 shop
/// `GEMMONEY` cell does not ink this caption: it shows a baked `G`
/// letter with the folded word painted as digits (#936).
pub const GEM_LABEL: &str = "GEM";
/// Cash-point row label.
pub const CASH_POINT_LABEL: &str = "CASH POINT";
/// Distribution-point row label.
pub const POINT_LABEL: &str = "POINT";
/// Premium-cash row label. The 7.55 shop `MGASH` cell does not ink
/// this caption: it shows a baked `W` letter with the folded word
/// painted as digits (#936).
pub const O2_CASH_LABEL: &str = "O2 CASH";
/// Music-shop cash row label.
pub const MUSIC_CASH_LABEL: &str = "MUSIC CASH";
/// Item-shop cash row label.
pub const ITEM_CASH_LABEL: &str = "ITEM CASH";
/// Placeholder where no wire data arrived yet (never a zero).
pub const UNKNOWN_AMOUNT: &str = "--";

/// Format one amount: digits from wire data, placeholder otherwise.
#[must_use]
pub fn wallet_amount_caption(amount: Option<i32>) -> String {
    amount.map_or_else(|| UNKNOWN_AMOUNT.to_owned(), |value| value.to_string())
}

/// TOTAL GEM bar caption (`TOTAL GEM 1200`); unknown until a gem
/// word arrives.
#[must_use]
pub fn total_gem_caption(state: &WalletState) -> String {
    format!("TOTAL {} {}", GEM_LABEL, wallet_amount_caption(state.gem))
}

/// One wallet row caption (`GEM 1200`); unknown amounts stay blank.
#[must_use]
pub fn wallet_row_caption(row: &WalletRow) -> String {
    format!("{} {}", row.label, wallet_amount_caption(row.amount))
}

/// Every wallet row caption in display order.
#[must_use]
pub fn wallet_row_captions(state: &WalletState) -> Vec<String> {
    state.rows().iter().map(wallet_row_caption).collect()
}

/// Live free-pass status for the payment display, fed only by the
/// decoded 5026 body (`SyncFreePassResponse`): the result code plus
/// the pass kind and expiry seconds when the body carries a snapshot.
/// Every field starts unknown so the screen never shows a value
/// without data; nothing beyond these decoded fields reaches the
/// screen (the tail stays exe-ignored per `docs/gifts.md`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FreePassState {
    /// Decoded result code (`None`: no 5026 yet, or an unknown code).
    pub result: Option<SyncFreePassResult>,
    /// Active pass kind (only when the body carries a snapshot).
    pub kind: Option<FreePassType>,
    /// Pass seconds remaining (only when the body carries a snapshot).
    pub expiry_secs: Option<i32>,
}

impl FreePassState {
    /// Fold a 5026 response into the display state. A result-only body
    /// carries no snapshot, so kind and expiry clear back to unknown.
    pub fn apply_free_pass_response(&mut self, response: &SyncFreePassResponse) {
        self.result = SyncFreePassResult::from_u32(response.result_code);
        let snapshot = response.info.as_ref();
        self.kind = snapshot.map(|info| info.free_pass_type);
        self.expiry_secs = snapshot.map(|info| info.expiry_secs);
    }
}

/// Free-pass result row label.
pub const FREE_PASS_RESULT_LABEL: &str = "FREE PASS RESULT";
/// Free-pass kind row label.
pub const FREE_PASS_KIND_LABEL: &str = "FREE PASS";
/// Free-pass expiry row label.
pub const FREE_PASS_EXPIRY_LABEL: &str = "EXPIRY";
/// Free-pass rows behind the payment display, in order.
pub const FREE_PASS_ROW_COUNT: usize = 3;

/// Display name for one decoded pass kind: every known
/// `FreePassType` flag names itself, never a wire guess.
#[must_use]
pub const fn free_pass_kind_label(kind: FreePassType) -> &'static str {
    match kind {
        FreePassType::None => "NONE",
        FreePassType::AllMusic => "ALL MUSIC",
        FreePassType::UnusedFreePlay1 => "UNUSED",
        FreePassType::NewMusic => "NEW MUSIC",
        FreePassType::FreePlay => "FREE PLAY",
        FreePassType::FreePlayAlt1 => "FREE PLAY",
        FreePassType::Top100 => "TOP 100",
        FreePassType::PremiumTime => "PREMIUM TIME",
        FreePassType::UnusedFreePlay2 => "UNUSED",
        FreePassType::Top100Extended => "TOP 100 EXTENDED",
        FreePassType::FreePlayAlt2 => "FREE PLAY",
        FreePassType::UnusedFreePlay3 => "UNUSED",
        FreePassType::FreePlayAlt3 => "FREE PLAY",
    }
}

/// Format one decoded result: known verdicts name themselves,
/// unknown codes stay at the placeholder (never guessed).
#[must_use]
pub fn free_pass_result_caption(result: Option<SyncFreePassResult>) -> String {
    match result {
        Some(SyncFreePassResult::Success) => "SUCCESS".to_owned(),
        Some(SyncFreePassResult::Unknown) => "UNKNOWN".to_owned(),
        None => UNKNOWN_AMOUNT.to_owned(),
    }
}

/// Format one decoded pass kind, placeholder until a snapshot arrives.
#[must_use]
pub fn free_pass_kind_caption(kind: Option<FreePassType>) -> String {
    kind.map_or_else(
        || UNKNOWN_AMOUNT.to_owned(),
        |pass| free_pass_kind_label(pass).to_owned(),
    )
}

/// Format one decoded expiry: seconds digits from wire data,
/// placeholder otherwise (reuses the wallet unknown rule).
#[must_use]
pub fn free_pass_expiry_caption(expiry_secs: Option<i32>) -> String {
    wallet_amount_caption(expiry_secs)
}

/// One free-pass row caption (`FREE PASS PREMIUM TIME`); unknown
/// fields stay at the placeholder.
#[must_use]
pub fn free_pass_row_caption(label: &str, caption: &str) -> String {
    format!("{label} {caption}")
}

/// Every free-pass row caption in display order: result, kind, expiry.
#[must_use]
pub fn free_pass_row_captions(state: &FreePassState) -> Vec<String> {
    vec![
        free_pass_row_caption(
            FREE_PASS_RESULT_LABEL,
            &free_pass_result_caption(state.result),
        ),
        free_pass_row_caption(FREE_PASS_KIND_LABEL, &free_pass_kind_caption(state.kind)),
        free_pass_row_caption(
            FREE_PASS_EXPIRY_LABEL,
            &free_pass_expiry_caption(state.expiry_secs),
        ),
    ]
}

/// Tutorial backdrop figure from the archive (`Playing1.opi` art for
/// the stub-only `CStateTutorial` block). `None` when the entry is
/// missing or undecodable: the screen still paints, just without rows.
#[must_use]
pub fn load_tutorial_backdrop(archive: &[u8]) -> Option<AvatarFigure> {
    load_archive_sprite(archive, TUTORIAL_BACKGROUND_SPRITE)
}

/// Pair a side block with its `.bnd` rects.
#[must_use]
pub fn bind_side_scene(block: &ControlBlock, bnd: &Bnd) -> Vec<ScenePlacement> {
    bind_scene_rects(block, bnd)
}

/// Paint placed side figures at their layout origins (placements
/// without a loaded figure are skipped).
pub fn paint_side_scene(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figures: &HashMap<String, AvatarFigure>,
) {
    paint_scene_figures(frame, placements, figures);
}

/// [`paint_side_scene`] behind a per-placement filter (the MyRoom panel
/// face hides the art that would cover the exe's default Inventory
/// view). Unfiltered sides keep the plain entry above.
pub fn paint_side_scene_live(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figures: &HashMap<String, AvatarFigure>,
    keep: impl Fn(&ScenePlacement) -> bool,
) {
    // The keep filter is the side owner's visible set (for example
    // the staged shelf tooltip); its controls paint record 0 until a
    // live frame overrides them. OPEN: the tooltip frame setter path is
    // not statically pinned; the matched shop hover capture pins the
    // visible body.
    paint_scene_figures_selected(frame, placements, figures, keep, |_| Some(0));
}

/// [`paint_side_scene_live`] with one image-control frame selected per
/// body, for scene families whose multi-frame sprites are states and
/// not stacked layers (the shop's category, submenu, and set-card
/// chrome). Shop page numbers store ten digit frames; stacking them
/// shows the last digit on every cell, so the live painter selects the
/// frame the exe's page word names (v3 pair: 01/47).
pub fn paint_side_scene_selected(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figures: &HashMap<String, AvatarFigure>,
    keep: impl Fn(&ScenePlacement) -> bool,
    frame_index: impl Fn(&ScenePlacement) -> Option<usize>,
) {
    paint_scene_figures_selected(frame, placements, figures, keep, frame_index);
}

/// Tutorial side painter: the full-canvas backdrop keeps its stacked
/// art, the lesson bubble shows the page's record, the coach shows its
/// current 66 ms animation record, and each of the seven kit bodies
/// shows its rest frame or its current key-light frame. An image
/// control swaps one surface per view; stacking all 13 text pages would
/// cover `1/13` with page 13 (B7 frame hash `612830b5…e77b8`). Geometry
/// stays the parsed anchors.
pub fn paint_tutorial_scene(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figures: &HashMap<String, AvatarFigure>,
    state: TutorialPaintState<'_>,
) {
    let TutorialPaintState {
        frames,
        key_lights,
        now_ms,
    } = state;
    paint_scene_figures_selected(
        frame,
        placements,
        figures,
        |_| true,
        |placed| match placed.sprite.as_deref() {
            Some(TUTORIAL_INSTRUCTION_SPRITE) => Some(frames.instruction),
            Some(TUTORIAL_COACH_SPRITE) => Some(frames.coach),
            Some(sprite) => {
                tutorial_key_lane(sprite).map(|lane| key_lights.frame_index(lane, now_ms))
            }
            None => None,
        },
    );
}

#[cfg(test)]
mod side_tests {
    use super::*;
    use crate::avatar::PlacementRole;
    use o2jam_net::{GiftItemInfo, GiftMusicInfo, WireMessage};

    #[test]
    fn shop_gender_arms_keep_their_byte_and_hand_the_other_face_the_press() {
        // Exe pins: GIRL arm writes byte 1 (VA `0x49a409`) and BOY arm
        // byte 0 (VA `0x49a4f5`) at object `+0x60`; each arm hands the
        // *other* id to `FUN_0049ff10` (VA `0x49a3f3` / `0x49a4df`),
        // which sets that control's `+0x24` to 1; the press walk skips a
        // zero `+0x24` (VA `0x5470fe`). Entry: `FUN_004984d0` tests the
        // record byte and calls GIRL at zero (VA `0x498797`), BOY
        // otherwise (VA `0x498785`).
        assert_eq!(ShopGender::Girl.byte(), 1);
        assert_eq!(ShopGender::Boy.byte(), 0);
        assert_eq!(ShopGender::Girl.button(), SHOP_GIRL_CODE);
        assert_eq!(ShopGender::Boy.button(), SHOP_BOY_CODE);
        assert_eq!(
            ShopGender::Girl.eligible_button(),
            SHOP_BOY_CODE,
            "the GIRL arm leaves the BOY face live"
        );
        assert_eq!(
            ShopGender::Boy.eligible_button(),
            SHOP_GIRL_CODE,
            "the BOY arm leaves the GIRL face live"
        );
        assert_eq!(ShopGender::for_record_gender_byte(0), ShopGender::Boy);
        assert_eq!(ShopGender::for_record_gender_byte(1), ShopGender::Girl);
        assert_eq!(ShopGender::for_record_gender_byte(2), ShopGender::Girl);
    }

    #[test]
    fn shop_gender_filter_keeps_only_the_live_face() {
        // Only the two gender codes are state-gated; every other staged
        // control answers on both byte values.
        assert!(shop_gender_kept(SHOP_GIRL_CODE, Some(ShopGender::Boy)));
        assert!(!shop_gender_kept(SHOP_BOY_CODE, Some(ShopGender::Boy)));
        assert!(!shop_gender_kept(SHOP_GIRL_CODE, Some(ShopGender::Girl)));
        assert!(shop_gender_kept(SHOP_BOY_CODE, Some(ShopGender::Girl)));
        assert!(shop_gender_kept(SHOP_GIRL_CODE, None));
        assert!(shop_gender_kept(SHOP_BOY_CODE, None));
        assert!(shop_gender_kept(
            SHOP_CART_RIGHT_CODE,
            Some(ShopGender::Girl)
        ));
    }

    /// CONFIRMED: Guide_Text clamps page-1 to record 12; Guide_Ani runs a 12-record 66 ms cycle. Evidence: ev_992a0d558f3475644791aef3ae0bf355638d6787f94262396902b72ff5a3f6ce; seam: pure frame helper from 0x4f19e0/0x4f0d30/0x42f040.
    #[test]
    fn tutorial_guide_frames_pin_page_records_and_coach_wrap() {
        assert_eq!(
            TutorialGuideFrames::for_page_and_chart_ms(0, 0),
            TutorialGuideFrames {
                instruction: 0,
                coach: 0,
            },
            "entry page keeps record 0"
        );
        assert_eq!(
            TutorialGuideFrames::for_page_and_chart_ms(13, 11 * 0x42),
            TutorialGuideFrames {
                instruction: 12,
                coach: 11,
            },
            "page 13 uses record 12 and the last coach record"
        );
        assert_eq!(
            TutorialGuideFrames::for_page_and_chart_ms(14, 12 * 0x42),
            TutorialGuideFrames {
                instruction: 12,
                coach: 0,
            },
            "past the last page/deadline both records clamp or wrap"
        );
    }

    /// Staged create-room placements mirroring the real 7.55 sheet:
    /// the `Dialog_CreateRoom.ojs` back at (188,71) plus the CREATE
    /// button's dialog-local `.bnd` rect (146,374).
    fn create_room_dialog_placements() -> Vec<ScenePlacement> {
        vec![
            ScenePlacement {
                role: PlacementRole::Single,
                id: "IDC_BACK_DCROOM_1".to_owned(),
                code: 0x2410_0001, // IDC_BACK_DCROOM_1, real 7.55 code
                sprite: Some("Dialog_CreateRoom.ojs".to_owned()),
                rect: Rect {
                    x: 188,
                    y: 71,
                    w: 425,
                    h: 433,
                },
            },
            ScenePlacement {
                role: PlacementRole::Single,
                id: "IDC_BUTTON_DCROOM_CREATE".to_owned(),
                code: CREATE_ROOM_CREATE_CODE,
                sprite: Some("CreateRoom_Create.ojs".to_owned()),
                rect: Rect {
                    x: 146,
                    y: 374,
                    w: 126,
                    h: 45,
                },
            },
        ]
    }

    /// CONFIRMED: create-room children hit at parent origin + bnd rect; verbatim storage center misses. Evidence: ev_9e171cfc0f9c823f4798d0f229184dfdebad3cef451e4ce6f7c6d01c59515485; seam: parent-relative attach 0x50dcc0.
    #[test]
    fn create_room_create_hits_the_parent_offset_rect() {
        // Pinned #114 (`docs/bnd-semantics.md`): child rects are
        // parent-relative in storage, so CREATE answers at the back
        // origin + its `.bnd` rect — (188 + 146 + 63, 71 + 374 + 22)
        // — while the verbatim storage center answers nothing.
        let placements = create_room_dialog_placements();
        assert_eq!(
            create_room_action_at(&placements, 397, 467),
            Some(CreateRoomAction::Commit),
            "CREATE commits at back origin + .bnd center"
        );
        assert_eq!(
            create_room_action_at(&placements, 209, 396),
            None,
            "the verbatim storage center is dialog-local, never a hit"
        );
    }

    /// CONFIRMED: password OK child hits at back origin + local bnd center. Evidence: ev_9e171cfc0f9c823f4798d0f229184dfdebad3cef451e4ce6f7c6d01c59515485; seam: parent-relative attach 0x50dcc0.
    #[test]
    fn password_ok_hits_the_parent_offset_rect() {
        // Same #114 rule for the password sheet: `Dialog_Password.ojs`
        // back at (251,145), OK at dialog-local (52,181).
        let placements = vec![
            ScenePlacement {
                role: PlacementRole::Single,
                id: "IDC_BACK_DPASSWORD_1".to_owned(),
                code: 0x2810_0001, // IDC_BACK_DPASSWORD_1, real 7.55 code
                sprite: Some("Dialog_Password.ojs".to_owned()),
                rect: Rect {
                    x: 251,
                    y: 145,
                    w: 320,
                    h: 221,
                },
            },
            ScenePlacement {
                role: PlacementRole::Single,
                id: "IDC_BUTTON_DPASSWORD_OK".to_owned(),
                code: PASSWORD_OK_CODE,
                sprite: Some("Dialog_PasswordOK.ojs".to_owned()),
                rect: Rect {
                    x: 52,
                    y: 181,
                    w: 107,
                    h: 26,
                },
            },
        ];
        assert_eq!(
            password_action_at(&placements, 356, 339),
            Some(PasswordAction::Commit),
            "OK commits at back origin + .bnd center"
        );
        assert_eq!(
            password_action_at(&placements, 105, 194),
            None,
            "the verbatim storage center is dialog-local, never a hit"
        );
    }

    /// OPEN DEVIATION: emblem plate clip reproduces the Wine sweep bboxes inside the button rect. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: pin the exe plate hover rect/static paint source; seam: measured hover shape.
    #[test]
    fn emblem_plate_clip_matches_the_sweep_bboxes() {
        // The clip reproduces the Wine sweep bboxes on the real
        // button rects (`docs/hover.md`): the position rides the
        // staged rect, the intra-button shape is the measured fact.
        let clip = planet_plate_clip(
            &Rect {
                x: 87,
                y: 32,
                w: 99,
                h: 112,
            },
            PlanetBand::Easy,
        );
        assert_eq!(
            clip,
            Rect {
                x: 94,
                y: 44,
                w: 84,
                h: 18
            }
        );
        let clip = planet_plate_clip(
            &Rect {
                x: 206,
                y: 32,
                w: 99,
                h: 112,
            },
            PlanetBand::Normal,
        );
        assert_eq!(
            clip,
            Rect {
                x: 213,
                y: 44,
                w: 84,
                h: 18
            }
        );
        let clip = planet_plate_clip(
            &Rect {
                x: 313,
                y: 32,
                w: 146,
                h: 112,
            },
            PlanetBand::Hard,
        );
        assert_eq!(
            clip,
            Rect {
                x: 343,
                y: 44,
                w: 84,
                h: 18
            }
        );
    }

    /// OPEN DEVIATION: plate clip shifts with the staged button rect using measured insets. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: pin the exe plate rect relative to the staged control; seam: measured hover shape.
    #[test]
    fn emblem_plate_clip_follows_the_staged_placement() {
        // No board-absolute literals: shifting the staged button rect
        // shifts the plate band identically (the sweep pins only the
        // intra-button shape, `docs/hover.md`) — a hardcoded rect
        // would fail this guard.
        for (band, inset_x) in [
            (PlanetBand::Easy, 7),
            (PlanetBand::Normal, 7),
            (PlanetBand::Hard, 30),
        ] {
            let clip = planet_plate_clip(
                &Rect {
                    x: 500,
                    y: 200,
                    w: 99,
                    h: 112,
                },
                band,
            );
            assert_eq!(
                clip,
                Rect {
                    x: 500 + inset_x,
                    y: 212,
                    w: 84,
                    h: 18,
                }
            );
        }
    }

    fn side_control_text() -> String {
        [
            "NUMBER_OF_STATE 0x03",
            "STATE_SHOP 0x02",
            "{",
            "BOUND \"State_ItemShop.bnd\"",
            "IDC_SHOP 0X00100000",
            "IDC_ITEM 0X10100001 \"Shop_Item.ojs\"",
            "IDC_GEM 0X10100002 \"Shop_ItemGem.ojs\"",
            "}",
            "STATE_PAYMENT 0x01",
            "{",
            "BOUND \"State_Payment.bnd\"",
            "IDC_PAY 0X00100000",
            "IDC_BILL 0X10100001 \"Pay_Bill.ojs\"",
            "}",
            "STATE_PAYMENT2 0x01",
            "{",
            "BOUND \"State_Payment2.bnd\"",
            "IDC_PAY2 0X00100000",
            "IDC_GIFT 0X10100001 \"Pay_Gift.ojs\"",
            "}",
            "",
        ]
        .join("\n")
    }

    /// Minimal container: header + one record + blob (mirrors the
    /// `o2jam-file` synthetic builders).
    fn sprite55_blob(tag: u16, colorkey: u16, w: u16, h: u16, pixels: &[u8]) -> Vec<u8> {
        let mut blob = Vec::new();
        blob.extend_from_slice(&tag.to_le_bytes());
        blob.extend_from_slice(&o2jam_file::SPRITE55_MAGIC.to_le_bytes());
        blob.extend_from_slice(&1u16.to_le_bytes());
        blob.extend_from_slice(&colorkey.to_le_bytes());
        blob.extend_from_slice(&0u16.to_le_bytes());
        blob.extend_from_slice(&0u16.to_le_bytes());
        blob.extend_from_slice(&w.to_le_bytes());
        blob.extend_from_slice(&h.to_le_bytes());
        blob.extend_from_slice(&0u32.to_le_bytes());
        blob.extend_from_slice(&(pixels.len() as u32).to_le_bytes());
        blob.extend_from_slice(&0u32.to_le_bytes());
        blob.extend_from_slice(pixels);
        blob
    }

    fn archive_blob(bodies: &[(&str, &[u8])]) -> Vec<u8> {
        use o2jam_file::{
            OPI_ENTRY_LEN, OPI_HEADER_LEN, OPI_NAME_OFF, OPI_OFFSET_OFF, OPI_RESERVED_OFF,
            OPI_SIZE_OFF,
        };
        let mut blob = vec![0u8; OPI_HEADER_LEN];
        blob[..4].copy_from_slice(&1u32.to_le_bytes());
        blob[4..8].copy_from_slice(&(bodies.len() as u32).to_le_bytes());
        let mut off = OPI_HEADER_LEN as u32;
        let mut table = Vec::new();
        for (name, body) in bodies {
            let mut entry = vec![0u8; OPI_ENTRY_LEN];
            entry[..4].copy_from_slice(&1u32.to_le_bytes());
            entry[OPI_NAME_OFF..OPI_NAME_OFF + name.len()].copy_from_slice(name.as_bytes());
            entry[OPI_OFFSET_OFF..OPI_OFFSET_OFF + 4].copy_from_slice(&off.to_le_bytes());
            entry[OPI_SIZE_OFF..OPI_SIZE_OFF + 4]
                .copy_from_slice(&(body.len() as u32).to_le_bytes());
            entry[OPI_RESERVED_OFF..OPI_RESERVED_OFF + 4]
                .copy_from_slice(&(body.len() as u32).to_le_bytes());
            table.push(entry);
            off += body.len() as u32;
        }
        for body in bodies.iter().map(|(_, body)| body) {
            blob.extend_from_slice(body);
        }
        for entry in table {
            blob.extend_from_slice(&entry);
        }
        blob
    }

    fn bnd_blob(rects: &[(u32, u32, u32, u32)]) -> Vec<u8> {
        let mut blob = vec![0xFF; 4];
        blob.extend_from_slice(&(rects.len() as u16).to_le_bytes());
        for (x1, y1, x2, y2) in rects {
            blob.extend_from_slice(&x1.to_le_bytes());
            blob.extend_from_slice(&y1.to_le_bytes());
            blob.extend_from_slice(&x2.to_le_bytes());
            blob.extend_from_slice(&y2.to_le_bytes());
        }
        blob
    }

    /// CONFIRMED: ALL_SIDE_SCREENS has seven entries. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure side list.
    #[test]
    fn lists_all_seven_side_screens() {
        assert_eq!(ALL_SIDE_SCREENS.len(), 7);
        for side in ALL_SIDE_SCREENS {
            assert!(ALL_SIDE_SCREENS.contains(&side));
        }
    }

    #[test]
    fn shop_maps_to_item_shop_block() {
        assert_eq!(SideScreen::Shop.block_name(), Some(SHOP_BLOCK));
        assert_eq!(SideScreen::Shop.bind_file(), Some(SHOP_BIND_FILE));
        assert_eq!(SideScreen::Shop.state_class(), Some("CStateShop"));
    }

    #[test]
    fn music_shop_maps_to_mshop_block() {
        assert_eq!(SideScreen::MusicShop.block_name(), Some(MUSIC_SHOP_BLOCK));
        assert_eq!(
            SideScreen::MusicShop.bind_file(),
            Some(MUSIC_SHOP_BIND_FILE)
        );
        assert_eq!(SideScreen::MusicShop.state_class(), Some("CStateMShop"));
    }

    /// `CStateMyroom` is a shipped state class: RTTI `.?AVCStateMyroom@@`
    /// (VA `0x67e030`; `ev_9c6a7f6691a4693089979079d8c465a67138f54b5fcb169b5176a14c26b20c0a`)
    /// and the constructor `FUN_004a3560` installs its vftable
    /// (`ev_f32d05291d0b31c67564906d8e376c486dfb8e513ebbce8c77a0cac4da276310`).
    /// Live chain: side entry uses `SideScreen::MyRoom.block_name/bind_file/state_class`.
    #[test]
    fn myroom_maps_to_avatar_room_block() {
        assert_eq!(SideScreen::MyRoom.block_name(), Some(MYROOM_BLOCK));
        assert_eq!(SideScreen::MyRoom.bind_file(), Some(MYROOM_BIND_FILE));
        assert_eq!(SideScreen::MyRoom.state_class(), Some("CStateMyroom"));
    }

    /// CONFIRMED: Planet maps to STATE_PLANET, State_Planet.bnd and CStatePlanet. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pinned side table.
    #[test]
    fn planet_maps_to_solo_mission_block() {
        assert_eq!(SideScreen::Planet.block_name(), Some(PLANET_BLOCK));
        assert_eq!(SideScreen::Planet.bind_file(), Some(PLANET_BIND_FILE));
        assert_eq!(SideScreen::Planet.state_class(), Some("CStatePlanet"));
    }

    #[test]
    fn side_bgm_cues_follow_the_pinned_table() {
        assert_eq!(SideScreen::Shop.bgm_cue(), (4, true));
        assert_eq!(SideScreen::MusicShop.bgm_cue(), (10, true));
        assert_eq!(SideScreen::MyRoom.bgm_cue(), (5, true));
        assert_eq!(SideScreen::Planet.bgm_cue(), (9, true));
        assert_eq!(SideScreen::Payment.bgm_cue(), (3, true));
        assert_eq!(
            SideScreen::Lanking.bgm_cue(),
            (o2jam_audio::BGM_SILENCE_ID, false)
        );
        assert_eq!(
            SideScreen::Tutorial.bgm_cue(),
            (o2jam_audio::BGM_SILENCE_ID, false)
        );
    }

    /// CONFIRMED: planet_hit resolves HARD/NORMAL/EASY/FREE/DRUM center rects in strip order. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pinned bnd geometry helper.
    #[test]
    fn planet_button_hits_follow_the_pinned_bnd_rects() {
        // Hit-test inverse of the pinned `State_Planet.bnd` rects
        // (docs/planet.md bind walk): the buttons do NOT run
        // left-to-right in file order — HARD sits center at x313.
        let center = |rect: &Rect| (rect.x + rect.w as i32 / 2, rect.y + rect.h as i32 / 2);
        let (hard_x, hard_y) = center(&PLANET_HARD_RECT);
        let (normal_x, normal_y) = center(&PLANET_NORMAL_RECT);
        let (easy_x, easy_y) = center(&PLANET_EASY_RECT);
        let (free_x, free_y) = center(&PLANET_FREE_RECT);
        let (drum_x, drum_y) = center(&PLANET_DRUM_RECT);
        assert_eq!(planet_hit(hard_x, hard_y), Some(PlanetHit::Hard));
        assert_eq!(planet_hit(normal_x, normal_y), Some(PlanetHit::Normal));
        assert_eq!(planet_hit(easy_x, easy_y), Some(PlanetHit::Easy));
        assert_eq!(planet_hit(free_x, free_y), Some(PlanetHit::Free));
        assert_eq!(planet_hit(drum_x, drum_y), Some(PlanetHit::Drum));
        // Buttons are disjoint bands across the same strip.
        assert!(hard_x > normal_x && normal_x > easy_x);
        assert!(free_x > drum_x && drum_x > hard_x);
        let _ = (easy_y, drum_y);
    }

    /// CONFIRMED: planet hit rects are left/top inclusive and right/bottom exclusive. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: shared rect_hit convention.
    #[test]
    fn planet_button_hit_edges_are_exclusive() {
        // Right/bottom edges exclusive, tops/lefts inclusive — the
        // shared `rect_hit` convention the staged path already uses.
        assert_eq!(planet_hit(313, 32), Some(PlanetHit::Hard));
        assert_eq!(planet_hit(458, 143), Some(PlanetHit::Hard));
        assert_eq!(planet_hit(459, 32), None);
        assert_eq!(planet_hit(313, 144), None);
        assert_eq!(planet_hit(86, 32), None);
        // The strip between buttons and the promotion image hits
        // nothing (rect 11 starts at y163).
        assert_eq!(planet_hit(400, 150), None);
    }

    /// CONFIRMED: FREE 0x19201005 and DRUM 0x19201006 hit rects but select no band. Evidence: ev_1f90400ce7f174dd84088f488e8fabd32fb4a1633ddbb018117a84257ee208a6, ev_2b4c079acb16f7951c5cb89a342d7b2caa3ce33bfce6c8b9c8ad0a3ef16f473b; seam: ctor disables both faces; pure selection model.
    #[test]
    fn planet_free_and_drum_clicks_stay_unbound() {
        // P0: FREE (tutorial) and DRUM (quest) back ends were never
        // wired; their clicks hit the pinned rects but must not
        // select anything or advance any flow.
        let mut selection = PlanetSelection::new();
        assert_eq!(selection.band(), None);
        let free = selection.click(614 + 49, 32 + 56).unwrap();
        assert_eq!(free, PlanetHit::Free);
        assert_eq!(free.band(), None);
        assert_eq!(selection.band(), None, "FREE click must stay unbound");
        let drum = selection.click(510 + 49, 32 + 56).unwrap();
        assert_eq!(drum, PlanetHit::Drum);
        assert_eq!(selection.band(), None, "DRUM click must stay unbound");
        // HARD then records the pick; FREE again does not clear it.
        selection.click(313 + 73, 32 + 56);
        assert_eq!(selection.band(), Some(PlanetBand::Hard));
        selection.click(614 + 49, 32 + 56);
        assert_eq!(selection.band(), Some(PlanetBand::Hard));
    }

    /// CONFIRMED: planet_band_rect maps bands to pinned rects. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pinned bnd geometry helper.
    #[test]
    fn planet_band_rects_match_the_pinned_buttons() {
        assert_eq!(planet_band_rect(PlanetBand::Hard), PLANET_HARD_RECT);
        assert_eq!(planet_band_rect(PlanetBand::Normal), PLANET_NORMAL_RECT);
        assert_eq!(planet_band_rect(PlanetBand::Easy), PLANET_EASY_RECT);
    }

    /// CONFIRMED: planet_action_for_code maps emblem codes to bands, FREE/DRUM none, disc/promo codes to actions. Evidence: ev_2b4c079acb16f7951c5cb89a342d7b2caa3ce33bfce6c8b9c8ad0a3ef16f473b; seam: pure dispatch decoder; 0x48e280 confirms 0x19201002..06 emblem range.
    #[test]
    fn planet_dispatch_table_maps_codes_to_actions() {
        // One table, keyed by control code — the game never branches
        // per-button. Emblems name their family band; the dimmed
        // emblems name none (P0); power and gear name their dialogs.
        assert_eq!(
            planet_action_for_code(PLANET_BUTTON_HARD_CODE),
            Some(PlanetAction::Emblem {
                band: Some(PlanetBand::Hard)
            })
        );
        assert_eq!(
            planet_action_for_code(PLANET_BUTTON_NORMAL_CODE),
            Some(PlanetAction::Emblem {
                band: Some(PlanetBand::Normal)
            })
        );
        assert_eq!(
            planet_action_for_code(PLANET_BUTTON_EASY_CODE),
            Some(PlanetAction::Emblem {
                band: Some(PlanetBand::Easy)
            })
        );
        assert_eq!(
            planet_action_for_code(PLANET_BUTTON_FREE_CODE),
            Some(PlanetAction::Emblem { band: None })
        );
        assert_eq!(
            planet_action_for_code(PLANET_BUTTON_DRUM_CODE),
            Some(PlanetAction::Emblem { band: None })
        );
        assert_eq!(
            planet_action_for_code(PLANET_EXIT_CODE),
            Some(PlanetAction::QuitConfirm)
        );
        assert_eq!(
            planet_action_for_code(PLANET_OPTION_CODE),
            Some(PlanetAction::OptionsDialog)
        );
        assert_eq!(
            planet_action_for_code(PLANET_PROMO_LEFT_CODE),
            Some(PlanetAction::Promo {
                cell: PlanetPromo::Left
            })
        );
        assert_eq!(
            planet_action_for_code(PLANET_PROMO_STOP_CODE),
            Some(PlanetAction::Promo {
                cell: PlanetPromo::Stop
            })
        );
        assert_eq!(
            planet_action_for_code(PLANET_PROMO_RIGHT_CODE),
            Some(PlanetAction::Promo {
                cell: PlanetPromo::Right
            })
        );
        // Self/BACK codes never dispatch.
        assert_eq!(planet_action_for_code(0x1900_0000), None);
    }

    /// CONFIRMED: promo cells answer inside staged rects and nowhere with no placements. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: staged-only geometry (ADR-0003).
    #[test]
    fn planet_promo_cells_answer_clicks_at_their_staged_rects() {
        // Staged placements carry the parsed `.bnd` rects verbatim
        // (rects 12..14: LEFT (353,511)-(379,535), STOP
        // (387,511)-(413,535), RIGHT (421,511)-(447,535) —
        // `docs/planet.md` bind walk, ordinal pairing). Each cell
        // answers inside its rect and stays silent outside it.
        let staged = vec![
            ScenePlacement {
                role: PlacementRole::Single,
                id: "IDC_BUTTON_SPLANET_PROMOTION_LEFT".to_owned(),
                code: PLANET_PROMO_LEFT_CODE,
                sprite: None,
                rect: Rect {
                    x: 353,
                    y: 511,
                    w: 26,
                    h: 24,
                },
            },
            ScenePlacement {
                role: PlacementRole::Single,
                id: "IDC_BUTTON_SPLANET_PROMOTION_PLAYSTOP".to_owned(),
                code: PLANET_PROMO_STOP_CODE,
                sprite: None,
                rect: Rect {
                    x: 387,
                    y: 511,
                    w: 26,
                    h: 24,
                },
            },
            ScenePlacement {
                role: PlacementRole::Single,
                id: "IDC_BUTTON_SPLANET_PROMOTION_RIGHT".to_owned(),
                code: PLANET_PROMO_RIGHT_CODE,
                sprite: None,
                rect: Rect {
                    x: 421,
                    y: 511,
                    w: 26,
                    h: 24,
                },
            },
        ];
        assert_eq!(
            planet_action_at(&staged, 366, 523),
            Some(PlanetAction::Promo {
                cell: PlanetPromo::Left
            })
        );
        assert_eq!(
            planet_action_at(&staged, 400, 523),
            Some(PlanetAction::Promo {
                cell: PlanetPromo::Stop
            })
        );
        assert_eq!(
            planet_action_at(&staged, 434, 523),
            Some(PlanetAction::Promo {
                cell: PlanetPromo::Right
            })
        );
        assert_eq!(planet_action_at(&staged, 400, 500), None);
        // Without staged art the promo cells are unpinned: no
        // fallback literals (ADR-0003), so clicks land nowhere.
        assert_eq!(planet_action_at(&[], 366, 523), None);
        assert_eq!(planet_action_at(&[], 400, 523), None);
        assert_eq!(planet_action_at(&[], 434, 523), None);
    }

    /// CONFIRMED: staged placements win over pinned fallback rects for EXIT/emblem/OPTION. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: staged geometry + pinned fallback helper.
    #[test]
    fn planet_dispatch_hit_tests_the_staged_bnd_rects() {
        // Staged placements win: the EXIT action resolves through
        // the placement carrying the exit code and its parsed rect,
        // wherever that rect sits (here deliberately off-fallback).
        let staged = vec![ScenePlacement {
            role: PlacementRole::Single,
            id: "IDC_BUTTON_SPLANET_EXIT".to_owned(),
            code: PLANET_EXIT_CODE,
            sprite: Some("Planet_Btn_Exit.ojs".to_owned()),
            rect: Rect {
                x: 10,
                y: 10,
                w: 20,
                h: 20,
            },
        }];
        assert_eq!(
            planet_action_at(&staged, 15, 15),
            Some(PlanetAction::QuitConfirm)
        );
        assert_eq!(planet_action_at(&staged, 15, 35), None);
        // Without placements the pinned fallback still resolves the
        // emblems and both MENU discs (art-less parity).
        assert_eq!(
            planet_action_at(&[], 386, 88),
            Some(PlanetAction::Emblem {
                band: Some(PlanetBand::Hard)
            })
        );
        assert_eq!(
            planet_action_at(&[], 769, 580),
            Some(PlanetAction::QuitConfirm)
        );
        assert_eq!(
            planet_action_at(&[], 729, 580),
            Some(PlanetAction::OptionsDialog)
        );
        assert_eq!(planet_action_at(&[], 400, 300), None);
    }

    /// CONFIRMED: five emblem captions decode from exe CP949 bytes and the quit message bytes at file 0x247258/0x2472af decode from the exe string. Evidence: ev_c205e126dd3aadac136d658344a3ff2ed06214b2e9e09f4da09160a6c9ca4fcc, ev_1215eb0b9ff3146680c84b630c52cc4f66298743119c2249544dcbf66b4c4e51, ev_cee8ee7391f397b72ca1b966ec78ca5ebecf7ea7b703d68180d0d4ad60d4b1a1; seam: caption lookup helper.
    #[test]
    fn planet_emblem_captions_decode_to_the_pinned_strings() {
        // Each caption's CP949 bytes decode to its `docs/planet.md`
        // runtime string (file offsets in the table doc above); the quit
        // message is file 0x247258 / duplicate 0x2472af.
        let pinned = [
            (PLANET_TEXT_HARD_CODE, "신의손 (고급)"),
            (PLANET_TEXT_NORMAL_CODE, "고수손 (중급)"),
            (PLANET_TEXT_EASY_CODE, "사람손 (초급)"),
            (PLANET_TEXT_FREE_CODE, "튜토리얼"),
            (PLANET_TEXT_DRUM_CODE, "퀘스트"),
        ];
        assert_eq!(PLANET_CAPTIONS.len(), pinned.len());
        for ((code, expected), caption) in pinned.iter().zip(PLANET_CAPTIONS.iter()) {
            assert_eq!(caption.code, *code);
            assert_eq!(
                planet_caption_for_code(*code),
                Some(*caption),
                "caption lookup for {code:#x}"
            );
            assert_eq!(
                o2jam_text::decode_cp949(caption.cp949).expect("pinned CP949"),
                *expected
            );
        }
        assert_eq!(planet_caption_for_code(0x1940_0006), None);
        assert_eq!(
            o2jam_text::decode_cp949(QUIT_MESSAGE_CP949).expect("quit CP949"),
            "게임을 종료하시겠습니까?"
        );
    }

    /// OPEN DEVIATION: option tabs name blocks/bind/exit codes; first-open tab Sound is capture-pinned. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: static first-open tab selection or qualified capture; seam: tab table helper.
    #[test]
    fn planet_option_tabs_name_their_blocks_and_exits() {
        assert_eq!(PlanetOptionTab::Key.block_name(), "DIALOG_OPTION_KEY");
        assert_eq!(PlanetOptionTab::Sound.block_name(), "DIALOG_OPTION_SOUND");
        assert_eq!(PlanetOptionTab::Game.block_name(), "DIALOG_OPTION_GAME");
        assert_eq!(PlanetOptionTab::Key.bind_file(), "Dialog_Option_Key.bnd");
        assert_eq!(
            PlanetOptionTab::Sound.bind_file(),
            "Dialog_Option_Sound.bnd"
        );
        assert_eq!(PlanetOptionTab::Game.bind_file(), "Dialog_Option_Game.bnd");
        assert_eq!(PlanetOptionTab::Key.exit_code(), 0x2520_0017);
        assert_eq!(PlanetOptionTab::Sound.exit_code(), 0x2620_0012);
        assert_eq!(PlanetOptionTab::Game.exit_code(), 0x2F20_000F);
        // First-open sheet pinned by the exe b3/b4 gear captures:
        // manifest `4f0428d0…` / `e2241ab5…`, `options.png`
        // `333f9bae…` / `6d17a781…` — four volume sliders.
        assert_eq!(PLANET_OPTION_FIRST_TAB, PlanetOptionTab::Sound);
    }

    /// Lanking is display-only: no `CStateLanking` RTTI class and no
    /// state-install factory arm (`docs/parity/lanking-statics.md`;
    /// fresh decompile `ev_dca831cfcf6db192b0af78e8528a98b5d597ffb6c4824b2082bef63411103cdc`
    /// covers the row handler only, no state class). Seam: table lookup.
    #[test]
    fn lanking_is_display_only_without_state_class() {
        assert_eq!(SideScreen::Lanking.block_name(), Some(LANKING_BLOCK));
        assert_eq!(SideScreen::Lanking.bind_file(), Some(LANKING_BIND_FILE));
        assert_eq!(SideScreen::Lanking.state_class(), None);
    }

    /// Seam: pure staging table. `CDPayment` covers both billing views
    /// (`docs/parity/payment.md:1`, `docs/parity/payment.md:51`); the block
    /// and bind names come from `Interface1.opi` (sha256
    /// `d66541198965d622ff0177b306d916885ae4d64ae07b2c2264fcbdd850d50584`;
    /// `ev_3e032b729b8bc256b01c7cbd76053dbf6d11e6dda77ba8dc1bf70abd557f360d`).
    #[test]
    fn payment_covers_both_billing_views() {
        assert_eq!(SideScreen::Payment.block_name(), Some(PAYMENT_BLOCK));
        assert_eq!(SideScreen::Payment.bind_file(), Some(PAYMENT_BIND_FILE));
        assert_eq!(SideScreen::Payment.state_class(), Some("CDPayment"));
        assert_eq!(PAYMENT2_BLOCK, "STATE_PAYMENT2");
        assert_eq!(PAYMENT2_BIND_FILE, "State_Payment2.bnd");
    }

    /// CONFIRMED: Tutorial side has no block/bind but CStateTutorial and Playing_TutorialBG backdrop. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: side table helper.
    #[test]
    fn tutorial_is_stub_with_backdrop_art() {
        assert_eq!(SideScreen::Tutorial.block_name(), None);
        assert_eq!(SideScreen::Tutorial.bind_file(), None);
        assert_eq!(SideScreen::Tutorial.state_class(), Some("CStateTutorial"));
        assert_eq!(TUTORIAL_BACKGROUND_SPRITE, "Playing_TutorialBG.ojs");
    }

    /// CONFIRMED: Channel/Room/Waiting can visit every side screen. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: lifecycle side-lobby table.
    #[test]
    fn lobbies_visit_every_side_screen() {
        for lobby in [Screen::Channel, Screen::Room, Screen::Waiting] {
            for side in ALL_SIDE_SCREENS {
                assert!(can_visit_side(lobby, side), "{lobby:?} -> {side:?}");
            }
        }
    }

    /// CONFIRMED: Avi/Loading/Playing/Result cannot open side screens. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: lifecycle transition table.
    #[test]
    fn main_flow_never_opens_side_screens() {
        for screen in [
            Screen::Avi,
            Screen::Loading,
            Screen::Playing,
            Screen::Result,
        ] {
            for side in ALL_SIDE_SCREENS {
                assert!(!can_visit_side(screen, side), "{screen:?} -> {side:?}");
            }
        }
    }

    /// Seam: pure side-return table (lobby set includes Waiting); no exe
    /// runtime claim.
    #[test]
    fn every_side_returns_to_any_lobby() {
        for side in ALL_SIDE_SCREENS {
            for lobby in [Screen::Channel, Screen::Room, Screen::Waiting] {
                assert!(can_return_side(side, lobby), "{side:?} -> {lobby:?}");
            }
        }
    }

    /// CONFIRMED: side screens cannot return directly to main-flow screens. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: lifecycle transition table.
    #[test]
    fn sides_never_return_to_main_flow() {
        for side in ALL_SIDE_SCREENS {
            for screen in [
                Screen::Avi,
                Screen::Loading,
                Screen::Playing,
                Screen::Result,
            ] {
                assert!(!can_return_side(side, screen), "{side:?} -> {screen:?}");
            }
        }
    }

    /// Seam: pure code range; exe FUN_004b22d0 dispatch range is
    /// 0x16201003 < code < 0x1620100c and FUN_0048c810 offsets the run
    /// (ev_98ee4c505dfabb8350bfd7728ff7099122b93628cec9aea80cceb36682b237d4,
    /// ev_cc639d0f6c8ae855d7051a57eddd561a0858f445dc6a8082d8936be48d47d731).
    #[test]
    fn waiting_team_codes_map_run_to_zero_through_seven() {
        assert_eq!(waiting_team_for_code(WAITING_TEAM_FIRST_CODE), Some(0));
        assert_eq!(waiting_team_for_code(0x1620_1005), Some(1));
        assert_eq!(waiting_team_for_code(WAITING_TEAM_LAST_CODE), Some(7));
        assert_eq!(waiting_team_for_code(0x1620_1003), None);
        assert_eq!(waiting_team_for_code(0x1620_100C), None);
    }

    /// CONFIRMED: create-room and password code tables map every declared control. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure dispatch tables.
    #[test]
    fn create_room_dialog_dispatch_names_every_control() {
        assert_eq!(
            create_room_action_for_code(CREATE_ROOM_CREATE_CODE),
            Some(CreateRoomAction::Commit)
        );
        assert_eq!(
            create_room_action_for_code(CREATE_ROOM_CANCEL_CODE),
            Some(CreateRoomAction::Cancel)
        );
        assert_eq!(
            create_room_action_for_code(CREATE_ROOM_NORMAL_MODE_CODE),
            Some(CreateRoomAction::NormalMode)
        );
        assert_eq!(
            create_room_action_for_code(CREATE_ROOM_LIVE_MODE_CODE),
            Some(CreateRoomAction::LiveMode)
        );
        assert_eq!(
            create_room_action_for_code(CREATE_ROOM_3KEY_MODE_CODE),
            Some(CreateRoomAction::ThreeKey)
        );
        assert_eq!(
            create_room_action_for_code(CREATE_ROOM_7KEY_MODE_CODE),
            Some(CreateRoomAction::SevenKey)
        );
        assert_eq!(
            create_room_action_for_code(CREATE_ROOM_TITLE_CODE),
            Some(CreateRoomAction::FocusTitle)
        );
        assert_eq!(
            create_room_action_for_code(CREATE_ROOM_PASSWORD_CODE),
            Some(CreateRoomAction::FocusPassword)
        );
        assert_eq!(create_room_action_for_code(0x2400_0000), None);
        assert_eq!(
            password_action_for_code(PASSWORD_OK_CODE),
            Some(PasswordAction::Commit)
        );
        assert_eq!(
            password_action_for_code(PASSWORD_CANCEL_CODE),
            Some(PasswordAction::Cancel)
        );
    }

    /// CONFIRMED: eight CP949 default titles match exe bytes and index wraps mod 8. Evidence: ev_0c6bcb85bcf2972e8214fef4004488a21b281172d0231723ef4a0efe5e9e9279, ev_51f15a4db3407e89e161e58aed9fc0f566e778416dc8615446f8a0f0296e260d, ev_8037679129712a817bf44909983565886e6170f9f8d7c2c04b7a527ccacce2e8; seam: exe data + xref 0x436a5d picker wrap.
    #[test]
    fn default_room_titles_are_the_eight_pinned_exe_entries() {
        // seam: the pin is the table itself — OTwo.exe 7.55
        // `83a04541…` file `0x244b50`–`0x244bec` (CP949, 18–21 bytes
        // each, behind the pointer table at file `0x244c08`).
        assert_eq!(
            DEFAULT_ROOM_TITLES,
            [
                "니들이 리듬을 알아?!",
                "자나깨나 두들겨보세!!",
                "신나게 두들겨보자!",
                "키보드는 부수지마!!",
                "따라올테면 따라와봐!",
                "짜릿한 콤보의 쾌감!",
                "신나는 음악을 즐겨봐!",
                "손가락이 부서지도록!",
            ]
        );
        for (index, title) in DEFAULT_ROOM_TITLES.iter().enumerate() {
            assert_eq!(default_room_title(index), *title);
        }
        assert_eq!(
            default_room_title(DEFAULT_ROOM_TITLES.len()),
            DEFAULT_ROOM_TITLES[0],
            "the exe's `% 8` wraps an out-of-range index"
        );
    }

    /// CONFIRMED: prefilled default title starts selected; typing replaces and backspace clears. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: shell edit form model.
    #[test]
    fn prefilled_default_title_is_selected_so_edits_replace_it() {
        let mut form = CreateRoomForm::with_default_title(default_room_title(2));
        assert!(form.title_selected);
        form.push_title_char('J');
        assert_eq!(form.title, "J", "one typed char replaces the default");
        form.push_title_char('a');
        assert_eq!(form.title, "Ja");

        let mut cleared = CreateRoomForm::with_default_title(default_room_title(0));
        cleared.pop_title();
        assert_eq!(cleared.title, "", "backspace clears the selected default");
        cleared.pop_title();
        assert_eq!(cleared.title, "", "an empty title stays empty");
    }

    /// CONFIRMED: commit needs title and modes; password placeholder is 0x31 '1' with zero levels. Evidence: ev_d443b0b75d13635920c345529fde34cec57060add7c18806934f30cfdfbfae90, ev_2b4c079acb16f7951c5cb89a342d7b2caa3ce33bfce6c8b9c8ad0a3ef16f473b; seam: form-to-wire mapping; exe 0x436360.
    #[test]
    fn create_room_form_commit_gates_title_and_locks_password() {
        let mut form = CreateRoomForm::new();
        assert!(form.commit().is_none());
        for ch in "Jam Room".chars() {
            form.push_title_char(ch);
        }
        assert!(form.commit().is_none(), "unset modes refuse commit");
        form.live_battle = Some(false);
        form.seven_key = Some(false);
        let open = form.commit().expect("titled form commits");
        assert_eq!(open.title, "Jam Room");
        assert!(!open.has_password);
        // seam: pure form-to-wire mapping. The exe's 2004 builder writes
        // `0x31` into the password buffer when no password was typed
        // (VA `0x43644f`, file `0x3644f`) and sends the two level bytes
        // from `+0x212`/`+0x213` (files `0x36520`, `0x36564`), both zero.
        assert_eq!(open.password, "1");
        assert_eq!((open.min_level, open.max_level), (0, 0));
        form.push_password_char('x');
        let locked = form.commit().expect("titled form commits");
        assert!(locked.has_password);
        assert_eq!(locked.password, "x");
    }

    /// The change-title open (`FUN_004351e0`, VA `0x4351e0`, file
    /// `0x351e0`) seeds the form from the room-info words and relights
    /// the two faces its compares name: mode `0` lights NORMAL, mode `1`
    /// lights LIVE, key `0` lights 3KEY and key `2` lights 7KEY. Any
    /// other byte leaves that pair dark, exactly as the arm's two
    /// `== 0`/`== 1` and `== 0`/`== 2` compares do.
    /// CONFIRMED: change-title open seeds title/password/levels and lights mode/key faces from bytes 0/1 and 0/2. Evidence: ev_2b4c079acb16f7951c5cb89a342d7b2caa3ce33bfce6c8b9c8ad0a3ef16f473b; seam: sheet-open form mapping; exe 0x4351e0.
    #[test]
    fn change_title_form_maps_the_room_info_bytes_to_the_lit_faces() {
        let seven_key = RoomInfoWords {
            title: "Jam".to_owned(),
            password: "pw".to_owned(),
            password_flagged: true,
            min_level: 3,
            max_level: 40,
            key_mode: 2,
            game_mode: 1,
            info_word: 757,
        };
        let form = CreateRoomForm::for_change_title(&seven_key);
        assert_eq!(form.title, "Jam");
        assert!(
            form.title_selected,
            "the open writes the title and selects it"
        );
        assert_eq!(form.password, "pw");
        assert!(form.password_flagged);
        assert_eq!((form.min_level, form.max_level), (3, 40));
        assert_eq!(form.seven_key, Some(true), "key byte 2 lights 7KEY");
        assert_eq!(form.live_battle, Some(true), "mode byte 1 lights LIVE");

        let three_key = RoomInfoWords {
            key_mode: 0,
            game_mode: 0,
            ..Default::default()
        };
        let form = CreateRoomForm::for_change_title(&three_key);
        assert_eq!(form.seven_key, Some(false), "key byte 0 lights 3KEY");
        assert_eq!(form.live_battle, Some(false), "mode byte 0 lights NORMAL");
        assert!(!form.title_selected, "an empty title selects nothing");

        let five_key = RoomInfoWords {
            key_mode: 1,
            game_mode: 2,
            ..Default::default()
        };
        let form = CreateRoomForm::for_change_title(&five_key);
        assert_eq!(form.seven_key, None, "key byte 1 lights neither key face");
        assert_eq!(
            form.live_battle, None,
            "the fresh-open sentinel lights no mode face"
        );
        assert!(
            form.change_room_info(0).is_none(),
            "a form with no mode or key face refuses the shared validator"
        );
    }

    /// The `8` arm's body: the same seven fields as the 2004 arm, but
    /// the tail is the whole room-info dword `0x7789d8`, and neither arm
    /// injects the `0x31` placeholder (VA `0x43644f`, file `0x3644f`).
    /// The flag byte `+0x205` is the sheet's own: the open seeds it from
    /// `0x7789d4` and the validator stamps it to `1` when the password
    /// edit holds text (file `0x36be6`), so typed text does raise it.
    /// CONFIRMED: word-8 body carries +0x205 flag, +0x212/+0x213 levels and room-info dword, with no 0x31 placeholder. Evidence: ev_d443b0b75d13635920c345529fde34cec57060add7c18806934f30cfdfbfae90; seam: form-to-wire mapping; exe 0x436360.
    #[test]
    fn change_room_info_body_carries_the_flag_byte_without_the_0x31_placeholder() {
        let mut form = CreateRoomForm::for_change_title(&RoomInfoWords {
            title: "Jam".to_owned(),
            password: String::new(),
            password_flagged: false,
            min_level: 0,
            max_level: 0,
            key_mode: 0,
            game_mode: 0,
            info_word: 0,
        });
        let body = form.change_room_info(0).expect("a filled form commits");
        assert_eq!(body.title, "Jam");
        assert!(!body.has_password);
        assert_eq!(body.password, "", "the 8 arm sends no password text");
        assert_eq!(
            body.encode_body(),
            b"Jam\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00"
        );

        form.push_password_char('7');
        let stamped = form.change_room_info(0).expect("a filled form commits");
        assert!(
            stamped.has_password,
            "the validator stamps +0x205 to 1 when the password edit holds text (file 0x36be6)"
        );
        assert_eq!(stamped.password, "7", "the text rides the body");

        form.password_flagged = true;
        let seeded = form
            .change_room_info(0x1000_002f)
            .expect("a filled form commits");
        assert!(
            seeded.has_password,
            "the seeded sheet flag byte rides the wire"
        );
        assert_eq!(seeded.password, "7");
        assert_eq!(seeded.room_info, 0x1000_002f);

        // The seeded byte survives an emptied edit: no arm clears `+0x205`.
        let cleared = CreateRoomForm::for_change_title(&RoomInfoWords {
            title: "Jam".to_owned(),
            password: String::new(),
            password_flagged: true,
            min_level: 0,
            max_level: 0,
            key_mode: 0,
            game_mode: 0,
            info_word: 0,
        });
        let still_locked = cleared.change_room_info(0).expect("a filled form commits");
        assert!(
            still_locked.has_password,
            "an emptied password edit leaves the seeded flag byte set"
        );
        assert_eq!(still_locked.password, "");
    }

    /// The 3001 answer rewrites both strings, the five descriptor bytes
    /// and ORs its word's high nibble into the room-info dword's bits
    /// 28..31 (`FUN_0055ca00`, VA `0x55ca00`, file `0x15ca00`).
    /// CONFIRMED: 0x55ca00 reads two strings, five bytes and a u16; high nibble ORs into bits 28..31 over the song id. Evidence: ev_122b709d5244929e00b87623043ea8d3936f5c83e73dfe14229ca2eeff228334; seam: pure wire-fold model.
    #[test]
    fn room_info_words_fold_the_3001_answer_over_the_song_id() {
        let mut words = RoomInfoWords {
            title: "old".to_owned(),
            info_word: 757,
            ..Default::default()
        };
        words.apply_key_mode_descriptor(&KeyModeDescriptorChanged {
            first_string: "new".to_owned(),
            second_string: "pw".to_owned(),
            flag_bytes: [1, 3, 40, 2, 1],
            member_word_flag: 0x9000,
        });
        assert_eq!(words.title, "new");
        assert_eq!(words.password, "pw");
        assert!(words.password_flagged);
        assert_eq!((words.min_level, words.max_level), (3, 40));
        assert_eq!(words.key_mode, 2);
        assert_eq!(words.game_mode, 1);
        assert_eq!(
            words.info_word, 0x9000_02f5,
            "the nibble lands in bits 28..31 and the song id survives"
        );
        words.set_song_id(0x0102);
        assert_eq!(words.info_word, 0x9000_0102);
    }

    /// A joined snapshot seeds the four words it carries: title, key
    /// byte, mode byte and the room song id.
    /// CONFIRMED: joined room seeds title, key/mode bytes and song id; sheet words are 7 and 8. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: shell state mapping.
    #[test]
    fn room_info_words_seed_from_the_joined_room() {
        let room = JoinedRoom {
            member_id: 0,
            team: 0,
            title: "Lobby".to_owned(),
            music_id: 757,
            arena: 1,
            key_mode: 2,
            game_mode: 0,
            difficulty: 0,
            speed: 1,
            has_super_manager: false,
            user_count: 2,
            slots: Vec::new(),
            skills: Vec::new(),
            premium: false,
            champion: None,
            champion_streak: None,
        };
        let words = RoomInfoWords::from_joined_room(&room);
        assert_eq!(words.title, "Lobby");
        assert_eq!(words.key_mode, 2);
        assert_eq!(words.game_mode, 0);
        assert_eq!(words.info_word, 757);
        assert_eq!(CreateSheetMode::Create.word(), 7);
        assert_eq!(CreateSheetMode::ChangeTitle.word(), 8);
    }

    /// The mode faces refuse on sheet word `8` only, and the caption
    /// they paint is the pinned literal at file `0x244df4`. Both halves
    /// are written out here so a wrong port breaks this test without the
    /// production constants deciding their own expectation.
    /// CONFIRMED: sheet word 8 refuses mode faces; hint literal is the 48 CP949 bytes at 0x644df4. Evidence: ev_70dd06acfecad1660880e736e59dcb5be928b86e293fe1fb83709cbfd8d9cb75, ev_2b4c079acb16f7951c5cb89a342d7b2caa3ce33bfce6c8b9c8ad0a3ef16f473b; seam: pure sheet-mode table.
    #[test]
    fn change_sheet_refuses_mode_faces_and_pins_the_hint_bytes() {
        assert!(
            !CreateSheetMode::Create.refuses_mode_faces(),
            "sheet word 7 keeps both mode faces working"
        );
        assert!(
            CreateSheetMode::ChangeTitle.refuses_mode_faces(),
            "sheet word 8 refuses both mode faces"
        );
        assert_eq!(
            CreateSheetHint::ChangeTitleModeFixed.message(),
            &[
                0xB9, 0xE6, 0xBC, 0xB3, 0xC1, 0xA4, 0x20, 0xBA, 0xAF, 0xB0, 0xE6, 0xBF, 0xA1, 0xBC,
                0xAD, 0xB4, 0xC2, 0x20, 0xB0, 0xD4, 0xC0, 0xD3, 0xB8, 0xF0, 0xB5, 0xE5, 0xB8, 0xA6,
                0x20, 0xBA, 0xAF, 0xB0, 0xE6, 0xC7, 0xD2, 0x20, 0xBC, 0xF6, 0x20, 0xBE, 0xF8, 0xBD,
                0xC0, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E,
            ],
            "the 48 CP949 bytes of file 0x244df4, in order"
        );
    }

    /// CONFIRMED: commit refuses empty/blank title or unset modes. Evidence: ev_2b4c079acb16f7951c5cb89a342d7b2caa3ce33bfce6c8b9c8ad0a3ef16f473b; seam: form validator model; exe 0x436ac0.
    #[test]
    fn create_room_form_refuses_empty_or_blank_title_and_unset_modes() {
        let mut form = CreateRoomForm::new();
        form.live_battle = Some(false);
        form.seven_key = Some(false);
        assert!(form.commit().is_none(), "empty title refuses");
        for ch in "   ".chars() {
            form.push_title_char(ch);
        }
        assert!(form.commit().is_none(), "all-space title refuses");
        let mut form = CreateRoomForm::new();
        for ch in "Jam Room".chars() {
            form.push_title_char(ch);
        }
        form.live_battle = Some(true);
        form.seven_key = Some(true);
        // modes set -> commits
        assert!(form.commit().is_some());
        // unset game mode refuses
        let mut form = CreateRoomForm::new();
        for ch in "Jam Room".chars() {
            form.push_title_char(ch);
        }
        form.seven_key = Some(false);
        assert!(form.commit().is_none(), "unset game mode refuses");
        // unset key mode refuses
        let mut form = CreateRoomForm::new();
        for ch in "Jam Room".chars() {
            form.push_title_char(ch);
        }
        form.live_battle = Some(false);
        assert!(form.commit().is_none(), "unset key mode refuses");
    }

    /// CONFIRMED: mode bytes are Normal 0 / Live 1 and 3-key 0 / 7-key 2. Evidence: ev_d443b0b75d13635920c345529fde34cec57060add7c18806934f30cfdfbfae90; seam: pure mode-byte mapping; exe 0x436360.
    #[test]
    fn create_room_form_mode_bytes_match_exe() {
        let mut form = CreateRoomForm::new();
        for ch in "Jam Room".chars() {
            form.push_title_char(ch);
        }
        form.live_battle = Some(false);
        form.seven_key = Some(false);
        let normal = form.commit().unwrap();
        assert_eq!(normal.game_mode, GameMode::Normal);
        assert_eq!(normal.game_mode.as_u8(), 0);
        assert_eq!(normal.key_mode, KeyMode::ThreeKeys);
        assert_eq!(normal.key_mode.as_u8(), 0);

        form.live_battle = Some(true);
        form.seven_key = Some(true);
        let live = form.commit().unwrap();
        assert_eq!(live.game_mode, GameMode::Live);
        assert_eq!(live.game_mode.as_u8(), 1);
        assert_eq!(live.key_mode, KeyMode::SevenKeys);
        assert_eq!(live.key_mode.as_u8(), 2);
    }

    /// OPEN DEVIATION: title/password edit fields cap at 22/12 chars. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: read the exe edit-control length limits; seam: shell form caps.
    #[test]
    fn room_dialog_forms_bound_text_at_caps() {
        let mut form = CreateRoomForm::new();
        for _ in 0..30 {
            form.push_title_char('a');
        }
        assert_eq!(form.title.chars().count(), 22);
        for _ in 0..20 {
            form.push_password_char('b');
        }
        assert_eq!(form.password.chars().count(), 12);
        form.pop_title();
        assert_eq!(form.title.chars().count(), 21);
        let mut password = PasswordForm::new();
        for _ in 0..20 {
            password.push_char('c');
        }
        assert_eq!(password.password.chars().count(), 12);
        password.pop();
        assert_eq!(password.password.chars().count(), 11);
    }

    /// CONFIRMED: side_sprite_names keeps block order and empty MyRoom list. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure control-list walk.
    #[test]
    fn side_sprites_resolve_in_block_order() {
        let list = o2jam_file::parse_control_list(&side_control_text()).unwrap();
        assert_eq!(
            side_sprite_names(&list, SideScreen::Shop),
            vec!["Shop_Item.ojs".to_owned(), "Shop_ItemGem.ojs".to_owned()]
        );
        assert!(side_sprite_names(&list, SideScreen::MyRoom).is_empty());
    }

    #[test]
    fn payment_merges_both_billing_blocks() {
        let list = o2jam_file::parse_control_list(&side_control_text()).unwrap();
        assert_eq!(
            side_sprite_names(&list, SideScreen::Payment),
            vec!["Pay_Bill.ojs".to_owned(), "Pay_Gift.ojs".to_owned()]
        );
    }

    /// CONFIRMED: Tutorial block lists only Playing_TutorialBG as its sprite. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure control-list walk.
    #[test]
    fn tutorial_resolves_to_its_backdrop() {
        let list = o2jam_file::parse_control_list(&side_control_text()).unwrap();
        assert_eq!(
            side_sprite_names(&list, SideScreen::Tutorial),
            vec![TUTORIAL_BACKGROUND_SPRITE.to_owned()]
        );
    }

    /// CONFIRMED: side figures load resolvable archive entries and ignore garbage/missing. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure archive loader.
    #[test]
    fn side_figures_load_through_archive_wiring() {
        let red = sprite55_blob(1, 0x0000, 1, 1, &[0x00, 0x7C]);
        let archive = archive_blob(&[("Shop_Item.ojs", &red)]);
        let figures = load_side_figures(
            &archive,
            &["Shop_Item.ojs".to_owned(), "Missing.ojs".to_owned()],
        );
        assert_eq!(figures.len(), 1);
        assert!(figures.contains_key("Shop_Item.ojs"));
        assert!(load_side_figures(b"garbage", &["Shop_Item.ojs".to_owned()]).is_empty());
    }

    /// CONFIRMED: side scene binds two rects and paints loaded figure ink. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic paint fixture.
    #[test]
    fn side_scene_paints_loaded_figures() {
        let red = sprite55_blob(1, 0x0000, 1, 1, &[0x00, 0x7C]);
        let archive = archive_blob(&[("Shop_Item.ojs", &red)]);
        let figures = load_side_figures(&archive, &["Shop_Item.ojs".to_owned()]);
        let list = o2jam_file::parse_control_list(&side_control_text()).unwrap();
        let block = scene_block(&list, SHOP_BLOCK).unwrap();
        let bnd = o2jam_file::parse_bnd(&bnd_blob(&[(0, 0, 800, 600), (0, 0, 800, 600)])).unwrap();
        let placed = bind_side_scene(block, &bnd);
        assert_eq!(placed.len(), 2);
        let mut buf = vec![0u32; 8 * 8];
        paint_side_scene(
            &mut Frame {
                buf: &mut buf,
                w: 8,
                h: 8,
            },
            &placed,
            &figures,
        );
        assert_eq!(buf[0], o2jam_render::pack_xrgb(255, 0, 0));
    }

    fn side_item_row(item_id: u32, name: &str, price: u32) -> o2jam_file::AvatarItemRow {
        o2jam_file::AvatarItemRow {
            item_id,
            item_type: 0,
            price,
            params: [0; 4],
            flags: (0, 0),
            name: name.to_owned(),
            description: String::new(),
            sprites: Vec::new(),
        }
    }

    fn side_item_table() -> o2jam_file::AvatarItemTable {
        o2jam_file::AvatarItemTable {
            rows: vec![
                side_item_row(1, "Hair", 1000),
                side_item_row(2, "Boots", 2500),
            ],
        }
    }

    fn myroom_twelve_item_table() -> o2jam_file::AvatarItemTable {
        o2jam_file::AvatarItemTable {
            rows: (1..=12)
                .map(|id| side_item_row(id, &format!("Item{id}"), id * 100))
                .collect(),
        }
    }

    fn caption_text(captions: &[(u32, String)], code: u32) -> Option<&str> {
        captions
            .iter()
            .find(|(at, _)| *at == code)
            .map(|(_, text)| text.as_str())
    }

    fn side_song_record(song_id: u32, bpm: f32, title: &str, ojm_file: &str) -> Vec<u8> {
        let mut rec = vec![0u8; 300];
        rec[0..4].copy_from_slice(&song_id.to_le_bytes());
        rec[4..7].copy_from_slice(b"ojn");
        rec[16..20].copy_from_slice(&bpm.to_le_bytes());
        rec[108..108 + title.len()].copy_from_slice(title.as_bytes());
        rec[172..176].copy_from_slice(b"Band");
        rec[236..236 + ojm_file.len()].copy_from_slice(ojm_file.as_bytes());
        rec
    }

    fn side_catalog() -> Vec<u8> {
        let mut blob = 3u32.to_le_bytes().to_vec();
        blob.extend_from_slice(&side_song_record(757, 124.0, "First", "o2ma757.ojm"));
        // Zeroed slot with magic: dead, filtered out everywhere.
        let mut dead = vec![0u8; 300];
        dead[4..7].copy_from_slice(b"ojn");
        blob.extend_from_slice(&dead);
        blob.extend_from_slice(&side_song_record(770, 168.0, "Second", "o2ma770.ojm"));
        blob
    }

    fn shop_board_placements() -> Vec<ScenePlacement> {
        // Synthetic board mirroring the staged `STATE_SHOP` geometry:
        // eight ITEMBUY hit areas, the scroll with its relative
        // pager children, and the absolute cart controls.
        let mut placements = Vec::new();
        let area = |code: u32, x: i32, y: i32, w: u32, h: u32| ScenePlacement {
            role: PlacementRole::Single,
            id: String::new(),
            code,
            sprite: None,
            rect: Rect { x, y, w, h },
        };
        let buy = [
            (220, 187),
            (220, 340),
            (361, 187),
            (361, 340),
            (502, 187),
            (502, 340),
            (643, 187),
            (643, 340),
        ];
        for (slot, (x, y)) in buy.iter().enumerate() {
            placements.push(area(SHOP_ITEMBUY_FIRST_CODE + slot as u32, *x, *y, 81, 17));
        }
        placements.push(area(SHOP_SCROLL_CODE, 221, 374, 545, 18));
        // The shipped `State_ItemShop.bnd` stages both SET arrows at
        // absolute canvas rects (left `221,374`, right `748,374`).
        placements.push(area(SHOP_SCROLL_LEFT_CODE, 221, 374, 18, 18));
        placements.push(area(SHOP_SCROLL_RIGHT_CODE, 748, 374, 18, 18));
        placements.push(area(SHOP_BUYITEM_CODE, 17, 563, 49, 23));
        placements.push(area(SHOP_CART_LEFT_CODE, 198, 564, 47, 22));
        placements.push(area(SHOP_CART_RIGHT_CODE, 317, 564, 47, 22));
        placements
    }

    #[test]
    fn shop_buy_buttons_answer_contiguous_row_slots() {
        let placements = shop_board_placements();
        // Eight staged ITEMBUY hit areas, top-left first.
        assert_eq!(
            shop_action_at(&placements, 221, 188),
            Some(ShopAction::ToggleRow(0))
        );
        assert_eq!(
            shop_action_at(&placements, 362, 188),
            Some(ShopAction::ToggleRow(2))
        );
        assert_eq!(
            shop_action_at(&placements, 221, 341),
            Some(ShopAction::ToggleRow(1))
        );
        assert_eq!(
            shop_action_at(&placements, 644, 341),
            Some(ShopAction::ToggleRow(7))
        );
        assert_eq!(shop_action_at(&placements, 10, 10), None);
    }

    #[test]
    fn shop_scroll_arrows_answer_their_staged_bnd_rects() {
        let placements = shop_board_placements();
        // Both arrows stage at absolute `.bnd` rects; the parent
        // scroll origin must not be added a second time.
        assert_eq!(
            shop_action_at(&placements, 225, 378),
            Some(ShopAction::ItemPrev)
        );
        assert_eq!(
            shop_action_at(&placements, 752, 378),
            Some(ShopAction::ItemNext)
        );
        assert_eq!(shop_action_at(&placements, 9, 9), None);
    }

    #[test]
    fn shop_cart_buy_and_pager_answer_their_staged_buttons() {
        let placements = shop_board_placements();
        assert_eq!(
            shop_action_at(&placements, 18, 564),
            Some(ShopAction::CartBuy)
        );
        assert_eq!(
            shop_action_at(&placements, 199, 565),
            Some(ShopAction::CartPrev)
        );
        assert_eq!(
            shop_action_at(&placements, 318, 565),
            Some(ShopAction::CartNext)
        );
    }

    /// OPEN DEVIATION (capture-pinned): next evidence step is the rendered
    /// oracle manifest; no exe static face-keep claim.
    #[test]
    fn musicshop_entry_state_keeps_the_promo_and_download_faces_only() {
        // Live caller chain: `visit_side(MusicShop)` stages the bound
        // art -> `ScreenGame::paint_side` -> `paint_side_scene_live`
        // -> this per-placement filter. Oracle: v3 exe entry frame
        // `4f6d9a2f…` (NEW promo left, Download right) and the
        // qualified BLGENRE frame `music-page.png`; the entry TOP100
        // property is zero (#827). A catalog row, cart backdrop, or
        // TOP100 badge must not paint in the entry state.
        let art = |code: u32| ScenePlacement {
            role: PlacementRole::Clone,
            id: String::new(),
            code,
            sprite: None,
            rect: Rect {
                x: 10,
                y: 10,
                w: 40,
                h: 20,
            },
        };
        assert!(
            !music_shop_scene_kept(
                &art(MSHOP_MS_BACK_CODE),
                MusicShopGenreFilter::New,
                MusicShopFace::Download,
                false
            ),
            "NEW entry hides the catalog rows"
        );
        assert!(music_shop_scene_kept(
            &art(MSHOP_MS_BACK_CODE),
            MusicShopGenreFilter::Gold,
            MusicShopFace::Download,
            false
        ));
        assert!(
            !music_shop_scene_kept(
                &art(MSHOP_CART_BACK_CODE),
                MusicShopGenreFilter::New,
                MusicShopFace::Download,
                false
            ),
            "Download face hides the cart backdrop"
        );
        assert!(music_shop_scene_kept(
            &art(MSHOP_CART_BACK_CODE),
            MusicShopGenreFilter::New,
            MusicShopFace::Cart,
            false
        ));
        // Tab-delete cluster: `FUN_004cf480` writes the face word
        // (0 at Download) at +0x20 and pins frame 0; the exe rects
        // equal the backdrop at Download, so the plates paint only
        // on the Cart face. DOWN_START rests baked at both faces
        // (its rect equals the backdrop at Download entry).
        for code in [
            MSHOP_TAB_DELETE_BACK_CODE,
            MSHOP_MUSICDELETE_BASE_CODE,
            MSHOP_MUSICDELETE_CODE,
        ] {
            assert!(
                !music_shop_scene_kept(
                    &art(code),
                    MusicShopGenreFilter::New,
                    MusicShopFace::Download,
                    false
                ),
                "Download face hides the tab-delete plate {code:#x}"
            );
            assert!(
                music_shop_scene_kept(
                    &art(code),
                    MusicShopGenreFilter::New,
                    MusicShopFace::Cart,
                    false
                ),
                "Cart face shows the tab-delete plate {code:#x}"
            );
        }
        assert!(
            !music_shop_scene_kept(
                &art(MSHOP_DOWN_START_CODE),
                MusicShopGenreFilter::New,
                MusicShopFace::Download,
                false
            ),
            "DOWN_START rest face stays baked in the backdrop"
        );
        assert!(
            !music_shop_scene_kept(
                &art(MSHOP_TOP100_CODE),
                MusicShopGenreFilter::New,
                MusicShopFace::Download,
                false
            ),
            "entry property zero hides the TOP100 badge"
        );
        assert!(
            !music_shop_scene_kept(
                &art(MSHOP_MESSENGER_POPUP_CODE),
                MusicShopGenreFilter::New,
                MusicShopFace::Download,
                false
            ),
            "the messenger callout has no entry-state writer"
        );
        assert!(
            !music_shop_scene_kept(
                &art(MSHOP_DN_PROG_ANI_CODE),
                MusicShopGenreFilter::New,
                MusicShopFace::Download,
                false
            ),
            "the stacked transfer animation is not an idle panel"
        );
        assert!(
            !music_shop_scene_kept(
                &art(MSHOP_EXIT_CODE),
                MusicShopGenreFilter::New,
                MusicShopFace::Download,
                false
            ),
            "the BACK face is baked into the backdrop at entry"
        );
    }

    /// OPEN DEVIATION (capture-pinned): next evidence step is the rendered
    /// oracle manifest.
    #[test]
    fn musicshop_entry_keeps_openview_cashfillup_and_boxline_bottom_baked() {
        // Live caller chain: `visit_side(MusicShop)` stages the bound
        // art -> `ScreenGame::paint_side` -> `paint_side_scene_selected`
        // -> `music_shop_scene_kept`. Oracle: the exe entry frame
        // (`~/scratch/references-o2jam/musicshop/exe.png`, tol 8) —
        // OPENVIEW rect equals the `MShop_Front_BG.ojs` bake and the
        // CASHFILLUP rect equals the backdrop exactly (0 diff px),
        // while their sheet frame 0 differs (2715/1545 px); the
        // bottom box-line strip equals the backdrop (88 px) under
        // every composited frame. No resting writer exists for
        // these codes (`FUN_004cf480` `ev_1568167a…`,
        // `FUN_004cf610` `ev_724d8c1d…`, entry `FUN_004c6d70`).
        let art = |code: u32| ScenePlacement {
            role: PlacementRole::Clone,
            id: String::new(),
            code,
            sprite: None,
            rect: Rect {
                x: 10,
                y: 10,
                w: 40,
                h: 20,
            },
        };
        for code in [MSHOP_PREVIEW_PLATE_CODE, MSHOP_CASH_FILLUP_CODE] {
            assert!(
                !music_shop_scene_kept(
                    &art(code),
                    MusicShopGenreFilter::New,
                    MusicShopFace::Download,
                    false
                ),
                "baked-at-rest button {code:#x} must not overpaint its bake"
            );
            assert!(
                !music_shop_scene_kept(
                    &art(code),
                    MusicShopGenreFilter::Gold,
                    MusicShopFace::Download,
                    false
                ),
                "baked-at-rest button {code:#x} stays baked on a colour filter"
            );
        }
        assert!(
            !music_shop_scene_kept(
                &art(MSHOP_BOXLINE_BOTTOM_CODE),
                MusicShopGenreFilter::New,
                MusicShopFace::Download,
                false
            ),
            "NEW entry hides the bottom box line (backdrop bake shows)"
        );
        assert!(
            !music_shop_scene_kept(
                &art(MSHOP_BOXLINE_BOTTOM_CODE),
                MusicShopGenreFilter::New,
                MusicShopFace::Cart,
                false
            ),
            "NEW entry hides the bottom box line on the cart face too"
        );
        assert!(
            music_shop_scene_kept(
                &art(MSHOP_BOXLINE_BOTTOM_CODE),
                MusicShopGenreFilter::Gold,
                MusicShopFace::Download,
                false
            ),
            "a colour filter stages the box-line frames (#813)"
        );
    }

    /// OPEN DEVIATION (capture-pinned): next evidence step is the rendered
    /// oracle manifest.
    #[test]
    fn musicshop_entry_keeps_the_baked_sort_button_faces() {
        // Live caller chain: `visit_side(MusicShop)` stages the bound
        // art -> `ScreenGame::paint_side` -> `paint_side_scene_selected`
        // -> `music_shop_scene_kept`. Oracle: the v4 quiesced pair
        // shows dark 곡명/만료일/다운 plates in `State_MShop.ojs`;
        // painting the staged bodies over them makes them bright.
        for code in [
            MSHOP_RANK_BUTTON_FIRST_CODE,
            MSHOP_OWNED_PLAYTIME_SORT_CODE,
            MSHOP_OWNED_DOWNSTATUS_SORT_CODE,
        ] {
            let art = ScenePlacement {
                role: PlacementRole::Clone,
                id: String::new(),
                code,
                sprite: None,
                rect: Rect {
                    x: 10,
                    y: 10,
                    w: 40,
                    h: 20,
                },
            };
            assert!(
                !music_shop_scene_kept(
                    &art,
                    MusicShopGenreFilter::New,
                    MusicShopFace::Download,
                    false
                ),
                "baked sort face {code:#x} must not be overpainted"
            );
        }
    }

    /// OPEN DEVIATION (capture-pinned): next evidence step is the rendered
    /// oracle manifest.
    #[test]
    fn musicshop_entry_hides_the_catalog_pager_digits() {
        // Live caller chain: `visit_side(MusicShop)` stages the bound
        // art -> `ScreenGame::paint_side` -> `paint_side_scene_selected`
        // -> `music_shop_scene_kept`. Oracle: the v4 content-matched
        // pair (`~/scratch/paired-shots-v4/states/musicshop`) has only
        // the baked "/" separator on the entry face; rust reads
        // 01/47 because it paints the staged digit bodies there too.
        for code in [
            MSHOP_PAGE_CUR_TENS_CODE,
            MSHOP_PAGE_CUR_ONES_CODE,
            MSHOP_PAGE_TOT_TENS_CODE,
            MSHOP_PAGE_TOT_ONES_CODE,
        ] {
            let art = ScenePlacement {
                role: PlacementRole::Clone,
                id: String::new(),
                code,
                sprite: None,
                rect: Rect {
                    x: 10,
                    y: 10,
                    w: 40,
                    h: 20,
                },
            };
            assert!(
                !music_shop_scene_kept(
                    &art,
                    MusicShopGenreFilter::New,
                    MusicShopFace::Download,
                    false
                ),
                "entry hides pager digit {code:#x}"
            );
            assert!(music_shop_scene_kept(
                &art,
                MusicShopGenreFilter::Gold,
                MusicShopFace::Download,
                false
            ));
        }
    }

    /// OPEN DEVIATION (capture-pinned frames): next evidence step is the
    /// staged color-face row map / rendered oracle manifest.
    #[test]
    fn musicshop_owned_color_frame_selects_the_row_tier_face() {
        // Live caller chain: `paint_side` (MusicShop arm) ->
        // `paint_side_scene_selected` -> this selector for each staged
        // `MShop_MMY_Color.ojs` clone. Oracle: the exe entry frame's
        // label rects match frames 0/2/4 pixel-exactly (gold/blue/
        // silver rows); a label-less row keeps the stored gold face
        // through the painter's multi-frame rule, never this selector.
        for slot in 0..MSHOP_TIER_COUNT {
            assert_eq!(
                music_shop_owned_color_frame(MSHOP_OWNED_COLOR_CODE, Some(slot)),
                Some(slot),
                "tier slot {slot} selects its own colour face"
            );
        }
        assert_eq!(
            music_shop_owned_color_frame(MSHOP_OWNED_COLOR_CODE, None),
            None,
            "an unstaged label leaves the stored face to the painter"
        );
        assert_eq!(
            music_shop_owned_color_frame(MSHOP_OWNED_TITLE_TEXT_CODE, Some(2)),
            None,
            "non-colour controls never take a colour face"
        );
    }

    #[test]
    fn musicshop_pager_frames_spell_the_exe_01_of_47() {
        // Live caller chain: `paint_side` -> `paint_side_scene_selected`
        // -> this digit frame selector for the staged
        // `MShop_PageNumber.ojs` bodies. The v3 exe pair reads 01/47;
        // stacking the ten stored digit frames reads 9/9/9/9.
        assert_eq!(
            music_shop_page_digit(MSHOP_PAGE_CUR_TENS_CODE, 0, 47),
            Some(0)
        );
        assert_eq!(
            music_shop_page_digit(MSHOP_PAGE_CUR_TENS_CODE + 1, 0, 47),
            Some(1)
        );
        assert_eq!(
            music_shop_page_digit(MSHOP_PAGE_CUR_TENS_CODE + 2, 0, 47),
            Some(4)
        );
        assert_eq!(
            music_shop_page_digit(MSHOP_PAGE_CUR_TENS_CODE + 3, 0, 47),
            Some(7)
        );
        assert_eq!(
            music_shop_page_digit(MSHOP_OWNED_PAGE_CUR_TENS_CODE + 3, 0, 47),
            Some(7)
        );
        assert_eq!(
            music_shop_page_digit(MSHOP_CART_PAGE_CUR_TENS_CODE + 3, 0, 47),
            Some(7)
        );
        assert_eq!(music_shop_page_digit(MSHOP_EX_FIRST_CODE, 0, 47), None);
    }

    #[test]
    fn music_shop_caption_rects_carry_the_pinned_y_offsets() {
        // seam: pure staged-rect geometry. `FUN_004c72a0` adds +2 to
        // all seven caption rects, then overwrites 0x1B/0x1C with
        // −1 and 0x21 with −2; the 0x71 rect shifts x−2/y+1/w+2.
        let area = |code: u32| ScenePlacement {
            role: PlacementRole::Single,
            id: String::new(),
            code,
            sprite: None,
            rect: Rect {
                x: 100,
                y: 100,
                w: 80,
                h: 16,
            },
        };
        let placements: Vec<ScenePlacement> = [
            MSHOP_DOWN_TEXT_CODE,
            0x1A40_001C,
            0x1A40_001D,
            0x1A40_0021,
            0x1A40_0071,
            MSHOP_MONEY_GEM_CODE,
        ]
        .map(area)
        .to_vec();
        assert_eq!(
            music_shop_caption_rect(&placements, MSHOP_DOWN_TEXT_CODE).map(|rect| rect.y),
            Some(99),
            "0x1B is rewritten to y−1"
        );
        assert_eq!(
            music_shop_caption_rect(&placements, 0x1A40_001C).map(|rect| rect.y),
            Some(99)
        );
        assert_eq!(
            music_shop_caption_rect(&placements, 0x1A40_001D).map(|rect| rect.y),
            Some(102)
        );
        assert_eq!(
            music_shop_caption_rect(&placements, 0x1A40_0021).map(|rect| rect.y),
            Some(98),
            "0x21 is rewritten to y−2"
        );
        assert_eq!(
            music_shop_caption_rect(&placements, 0x1A40_0071),
            Some(Rect {
                x: 98,
                y: 101,
                w: 82,
                h: 16,
            })
        );
        assert_eq!(
            music_shop_caption_rect(&placements, MSHOP_MONEY_GEM_CODE).map(|rect| rect.y),
            Some(100),
            "money rects are stored without a shift"
        );
    }

    fn music_shop_board_placements() -> Vec<ScenePlacement> {
        // Synthetic board mirroring the staged `STATE_MUSICSHOP`
        // geometry: five MS_EX hit areas, row-local buy buttons, and
        // the absolute sort/pager/cart-buy buttons.
        let mut placements = Vec::new();
        let area = |code: u32, x: i32, y: i32, w: u32, h: u32| ScenePlacement {
            role: PlacementRole::Single,
            id: String::new(),
            code,
            sprite: None,
            rect: Rect { x, y, w, h },
        };
        let slots = [104, 188, 272, 356, 440];
        for (slot, top) in slots.iter().enumerate() {
            placements.push(area(MSHOP_EX_FIRST_CODE + slot as u32, 18, *top, 353, 86));
        }
        // Row-local buy templates tile over the staged slots.
        placements.push(area(MSHOP_GEM_BUY_CODE, 322, 51, 25, 16));
        placements.push(area(MSHOP_WON_BUY_CODE, 322, 67, 25, 16));
        placements.push(area(MSHOP_TITLE_SORT_CODE, 133, 84, 59, 21));
        placements.push(area(MSHOP_DIFF_SORT_CODE, 192, 84, 60, 21));
        placements.push(area(MSHOP_BPM_SORT_CODE, 252, 84, 58, 21));
        placements.push(area(MSHOP_MSALL_LEFT_CODE, 198, 532, 45, 21));
        placements.push(area(MSHOP_MSALL_RIGHT_CODE, 317, 532, 46, 21));
        placements.push(area(MSHOP_CART_BUY_CODE, 423, 528, 49, 23));
        placements.push(area(MSHOP_CART_LEFT_CODE, 542, 529, 47, 22));
        placements.push(area(MSHOP_CART_RIGHT_CODE, 661, 529, 47, 22));
        placements
    }

    #[test]
    fn music_shop_row_slots_answer_the_ms_ex_hit_areas() {
        let placements = music_shop_board_placements();
        assert_eq!(
            music_shop_action_at(&placements, 19, 105),
            Some(MusicShopAction::SelectRow(0))
        );
        assert_eq!(
            music_shop_action_at(&placements, 19, 357),
            Some(MusicShopAction::SelectRow(2))
        );
        assert_eq!(
            music_shop_action_at(&placements, 19, 400),
            Some(MusicShopAction::SelectRow(3))
        );
        assert_eq!(
            music_shop_action_at(&placements, 19, 450),
            Some(MusicShopAction::SelectRow(4))
        );
        assert_eq!(music_shop_action_at(&placements, 400, 105), None);
    }

    #[test]
    fn music_shop_buy_buttons_tile_per_row_slot() {
        let placements = music_shop_board_placements();
        // Row-local GEM_BUY/WON_BUY ride the staged slot origins.
        assert_eq!(
            music_shop_action_at(&placements, 341, 156),
            Some(MusicShopAction::BuyRow { slot: 0, gem: true })
        );
        assert_eq!(
            music_shop_action_at(&placements, 341, 172),
            Some(MusicShopAction::BuyRow {
                slot: 0,
                gem: false
            })
        );
        assert_eq!(
            music_shop_action_at(&placements, 341, 324),
            Some(MusicShopAction::BuyRow { slot: 2, gem: true })
        );
        assert_eq!(music_shop_action_at(&placements, 372, 156), None);
    }

    #[test]
    fn music_shop_sort_and_pager_answer_their_staged_buttons() {
        let placements = music_shop_board_placements();
        assert_eq!(
            music_shop_action_at(&placements, 134, 85),
            Some(MusicShopAction::Sort(LankingSort::Title))
        );
        assert_eq!(
            music_shop_action_at(&placements, 193, 85),
            Some(MusicShopAction::Sort(LankingSort::Diff))
        );
        assert_eq!(
            music_shop_action_at(&placements, 253, 85),
            Some(MusicShopAction::Sort(LankingSort::Bpm))
        );
        assert_eq!(
            music_shop_action_at(&placements, 199, 533),
            Some(MusicShopAction::MsPrev)
        );
        assert_eq!(
            music_shop_action_at(&placements, 318, 533),
            Some(MusicShopAction::MsNext)
        );
        assert_eq!(
            music_shop_action_at(&placements, 424, 529),
            Some(MusicShopAction::CartBuy)
        );
        assert_eq!(
            music_shop_action_at(&placements, 543, 530),
            Some(MusicShopAction::CartPrev)
        );
        assert_eq!(
            music_shop_action_at(&placements, 662, 530),
            Some(MusicShopAction::CartNext)
        );
        // PRICE has no price source, MYALL pages an unpinned owned
        // list, and search/TOP100 stay unevidenced: all land nowhere.
        assert_eq!(music_shop_action_at(&placements, 311, 85), None);
        assert_eq!(music_shop_action_at(&placements, 519, 315), None);
    }

    #[test]
    fn music_shop_top100_arm_stages_eight_rects_and_answer_each_press() {
        // Real 7.55 bytes (skips without install-root): #408/#181 pin
        // the TOP100 arm to `State_MShop.bnd` codes `0x7D..0x84`. Every
        // staged rect must answer a hit-test; the qualified press frame
        // pins no ranking board, so only chrome is claimed here.
        use crate::staging::{stage_state, StageContext, State};
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../install-root/O2Jam/Image/Interface1.opi");
        let Ok(archive) = std::fs::read(path) else {
            println!("SKIP music_shop_top100_arm_stages_eight_rects_and_answer_each_press: missing installed Interface1.opi");
            return;
        };
        let staged = stage_state(&archive, State::MusicShop, StageContext::default())
            .art
            .expect("music-shop state stages with real bytes");
        let rects = music_shop_top100_rects(&staged.placements);
        assert_eq!(
            rects,
            vec![
                Rect {
                    x: 248,
                    y: 0,
                    w: 99,
                    h: 37
                },
                Rect {
                    x: 18,
                    y: 84,
                    w: 57,
                    h: 21
                },
                Rect {
                    x: 75,
                    y: 84,
                    w: 58,
                    h: 21
                },
                Rect {
                    x: 133,
                    y: 84,
                    w: 59,
                    h: 21
                },
                Rect {
                    x: 192,
                    y: 84,
                    w: 60,
                    h: 21
                },
                Rect {
                    x: 252,
                    y: 84,
                    w: 58,
                    h: 21
                },
                Rect {
                    x: 310,
                    y: 84,
                    w: 62,
                    h: 21
                },
                Rect {
                    x: 436,
                    y: 31,
                    w: 52,
                    h: 20
                },
            ]
        );
        for rect in rects {
            let center_x = rect.x + rect.w as i32 / 2;
            let center_y = rect.y + rect.h as i32 / 2;
            assert_ne!(
                music_shop_action_at(&staged.placements, center_x, center_y),
                None,
                "staged TOP100 rect {rect:?} must answer a press"
            );
        }
    }

    #[test]
    fn music_shop_top100_button_answers_its_pinned_rect() {
        // Seam arm: the pressed code travels from the staged button
        // rect to the board state without an install-root read.
        let placements = vec![ScenePlacement {
            role: PlacementRole::Single,
            id: String::new(),
            code: MSHOP_TOP100_CODE,
            sprite: None,
            rect: Rect {
                x: 248,
                y: 0,
                w: 99,
                h: 37,
            },
        }];
        assert_eq!(
            music_shop_action_at(&placements, 297, 18),
            Some(MusicShopAction::Top100Chrome {
                code: MSHOP_TOP100_CODE
            })
        );
        assert_eq!(music_shop_action_at(&placements, 400, 18), None);
    }

    #[test]
    fn music_shop_owned_header_codes_route_to_the_three_sort_keys() {
        // FUN_004d2660 dispatches 0x1A200016..18 to the owned sort
        // comparators, not to the TOP100 rank vectors. The static
        // evidence names the routing and the direction toggle; the
        // two unstaged value fields stay OPEN.
        assert_eq!(
            music_shop_action_for_code(MSHOP_OWNED_TITLE_SORT_CODE),
            Some(MusicShopAction::OwnedSort(OwnedSort::Title))
        );
        assert_eq!(
            music_shop_action_for_code(MSHOP_OWNED_PLAYTIME_SORT_CODE),
            Some(MusicShopAction::OwnedSort(OwnedSort::PlayTime))
        );
        assert_eq!(
            music_shop_action_for_code(MSHOP_OWNED_DOWNSTATUS_SORT_CODE),
            Some(MusicShopAction::OwnedSort(OwnedSort::DownloadStatus))
        );
    }

    #[test]
    fn music_shop_search_and_cashfillup_buttons_dispatch() {
        // SEARCH's lowercased substring arm is pinned from the exe
        // (#815). The edit is a text target, not a click action.
        // CASHFILLUP posts notice id 0x12 on this web-less client
        // (#836); its exe copy stays OPEN.
        assert_eq!(music_shop_action_for_code(MSHOP_SEARCH_EDIT_CODE), None);
        assert_eq!(
            music_shop_action_for_code(MSHOP_SEARCH_CODE),
            Some(MusicShopAction::Search)
        );
        assert_eq!(
            music_shop_action_for_code(MSHOP_CASH_FILLUP_CODE),
            Some(MusicShopAction::CashFillup)
        );
    }

    #[test]
    fn music_shop_download_controls_dispatch_their_pinned_arms() {
        // START queues the marked songs through the staged worker
        // (#830); CANCEL opens its confirmation (#831). Neither
        // invents a 5012 or cancellation opcode.
        let area = |code: u32, x: i32, y: i32, w: u32, h: u32| ScenePlacement {
            role: PlacementRole::Single,
            id: String::new(),
            code,
            sprite: None,
            rect: Rect { x, y, w, h },
        };
        let placements = vec![
            area(MSHOP_DOWN_START_CODE, 699, 312, 82, 24),
            area(MSHOP_DOWN_CANCEL_CODE, 721, 529, 54, 22),
        ];
        assert_eq!(
            music_shop_action_at(&placements, 740, 324),
            Some(MusicShopAction::DownStart)
        );
        assert_eq!(
            music_shop_action_at(&placements, 748, 540),
            Some(MusicShopAction::DownCancel)
        );
        assert_eq!(
            music_shop_action_for_code(MSHOP_DOWN_START_CODE),
            Some(MusicShopAction::DownStart)
        );
        assert_eq!(
            music_shop_action_for_code(MSHOP_DOWN_CANCEL_CODE),
            Some(MusicShopAction::DownCancel)
        );
    }

    #[test]
    fn shop_lists_every_item_in_table_order() {
        let table = side_item_table();
        let items = shop_items(&table);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].item_id, 1);
        assert_eq!(items[0].name, "Hair");
        assert_eq!(items[0].price, 1000);
        assert_eq!(items[1].item_id, 2);
        assert_eq!(items[1].name, "Boots");
        let empty = o2jam_file::AvatarItemTable { rows: Vec::new() };
        assert!(shop_items(&empty).is_empty());
    }

    #[test]
    fn music_shop_lists_only_real_songs() {
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        let songs = music_shop_songs(&entries);
        assert_eq!(songs.len(), 2);
        assert_eq!(songs[0].song_id, 757);
        assert_eq!(songs[0].title, "First");
        assert_eq!(songs[0].artist, "Band");
        assert_eq!(songs[0].bpm, 124.0);
        assert_eq!(songs[1].song_id, 770);
        assert!(music_shop_songs(&[]).is_empty());
    }

    /// `FUN_004a3730` stores each equipped item by its record slot byte
    /// `+0x18` (<17) into a 17-slot array; later entries overwrite; zero
    /// and unknown ids are skipped. Evidence
    /// `ev_4ae39bcf9579e7153c467209ca34f67cf6a531d687bc3f62dd1b13e65ce7d8e3`,
    /// `ev_283d26a304018e3c503052d803d6d09d7b518cd516d1b73592056b2daa5ddfd1`.
    /// Seam: pure record-byte join.
    #[test]
    fn my_room_equipment_joins_by_record_slot_byte() {
        let mut one = side_item_row(1, "Hair", 1000);
        one.params[2] = 0;
        let mut two = side_item_row(2, "Boots", 2500);
        two.params[2] = 4 << 24;
        let table = o2jam_file::AvatarItemTable {
            rows: vec![one, two],
        };
        let worn = my_room_equipment(&table, &[2, 0, 999, 1]);
        assert_eq!(worn.len(), 2);
        assert_eq!(
            worn[0].item_id, 1,
            "slot 0 row first even though array ordinal 3"
        );
        assert_eq!(
            worn[1].item_id, 2,
            "slot 4 row second even though array ordinal 0"
        );
        assert!(my_room_equipment(&table, &[]).is_empty());
        assert!(my_room_equipment(&table, &[0, -1, 999]).is_empty());
        // A later equipment word naming the same record slot wins.
        let worn = my_room_equipment(&table, &[1, 2, 1]);
        assert_eq!(
            worn.iter().map(|row| row.item_id).collect::<Vec<_>>(),
            vec![1, 2]
        );
    }

    fn side_character(equipment: [i32; 17]) -> CharacterInfo {
        CharacterInfo {
            equipment,
            ..CharacterInfo::default()
        }
    }

    fn side_equipment(first: &[i32]) -> [i32; 17] {
        let mut equipment = [0i32; 17];
        for (slot, id) in first.iter().enumerate().take(17) {
            equipment[slot] = *id;
        }
        equipment
    }

    /// Fetched `CharacterInfo` equipment uses the same record-byte join
    /// (`FUN_004a3730`,
    /// `ev_4ae39bcf9579e7153c467209ca34f67cf6a531d687bc3f62dd1b13e65ce7d8e3`,
    /// `ev_283d26a304018e3c503052d803d6d09d7b518cd516d1b73592056b2daa5ddfd1`).
    /// Seam: pure record-byte join.
    #[test]
    fn my_room_reads_fetched_character_equipment() {
        let mut one = side_item_row(1, "Hair", 1000);
        one.params[2] = 0;
        let mut two = side_item_row(2, "Boots", 2500);
        two.params[2] = 4 << 24;
        let table = o2jam_file::AvatarItemTable {
            rows: vec![one, two],
        };
        let character = side_character(side_equipment(&[2, 0, 999, 1]));
        let worn = my_room_equipment_from_character(&table, &character);
        assert_eq!(worn.len(), 2);
        assert_eq!(worn[0].item_id, 1);
        assert_eq!(worn[1].item_id, 2);
    }

    /// Empty or unknown equipment resolves to no worn rows
    /// (`FUN_004a3730` skip rules; evidence
    /// `ev_4ae39bcf9579e7153c467209ca34f67cf6a531d687bc3f62dd1b13e65ce7d8e3`).
    /// Seam: pure record-byte join.
    #[test]
    fn my_room_character_without_gear_wears_nothing() {
        let table = side_item_table();
        assert!(my_room_equipment_from_character(&table, &side_character([0; 17])).is_empty());
        assert!(
            my_room_equipment_from_character(&table, &side_character(side_equipment(&[999])))
                .is_empty()
        );
    }

    #[test]
    fn myroom_slot_codes_cover_eleven_buttons_in_order() {
        // The shipped `STATE_MYROOM` block carries 11 art-less slot
        // selectors (`0X15200005..0F`): each code picks its button
        // ordinal, and the next code is no slot at all.
        for (index, name) in MYROOM_SLOT_NAMES.iter().enumerate() {
            let slot = u8::try_from(index).expect("eleven slots fit");
            let code = MYROOM_SLOT_FIRST_CODE + u32::try_from(index).expect("small index");
            assert_eq!(
                myroom_action_for_code(code),
                Some(MyRoomAction::SelectSlot(slot)),
                "slot button {name}"
            );
        }
        assert_ne!(
            myroom_action_for_code(MYROOM_SLOT_FIRST_CODE + MYROOM_SLOT_BUTTONS_U32),
            Some(MyRoomAction::SelectSlot(0))
        );
    }

    #[test]
    fn myroom_dispatch_names_bag_gift_and_chrome_codes() {
        assert_eq!(
            myroom_action_for_code(MYROOM_BAG_TAB_CODE),
            Some(MyRoomAction::ShowBagTab)
        );
        assert_eq!(
            myroom_action_for_code(MYROOM_GIFT_TAB_CODE),
            Some(MyRoomAction::ShowGiftTab)
        );
        assert_eq!(
            myroom_action_for_code(MYROOM_BAG_LEFT_CODE),
            Some(MyRoomAction::BagPage(MyRoomStep::Previous))
        );
        assert_eq!(
            myroom_action_for_code(MYROOM_BAG_RIGHT_CODE),
            Some(MyRoomAction::BagPage(MyRoomStep::Next))
        );
        assert_eq!(
            myroom_action_for_code(MYROOM_GIFT_LEFT_CODE),
            Some(MyRoomAction::GiftPage(MyRoomStep::Previous))
        );
        assert_eq!(
            myroom_action_for_code(MYROOM_GIFT_RIGHT_CODE),
            Some(MyRoomAction::GiftPage(MyRoomStep::Next))
        );
        assert_eq!(
            myroom_action_for_code(MYROOM_STATUS_BADGE_CODE),
            Some(MyRoomAction::ToggleStatusBadge)
        );
        assert_eq!(
            myroom_action_for_code(MYROOM_EQUIP_APPLY_CODE),
            Some(MyRoomAction::ApplyEquip)
        );
        assert_eq!(
            myroom_action_for_code(MYROOM_VACATE_CODE),
            Some(MyRoomAction::VacateSlot)
        );
        assert_eq!(
            myroom_action_for_code(MYROOM_BACK_CODE),
            Some(MyRoomAction::BackToLobby)
        );
        assert_eq!(
            myroom_action_for_code(MYROOM_GOSHOP_CODE),
            Some(MyRoomAction::OpenShop)
        );
        // Caption bodies never dispatch: text controls are not buttons.
        assert_eq!(myroom_action_for_code(MYROOM_NICKNAME_CODE), None);
    }

    fn myroom_hit_placement(code: u32, x: i32, y: i32) -> ScenePlacement {
        ScenePlacement {
            role: PlacementRole::Single,
            id: String::new(),
            code,
            sprite: None,
            rect: Rect { x, y, w: 40, h: 20 },
        }
    }

    #[test]
    fn myroom_action_hit_rides_staged_rects() {
        // Hit-testing reads staged `.bnd` placements only (owner rule
        // `f38f3`): no fallback literals, unstaged clicks land nowhere.
        let placements = vec![
            myroom_hit_placement(MYROOM_SLOT_FIRST_CODE + 2, 10, 10),
            myroom_hit_placement(MYROOM_BAG_FIRST_CODE + 4, 100, 10),
            myroom_hit_placement(MYROOM_GIFT_FIRST_CODE + 1, 200, 10),
            myroom_hit_placement(MYROOM_BAG_RIGHT_CODE, 300, 10),
        ];
        assert_eq!(
            myroom_action_at(&placements, MyRoomLowerTab::Bag, 11, 11),
            Some(MyRoomAction::SelectSlot(2))
        );
        assert_eq!(
            myroom_action_at(&placements, MyRoomLowerTab::Bag, 101, 11),
            Some(MyRoomAction::PickBagCell(0))
        );
        assert_eq!(
            myroom_action_at(&placements, MyRoomLowerTab::Gifts, 201, 11),
            Some(MyRoomAction::PickGiftCell(0))
        );
        assert_eq!(
            myroom_action_at(&placements, MyRoomLowerTab::Bag, 301, 11),
            Some(MyRoomAction::BagPage(MyRoomStep::Next))
        );
        assert_eq!(
            myroom_action_at(&placements, MyRoomLowerTab::Bag, 0, 0),
            None
        );
        assert_eq!(myroom_action_at(&[], MyRoomLowerTab::Bag, 11, 11), None);
    }

    #[test]
    fn myroom_equip_slot_follows_the_exe_derivation() {
        // `docs/equip.md`: type 5 forces slot 11, otherwise the
        // record slot byte holds, range-checked below 17.
        assert_eq!(myroom_equip_slot(1, 3), Some(3));
        assert_eq!(myroom_equip_slot(5, 3), Some(11));
        assert_eq!(myroom_equip_slot(5, 0), Some(11));
        assert_eq!(myroom_equip_slot(1, 17), None);
        assert_eq!(myroom_equip_slot(1, 255), None);
        // types 0x0f..=0x12 force slot 0 when the record slot is in range
        assert_eq!(myroom_equip_slot(0x0F, 3), Some(0));
        assert_eq!(myroom_equip_slot(0x12, 3), Some(0));
        assert_eq!(myroom_equip_slot(0x0F, 17), None);
    }

    /// The slot byte is file byte +0x18: the top byte of the third
    /// param word (bytes 21..24 of the 30-byte prefix). OPEN DEVIATION:
    /// the file-to-in-memory record join is ASSUMED (the exe lookup
    /// `FUN_0052dba0` returns the record whose byte `+0x18` is read at
    /// `FUN_004a3730`, `ev_90a2ae1e7e5e8fb8ed6e15e7dd14bd47131ff0c0dab458eb7877bd781a5cc891`;
    /// the parser field join is not read back). Next evidence step: REA
    /// trace of the item-table loader into the in-memory record.
    /// Seam: pure record-slot reader.
    #[test]
    fn myroom_record_slot_reads_file_byte_0x18() {
        let mut row = side_item_row(1, "Hair", 1000);
        row.params = [0, 0, 0x0300_0000, 0];
        assert_eq!(myroom_record_slot(&row), 3);
    }

    #[test]
    fn myroom_selection_starts_cleared_and_clamps() {
        let mut state = MyRoomState::new();
        assert_eq!(state.selected_slot(), 0);
        assert_eq!(state.bag_page(), 0);
        assert_eq!(state.bag_cell(), None);
        state.record_slot_press(3);
        assert_eq!(state.selected_slot(), 3);
        // Past the eleventh button the press lands nowhere.
        state.record_slot_press(11);
        assert_eq!(state.selected_slot(), 3);
        // Page turns clamp to the staged page count.
        state.turn_bag_page(MyRoomStep::Next, 3);
        assert_eq!(state.bag_page(), 1);
        state.turn_bag_page(MyRoomStep::Previous, 3);
        assert_eq!(state.bag_page(), 0);
        state.turn_bag_page(MyRoomStep::Previous, 3);
        assert_eq!(state.bag_page(), 0);
        state.pick_bag_cell(Some(4));
        assert_eq!(state.bag_cell(), Some(4));
        state.turn_bag_page(MyRoomStep::Next, 3);
        assert_eq!(state.bag_cell(), None);
    }

    /// `FUN_004a7490` (VA `0x4a7490`,
    /// `ev_90a2ae1e7e5e8fb8ed6e15e7dd14bd47131ff0c0dab458eb7877bd781a5cc891`)
    /// maps cell `i` on `page` straight to inventory slot `page*10+i`;
    /// zero and unknown ids leave their own cell blank.
    /// Seam: pure cell lookup.
    #[test]
    fn myroom_bag_cells_read_fixed_inventory_slots() {
        let table = myroom_twelve_item_table();
        let inventory: Vec<i32> = (1..=12).collect();
        assert_eq!(
            myroom_bag_cell_row(&table, &inventory, 0, 0)
                .unwrap()
                .item_id,
            1
        );
        assert_eq!(
            myroom_bag_cell_row(&table, &inventory, 0, 9)
                .unwrap()
                .item_id,
            10
        );
        assert_eq!(
            myroom_bag_cell_row(&table, &inventory, 1, 0)
                .unwrap()
                .item_id,
            11
        );
        assert_eq!(
            myroom_bag_cell_row(&table, &inventory, 1, 1)
                .unwrap()
                .item_id,
            12
        );
        assert!(myroom_bag_cell_row(&table, &inventory, 1, 2).is_none());
        let sparse = [0, 999, 1];
        assert!(myroom_bag_cell_row(&table, &sparse, 0, 0).is_none());
        assert!(myroom_bag_cell_row(&table, &sparse, 0, 1).is_none());
        assert_eq!(
            myroom_bag_cell_row(&table, &sparse, 0, 2).unwrap().item_id,
            1
        );
        assert!(myroom_bag_cell_row(&table, &[], 0, 0).is_none());
        assert!(myroom_bag_cell_row(&table, &inventory, 7, 0).is_none());
    }

    #[test]
    fn bag_pager_over_twelve_rows_clamps_both_ends_and_keeps_page_digits() {
        // Live caller chain: main.rs::run_play -> OnlineSession::ingest_snapshot
        // -> ScreenGame::click_myroom_side -> apply_myroom_action(BagPage)
        // -> MyRoomState::turn_bag_page; paint_side -> myroom_bag_page_digit.
        // Static pin: the bag pager clamps both ends (docs/myroom.md gift
        // section); the >10-item exe page-turn frame stays RIG OPEN (#425/E-P).
        let table = myroom_twelve_item_table();
        let inventory: Vec<i32> = (1..=12).collect();
        let pages = MYROOM_BAG_CAPACITY_SLOTS.div_ceil(MYROOM_BAG_CELLS);
        assert_eq!(pages, 3, "the exe pager count is capacity/10");

        let mut selection = MyRoomState::new();
        selection.turn_bag_page(MyRoomStep::Next, pages);
        assert_eq!(selection.bag_page(), 1);
        let second_page: Vec<u32> = (0..MYROOM_BAG_CELLS)
            .filter_map(|cell| {
                myroom_bag_cell_row(&table, &inventory, 1, cell).map(|row| row.item_id)
            })
            .collect();
        assert_eq!(second_page, vec![11, 12]);
        selection.turn_bag_page(MyRoomStep::Next, pages);
        assert_eq!(selection.bag_page(), 2);
        selection.turn_bag_page(MyRoomStep::Next, pages);
        assert_eq!(selection.bag_page(), 2, "RIGHT clamps at the last page");
        assert_eq!(
            myroom_bag_page_digit(MYROOM_BAG_PAGE_FIRST_CODE + 1, 1, pages),
            Some(2),
            "the ones digit of page 2 must ink on the pager"
        );

        selection.turn_bag_page(MyRoomStep::Previous, pages);
        assert_eq!(selection.bag_page(), 1);
        selection.turn_bag_page(MyRoomStep::Previous, pages);
        assert_eq!(selection.bag_page(), 0);
        selection.turn_bag_page(MyRoomStep::Previous, pages);
        assert_eq!(selection.bag_page(), 0, "LEFT clamps at the first page");
        assert_eq!(
            myroom_bag_page_digit(MYROOM_BAG_PAGE_FIRST_CODE + 1, 0, pages),
            Some(1),
            "the first page keeps the exe's leading one"
        );
    }

    #[test]
    fn slot_filter_narrows_the_bag_by_the_record_slot_byte() {
        // seam: docs/myroom.md OPEN 1 pins no exe filter (the hair-slot
        // frame 25c5997e… leaves the bag alone). This guard pins only
        // our explicit ours-by-design arm; default slot presses keep
        // recording a cursor without narrowing rows.
        let slot_row = |item_id: u32, name: &str, slot: u8| AvatarItemRow {
            item_id,
            item_type: 0,
            price: 100,
            params: [0, 0, u32::from(slot) << 24, 0],
            flags: (0, 0),
            name: name.to_owned(),
            description: String::new(),
            sprites: Vec::new(),
        };
        let table = AvatarItemTable {
            rows: vec![
                slot_row(1, "Instrument", 0),
                slot_row(2, "Hair", 1),
                slot_row(3, "Boots", 0),
            ],
        };
        let inventory = [1, 2, 3];
        let all = myroom_bag_rows(&table, &inventory, 0);
        assert_eq!(
            all.iter().map(|row| row.item_id).collect::<Vec<_>>(),
            vec![1, 2, 3]
        );

        let instrument = MyRoomBagFilter::from_slot(0).expect("first selector");
        let narrowed = myroom_bag_rows_with_filter(&table, &inventory, 0, instrument);
        assert_eq!(
            narrowed.iter().map(|row| row.item_id).collect::<Vec<_>>(),
            vec![1, 3],
            "only rows whose record byte names slot 0 survive"
        );
        let hair = MyRoomBagFilter::from_slot(1).expect("second selector");
        let narrowed = myroom_bag_rows_with_filter(&table, &inventory, 0, hair);
        assert_eq!(
            narrowed.iter().map(|row| row.item_id).collect::<Vec<_>>(),
            vec![2]
        );
        assert_eq!(
            myroom_bag_rows_with_filter(&table, &inventory, 0, MyRoomBagFilter::Unfiltered),
            all,
            "the unfiltered arm stays the server-order bag"
        );
        assert_eq!(
            MyRoomBagFilter::from_slot(
                u8::try_from(MYROOM_SLOT_BUTTONS).expect("eleven buttons fit")
            ),
            None,
            "no selector past the eleven buttons"
        );
    }

    #[test]
    fn myroom_gift_views_resolve_names_and_senders() {
        let table = side_item_table();
        let songs = vec![staged_song(757)];
        let mut character = CharacterInfo::default();
        character.item_gifts.push(GiftItemInfo {
            gift_id: 7,
            item_id: 1,
            sender: "Giver".to_owned(),
        });
        character.music_gifts.push(GiftMusicInfo {
            gift_id: 9,
            music_id: 757,
            sender: "DJ".to_owned(),
        });
        let views = myroom_gift_views(&table, &songs, &character);
        assert_eq!(views.len(), 2);
        assert_eq!(views[0].name, "Hair");
        assert_eq!(views[0].sender, "Giver");
        assert!(!views[0].is_music);
        assert_eq!(views[1].name, "First");
        assert_eq!(views[1].sender, "DJ");
        assert!(views[1].is_music);
        assert_eq!(myroom_gift_pages(&views), 1);
    }

    /// Gift pager `FUN_004a3ee0` cases `0x15200048/49` (VA `0x4a3ee0`,
    /// `ev_90a2ae1e7e5e8fb8ed6e15e7dd14bd47131ff0c0dab458eb7877bd781a5cc891`):
    /// LEFT writes `(page - 1 + count) % count` only while page != 0,
    /// so page 0 holds; RIGHT moves only while `page + 1 < count` and
    /// clamps at the last page; both clear the gift cursor. Live chain:
    /// click_myroom_side -> myroom_action_at -> apply_myroom_action ->
    /// MyRoomState::turn_gift_page -> painter + gift captions.
    #[test]
    fn myroom_gift_pager_holds_left_clamps_right_and_clears_selection() {
        let mut state = MyRoomState::new();
        state.pick_gift_cell(Some(2));
        state.turn_gift_page(MyRoomStep::Previous, 3);
        assert_eq!(state.gift_page(), 0, "LEFT holds on the first page");
        assert_eq!(state.gift_cell(), None, "turning clears the selection");

        state.turn_gift_page(MyRoomStep::Next, 3);
        assert_eq!(state.gift_page(), 1, "RIGHT steps forward");
        state.turn_gift_page(MyRoomStep::Next, 3);
        assert_eq!(state.gift_page(), 2, "RIGHT reaches the last page");
        state.turn_gift_page(MyRoomStep::Next, 3);
        assert_eq!(state.gift_page(), 2, "RIGHT clamps at the last page");
        state.turn_gift_page(MyRoomStep::Previous, 3);
        assert_eq!(state.gift_page(), 1, "LEFT steps back from a later page");
        state.turn_gift_page(MyRoomStep::Next, 1);
        assert_eq!(state.gift_page(), 0, "a one-page box does not move");
        state.turn_gift_page(MyRoomStep::Previous, 1);
        assert_eq!(state.gift_page(), 0, "a one-page box holds at zero");
    }

    #[test]
    fn myroom_identity_captions_carry_character_fields() {
        // Cash wallets moved to the single wallet (#202): identity
        // carries nickname/level/exp/penalties only, money paints
        // from myroom_wallet_captions.
        let character = CharacterInfo {
            nickname: "Tester".to_owned(),
            level: 12,
            experience: 3450,
            o2_cash: 500,
            ..CharacterInfo::default()
        };
        let captions = myroom_identity_captions(&character);
        assert_eq!(
            caption_text(&captions, MYROOM_NICKNAME_CODE),
            Some("Tester")
        );
        assert_eq!(caption_text(&captions, MYROOM_LEVEL_CODE), Some(" 12"));
        assert_eq!(caption_text(&captions, MYROOM_EXP_CODE), Some(" 3450"));
        assert_eq!(caption_text(&captions, MYROOM_O2CASH_CODE), None);
    }

    #[test]
    fn player_info_starts_with_exe_cleared_defaults() {
        // seam: the pure default constructor owns this behavior; no
        // archive, wire frame or window is involved. Exe VA `0x53f9e0`
        // (file `0x13f9e0`) clears two words then 29 pairs through
        // `0x2128`. Our staged player info starts with zeroed scalar
        // words, an empty equipment array and empty row vectors, so no
        // word from a previous screen reaches the STATUS plate. The
        // field-by-field mapping of the exe's 58-word block stays OPEN.
        let info = CharacterInfo::default();
        assert_eq!(info.gem, 0);
        assert_eq!(info.point, 0);
        assert_eq!(info.o2_cash, 0);
        assert_eq!(info.cash_point, 0);
        assert_eq!(info.level, 0);
        assert_eq!(info.battles, 0);
        assert_eq!(info.wins, 0);
        assert_eq!(info.losses, 0);
        assert_eq!(info.experience, 0);
        assert_eq!(info.bonus_point, 0);
        assert_eq!(info.unread_gifts, 0);
        assert_eq!(info.music_cash, 0);
        assert_eq!(info.item_cash, 0);
        assert_eq!(info.penalty_count, 0);
        assert_eq!(info.penalty_level, 0);
        assert!(info.equipment.iter().all(|word| *word == 0));
        assert!(info.inventory.is_empty());
        assert!(info.item_gifts.is_empty());
        assert!(info.music_gifts.is_empty());
        assert!(info.attributive_items.is_empty());
        assert!(info.nickname.is_empty());
    }

    #[test]
    fn myroom_status_next_up_prints_the_level_threshold_not_the_experience() {
        // Live caller chain: S2C 2001 -> stage identity -> paint MyRoom
        // STATUS face -> myroom_identity_captions -> NEXTUPEXP rect.
        // Static oracle: FUN_004a7a80 reads table[level] for level < 99
        // (file 0xa7a80, EV ev_21ce4a71...; table file 0x24776c).
        let character = CharacterInfo {
            level: 2,
            experience: 3000,
            ..CharacterInfo::default()
        };
        let captions = myroom_identity_captions(&character);
        assert_eq!(
            caption_text(&captions, MYROOM_NEXTUPEXP_CODE),
            Some(" 2839"),
            "level 2 names the pinned threshold"
        );
        let veteran = CharacterInfo {
            level: 99,
            experience: 3000,
            ..CharacterInfo::default()
        };
        assert_eq!(
            caption_text(&myroom_identity_captions(&veteran), MYROOM_NEXTUPEXP_CODE),
            Some(""),
            "the exe prints nothing past the table"
        );
    }

    #[test]
    fn myroom_status_prints_the_exe_number_and_penalty_formats() {
        // Live caller chain as above; formats pinned at VA 0x648140
        // (" %d", EV ev_21ce4a71...) and file 0x248158 ("Lv %d").
        let character = CharacterInfo {
            level: 12,
            experience: 3450,
            penalty_count: 2,
            penalty_level: 3,
            ..CharacterInfo::default()
        };
        let captions = myroom_identity_captions(&character);
        assert_eq!(caption_text(&captions, MYROOM_LEVEL_CODE), Some(" 12"));
        assert_eq!(caption_text(&captions, MYROOM_EXP_CODE), Some(" 3450"));
        assert_eq!(
            caption_text(&captions, MYROOM_PENALTY_LEVEL_CODE),
            Some("Lv 3")
        );
    }

    #[test]
    fn myroom_status_prints_the_web_served_rank_with_the_exe_format() {
        // Seam suffices: the rank caption is a pure format of the staged
        // web word. The exe's `0x768b78` writer is untraced (OPEN), so no
        // 2001 wire field is claimed; the word is staged explicitly.
        // Static oracle: `FUN_004a7a80` (file `0xa7a80`, EV
        // `ev_4ba373ad…`) inks `0x1540003d` only for a nonzero rank word,
        // with the cp949 format `" %d 등"` at file `0x249474` (the
        // ticket's `만` is a transcription error; exe bytes win).
        use super::myroom_rank_caption;
        assert_eq!(myroom_rank_caption(Some(7)).as_deref(), Some(" 7 등"));
        assert_eq!(myroom_rank_caption(Some(0)), None);
        assert_eq!(myroom_rank_caption(None), None);
    }

    #[test]
    fn myroom_cash_point_caption_reads_the_character_cash_point() {
        // Live caller chain (#420, INFO-PLATE-KNOWN-STATS x peer):
        //   network 2001 -> OnlineSession::stage_online_identity
        //   -> ScreenGame::set_myroom_character -> paint_myroom_overlay
        //   -> myroom_identity_captions -> paint_myroom_data.
        // Both hash-pinned exe STATUS frames print `0 PT` in the
        // Cash Point cell at bnd rect 0x39 (617,122)-(694,141).
        let character = CharacterInfo {
            cash_point: 677,
            ..CharacterInfo::default()
        };
        let captions = myroom_identity_captions(&character);
        assert_eq!(caption_text(&captions, MYROOM_BONUS_CODE), Some("677 PT"));
    }

    fn side_music_answer(free_music: bool) -> MusicListAnswer {
        use o2jam_net::play::MusicListEntry;
        MusicListAnswer {
            entries: vec![MusicListEntry {
                id: 757,
                notes_ex: 100,
                notes_nx: 200,
                notes_hx: 300,
            }],
            free_music,
        }
    }

    #[test]
    fn music_shop_listings_carry_live_free_flags() {
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        let listings = music_shop_listings(&entries, Some(&side_music_answer(true)));
        assert_eq!(listings.len(), 2);
        assert_eq!(listings[0].song.song_id, 757);
        assert!(listings[0].free);
        assert!(listings[0].listed);
        assert!(listings[1].free);
        assert!(!listings[1].listed);
    }

    #[test]
    fn music_shop_listings_clear_flags_without_answer() {
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        let listings = music_shop_listings(&entries, None);
        assert_eq!(listings.len(), 2);
        assert!(!listings[0].free);
        assert!(!listings[0].listed);
        let paid = music_shop_listings(&entries, Some(&side_music_answer(false)));
        assert!(!paid[0].free);
        assert!(paid[0].listed);
    }

    #[test]
    fn music_shop_listings_stay_empty_without_catalog() {
        assert!(music_shop_listings(&[], Some(&side_music_answer(true))).is_empty());
        assert!(music_shop_listings(&[], None).is_empty());
    }

    fn select_music_control_text() -> String {
        [
            "NUMBER_OF_DIALOG 0x01",
            "DAILOG_SELECTMUSIC 0x02",
            "{",
            "BOUND \"Dialog_SelectMusic.bnd\"",
            "IDC_SEL 0X00100000",
            "IDC_ALBUM 0X10500001 \"AlbumList.ojs\"",
            "IDC_LOAD 0X10500002 \"MusicLoading.ojs\"",
            "}",
            "",
        ]
        .join("\n")
    }

    /// Seam: pure ControlList parser; no exe runtime claim.
    #[test]
    fn select_music_dialog_names_entries_in_block_order() {
        let list = o2jam_file::parse_control_list(&select_music_control_text()).unwrap();
        assert_eq!(SELECT_MUSIC_DIALOG_BLOCK, "DAILOG_SELECTMUSIC");
        assert_eq!(SELECT_MUSIC_BIND_FILE, "Dialog_SelectMusic.bnd");
        assert_eq!(
            select_music_sprite_names(&list),
            vec!["AlbumList.ojs".to_owned(), "MusicLoading.ojs".to_owned()]
        );
    }

    /// Seam: pure name table; the eight strings are the exe pointer table at
    /// 0x6455bc (ev_282cae2f7a98d7f3f14387907ec94de4a3b9449665d9a308ea1bd45a2b16e85a).
    #[test]
    fn select_genre_filters_name_the_reference_columns() {
        // The genre names are the exe pointer table at `0x6455bc`
        // (fresh REA `ev_282cae2f7a98d7f3f14387907ec94de4a3b9449665d9a308ea1bd45a2b16e85a`);
        // the lanking board reads the same table.
        assert_eq!(
            SELECT_GENRE_FILTERS,
            [
                "전체",
                "발라드",
                "락",
                "댄스",
                "힙합/R&B",
                "재즈/펑크",
                "클래식",
                "기타"
            ]
        );
    }

    /// OPEN DEVIATION: negative parser case (a list without the DAILOG_SELECTMUSIC block names no sprites).
    /// next evidence step: exe loader absence pin (statics pin, #916).
    #[test]
    fn select_music_dialog_stays_empty_without_block() {
        let list = o2jam_file::parse_control_list(&side_control_text()).unwrap();
        assert!(select_music_sprite_names(&list).is_empty());
    }

    /// Seam: pure OJNList catalog walk; exe row source FUN_004441f0
    /// (ev_4541e85029772c697cada8eedcd0e4efcf29459a236cd03bd77ed7053b6b8aa2).
    #[test]
    fn select_songs_walk_catalog_skipping_dead_slots() {
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        let songs = select_music_songs(&entries, None);
        assert_eq!(songs.len(), 2);
        assert_eq!(songs[0].song_id, 757);
        assert_eq!(songs[0].title, "First");
        assert_eq!(songs[0].artist, "Band");
        assert_eq!(songs[1].song_id, 770);
        assert_eq!(songs[1].artist, "Band");
        assert!(select_music_songs(&[], None).is_empty());
    }

    /// Seam: pure row builder (three difficulty slots per song); exe row
    /// source FUN_004441f0 (ev_4541e85029772c697cada8eedcd0e4efcf29459a236cd03bd77ed7053b6b8aa2).
    #[test]
    fn select_rows_repeat_each_song_per_difficulty_slot() {
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        let songs = select_music_songs(&entries, None);
        let rows = select_music_rows(&songs, SelectMusicFilter::ALL);
        assert_eq!(rows.len(), 6);
        assert_eq!(rows[0].song.song_id, 757);
        assert_eq!(rows[0].slot, 0);
        assert_eq!(rows[0].letter(), "E");
        assert_eq!(rows[2].slot, 2);
        assert_eq!(rows[2].letter(), "H");
        assert_eq!(rows[3].song.song_id, 770);
        assert_eq!(rows[3].slot, 0);
        assert_eq!(rows[5].slot, 2);
        assert!(select_music_rows(&[], SelectMusicFilter::ALL).is_empty());
    }

    /// Seam: pure click-band math; the ten row bands are the archive
    /// `IDC_BUTTON_DSMUSIC_EXTEND1..10` controls (no exe runtime claim).
    #[test]
    fn select_visible_rows_pin_the_exe_dialog_row_count() {
        assert_eq!(select_row_hit(344, 150 + 9 * 23, 100), Some(9));
        assert_eq!(select_row_hit(344, 150 + 10 * 23, 100), None);
    }

    /// Seam: pure click-band math; rects are the archive row bands
    /// (331,150)-(762,173), pitch 23 (no exe runtime claim).
    #[test]
    fn select_row_pitch_and_top_pin_the_exe_band_geometry() {
        assert_eq!(select_row_hit(344, 149, 100), None);
        assert_eq!(select_row_hit(344, 150, 100), Some(0));
    }

    /// Seam: pure archive-inventory count; ControlList STEP1/2/3 buttons
    /// are 5/6/8 (no exe runtime claim).
    #[test]
    fn select_filter_columns_pin_button_counts() {
        assert_eq!(SELECT_LEVEL_BUTTONS.len(), 5);
        assert_eq!(SELECT_LABEL_BUTTONS.len(), 6);
        assert_eq!(SELECT_GENRE_BUTTONS.len(), 8);
    }

    // Exe: `%3d/%3d` at VA `0x645aa0` (`FUN_00447e70`), ten rows per
    // page (fresh REA
    // `ev_4541e85029772c697cada8eedcd0e4efcf29459a236cd03bd77ed7053b6b8aa2`).
    #[test]
    fn select_pager_caption_uses_ten_rows_per_page() {
        assert_eq!(select_pager_caption(10, 0), "  1/  1");
        assert_eq!(select_pager_caption(11, 0), "  1/  2");
        assert_eq!(select_pager_caption(20, 1), "  2/  2");
    }

    /// Seam: pure row filter model; exe rows come from the local OJNList
    /// table (FUN_004441f0, ev_4541e85029772c697cada8eedcd0e4efcf29459a236cd03bd77ed7053b6b8aa2).
    #[test]
    fn no_owned_song_words_leave_the_local_catalog_rows_visible() {
        // Live chain: main.rs::run_play -> stage_session_catalog ->
        //   ScreenGame::set_song_catalog_with_labels ->
        //   ScreenGame::select_rows -> select_music_rows_owned_by.
        // The exe's dialog rows come from the local OJNList song table
        // (FUN_004441f0, file 0x441f0; REA ev_212e3f02…); the wired
        // owned-song words are sent to the server as 2024
        // (FUN_00492980, file 0x492980; REA ev_d7d2e412…), not used
        // as a row filter. Seats with no owned words therefore cannot
        // empty the picker.
        let songs = filter_catalog_songs();
        let rows = select_music_rows_owned_by(&songs, SelectMusicFilter::ALL, &HashSet::new());
        assert_eq!(
            rows.len(),
            9,
            "three catalog songs still show their three charts each"
        );
        assert_eq!(rows[0].song.song_id, 101);
        assert_eq!(rows[8].song.song_id, 103);
    }

    /// Seam: pure click-band math (top inclusive, 23 px pitch, x band
    /// 344..781); no exe runtime claim.
    #[test]
    fn select_row_hit_maps_the_search_table_bands() {
        // Row bands run at the audited pitch inside the table band;
        // tops inclusive, past the staged rows never.
        assert_eq!(select_row_hit(400, 150, 6), Some(0));
        assert_eq!(select_row_hit(400, 172, 6), Some(0));
        assert_eq!(select_row_hit(400, 173, 6), Some(1));
        assert_eq!(select_row_hit(780, 196, 6), Some(2));
        assert_eq!(select_row_hit(781, 160, 6), None);
        assert_eq!(select_row_hit(343, 160, 6), None);
        assert_eq!(select_row_hit(400, 149, 6), None);
        assert_eq!(select_row_hit(400, 160, 1), Some(0));
        assert_eq!(select_row_hit(400, 173, 1), None);
        assert_eq!(select_row_hit(400, 160, 0), None);
        assert_eq!(select_row_hit(400, 379, 30), Some(9));
        assert_eq!(select_row_hit(400, 380, 30), None);
    }

    /// Seam: pure key matcher; exe FUN_00444630 filters title/artist by the
    /// 2-byte key table at 0x6454d8 and the doubled-form tables at
    /// 0x645498/94/90/8c/88 (ev_4541e85029772c697cada8eedcd0e4efcf29459a236cd03bd77ed7053b6b8aa2).
    #[test]
    fn index_keys_match_korean_initials_and_doubled_forms() {
        // `FUN_00444630` compares the key name's first two bytes with
        // the title/artist's first two bytes; jamo keys name the
        // leading consonant, and keys 0/2/5/6/8 also take the doubled
        // form (VA `0x645498` and neighbours).
        assert_eq!(select_index_key(0), Some("ㄱ"));
        assert_eq!(select_index_key(18), Some("ㅉ"));
        assert_eq!(select_index_key(41), Some("R"));
        assert_eq!(select_index_key(42), None);
        assert!(select_index_matches(0, "가나다"));
        assert!(select_index_matches(0, "까다"));
        assert!(select_index_matches(2, "따다"));
        assert!(select_index_matches(6, "싸다"));
        assert!(!select_index_matches(0, "나다"));
        assert!(!select_index_matches(0, "Alpha"));
        assert!(select_index_matches(19, "전체 노래"));
        assert!(select_index_matches(24, "Alpha"));
        assert!(select_index_matches(41, "rock"));
        assert!(!select_index_matches(41, "Band"));
    }

    /// Seam: pure row model on a zero-level fixture; no exe runtime claim.
    #[test]
    fn select_rows_leave_levels_and_grades_undrawn() {
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        let songs = select_music_songs(&entries, None);
        let rows = select_music_rows(&songs, SelectMusicFilter::ALL);
        assert!(rows.iter().all(|row| row.level().is_none()));
        assert!(rows.iter().all(|row| row.grade().is_none()));
    }

    /// Seam: pure catalog-word parse; exe row builder copies per-chart levels
    /// (FUN_004441f0, ev_4541e85029772c697cada8eedcd0e4efcf29459a236cd03bd77ed7053b6b8aa2).
    #[test]
    fn select_rows_name_each_chart_level_from_the_catalog_record() {
        // The select-entry builder reads the level as `u16[difficulty]`
        // over the catalog record words (file `0x44268`): easy = low
        // half of `+24`, normal = high half, hard = `+28`. A row must
        // ink that chart's level, not a shared dash.
        let mut record = side_song_record(757, 124.0, "First", "o2ma757.ojm");
        record[20..24].copy_from_slice(&((14u32 << 16) | 5u32).to_le_bytes());
        record[24..28].copy_from_slice(&20u32.to_le_bytes());
        let mut blob = 1u32.to_le_bytes().to_vec();
        blob.extend_from_slice(&record);
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        let songs = select_music_songs(&entries, None);
        let rows = select_music_rows(&songs, SelectMusicFilter::ALL);
        assert_eq!(
            rows.iter().map(|row| row.level()).collect::<Vec<_>>(),
            vec![Some(5), Some(14), Some(20)]
        );
        assert!(rows.iter().all(|row| row.grade().is_none()));
    }

    /// Seam: pure install-scan model over fixture files; no exe runtime claim.
    #[test]
    fn select_songs_take_their_availability_from_the_install_scan() {
        // §1: the install scan decides, not the catalog and not the
        // server. 757's chart file exists, so its rows are playable
        // (all three chart bits); 770 has no file, so its rows carry
        // no chart bit and refuse. No scan (`None`) keeps both
        // selectable — no local knowledge.
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        let seat = o2jam_file::installed_music(["o2ma757.ojn"]);
        let songs = select_music_songs(&entries, Some(&seat));
        assert_eq!(songs[0].song_id, 757);
        assert!(songs[0].installed);
        assert_eq!(songs[0].charts, ChartMask::ALL);
        assert_eq!(songs[1].song_id, 770);
        assert!(!songs[1].installed);
        assert_eq!(songs[1].charts, ChartMask::NONE);
        let rows = select_music_rows(&songs, SelectMusicFilter::ALL);
        assert!(rows[..3].iter().all(|row| row.playable()));
        assert!(rows[3..].iter().all(|row| !row.playable()));
        assert!(select_music_songs(&entries, None)
            .iter()
            .all(|song| song.installed));
    }

    /// Song ids of the rows a filter keeps.
    fn kept_song_ids(songs: &[SelectMusicSong], filter: SelectMusicFilter) -> Vec<u32> {
        select_music_rows(songs, filter)
            .iter()
            .map(|row| row.song.song_id)
            .collect()
    }

    /// Seam: pure predicate; exe FUN_00446950 level arms test 1..7,
    /// 8..18, 19..26, >=27 (ev_1927ad6da3bb65801ff861dbb91260d8bec439fb4c1fd812198ef4c9decbbb94).
    #[test]
    fn level_bands_keep_their_pinned_edges() {
        // Ticket #273, STEP1 filter (VA 0x446950, 5-arm table VA
        // 0x447038): 1 <= level < 8, 8 <= level < 19, 19 <= level < 27,
        // then level >= 27. Signed compares on the row's chart level.
        use SelectLevelBand::{All, Easy, High, Highest, Intermediate};
        assert!(All.keeps(0) && All.keeps(50));
        assert!(Easy.keeps(1) && Easy.keeps(7));
        assert!(!Easy.keeps(0) && !Easy.keeps(8));
        assert!(Intermediate.keeps(8) && Intermediate.keeps(18));
        assert!(!Intermediate.keeps(7) && !Intermediate.keeps(19));
        assert!(High.keeps(19) && High.keeps(26));
        assert!(!High.keeps(18) && !High.keeps(27));
        assert!(Highest.keeps(27) && Highest.keeps(50));
        assert!(!Highest.keeps(26));
    }

    /// Seam: pure predicate; exe FUN_00447050 compares row +4 to 1..5
    /// (ev_1927ad6da3bb65801ff861dbb91260d8bec439fb4c1fd812198ef4c9decbbb94).
    #[test]
    fn label_buttons_keep_their_own_bucket_only() {
        // STEP2 filter (VA 0x447050, 6-arm table VA 0x447718): button n
        // keeps the rows whose `entry+0x4` bucket equals n (GOLD 1 ..
        // SILVER 5); a song with no bucket matches no button.
        use SelectLabelFilter::{All, Black, Blue, Gold, Red, Silver};
        for (button, bucket) in [(Gold, 1u16), (Black, 2), (Blue, 3), (Red, 4), (Silver, 5)] {
            assert!(button.keeps(Some(bucket)), "button keeps its bucket");
            assert!(!button.keeps(None), "a bucketless song matches no button");
            assert!(!button.keeps(Some(bucket % 5 + 1)), "no other bucket");
        }
        assert!(All.keeps(Some(1)) && All.keeps(None));
    }

    /// Seam: pure predicate; exe FUN_00447730 compares row +0x214 to
    /// 0..10 with the 2/3/9, 4/5, 6/7 pairs
    /// (ev_1927ad6da3bb65801ff861dbb91260d8bec439fb4c1fd812198ef4c9decbbb94).
    #[test]
    fn genre_buttons_keep_their_pinned_id_sets() {
        // STEP3 filter (VA 0x447730, 8-arm table VA 0x447e50): ballad 0,
        // rock 1, dance 2/3/9, hiphop/R&B 4/5, jazz/funk 6/7, classic
        // 8, ETC 10.
        use SelectGenreFilter::{All, Ballad, Classic, Dance, Etc, HipHopSoul, JazzFunk, Rock};
        assert!((0..=10).all(|genre| All.keeps(genre)));
        assert!(Ballad.keeps(0) && !Ballad.keeps(1));
        assert!(Rock.keeps(1) && !Rock.keeps(0) && !Rock.keeps(2));
        assert!(Dance.keeps(2) && Dance.keeps(3) && Dance.keeps(9));
        assert!(!Dance.keeps(0) && !Dance.keeps(4) && !Dance.keeps(10));
        assert!(HipHopSoul.keeps(4) && HipHopSoul.keeps(5) && !HipHopSoul.keeps(6));
        assert!(JazzFunk.keeps(6) && JazzFunk.keeps(7) && !JazzFunk.keeps(8));
        assert!(Classic.keeps(8) && !Classic.keeps(9));
        assert!(Etc.keeps(10) && !Etc.keeps(9));
    }

    /// Seam: pure filter composition over the fixture; exe predicates are
    /// FUN_00446950/FUN_00447050/FUN_00447730
    /// (ev_1927ad6da3bb65801ff861dbb91260d8bec439fb4c1fd812198ef4c9decbbb94).
    #[test]
    fn select_music_rows_narrow_per_filter_column() {
        // Ticket #273: each column narrows the search table on its own.
        let songs = filter_catalog_songs();
        assert_eq!(kept_song_ids(&songs, SelectMusicFilter::ALL).len(), 9);
        let level = |band| SelectMusicFilter {
            level: band,
            ..SelectMusicFilter::ALL
        };
        assert_eq!(
            kept_song_ids(&songs, level(SelectLevelBand::Easy)),
            vec![101, 101, 101]
        );
        assert_eq!(
            kept_song_ids(&songs, level(SelectLevelBand::Intermediate)),
            vec![102, 102]
        );
        assert_eq!(
            kept_song_ids(&songs, level(SelectLevelBand::High)),
            vec![102]
        );
        assert_eq!(
            kept_song_ids(&songs, level(SelectLevelBand::Highest)),
            vec![103, 103, 103]
        );
        let label = SelectMusicFilter {
            label: SelectLabelFilter::Black,
            ..SelectMusicFilter::ALL
        };
        assert_eq!(kept_song_ids(&songs, label), vec![102, 102, 102]);
        let genre = |genre| SelectMusicFilter {
            genre,
            ..SelectMusicFilter::ALL
        };
        assert_eq!(
            kept_song_ids(&songs, genre(SelectGenreFilter::Ballad)),
            vec![101, 101, 101]
        );
        assert_eq!(
            kept_song_ids(&songs, genre(SelectGenreFilter::Etc)),
            vec![103, 103, 103]
        );
    }

    /// Seam: pure filter state composition (level -> label -> genre); no exe
    /// runtime claim.
    #[test]
    fn select_filters_compose_as_and_in_click_order() {
        // The chain runs level -> label -> genre (master +0x640 ->
        // +0x650 -> +0x660 -> +0x670), so the columns intersect.
        let songs = filter_catalog_songs();
        let mut filter = SelectMusicFilter::ALL;
        filter.choose(SelectFilterChoice::Level(SelectLevelBand::Intermediate));
        filter.choose(SelectFilterChoice::Label(SelectLabelFilter::Black));
        filter.choose(SelectFilterChoice::Genre(SelectGenreFilter::Rock));
        assert_eq!(
            filter,
            SelectMusicFilter {
                level: SelectLevelBand::Intermediate,
                label: SelectLabelFilter::Black,
                genre: SelectGenreFilter::Rock,
            }
        );
        assert_eq!(kept_song_ids(&songs, filter), vec![102, 102]);
        // A column that no song satisfies empties the table.
        filter.choose(SelectFilterChoice::Genre(SelectGenreFilter::Classic));
        assert!(kept_song_ids(&songs, filter).is_empty());
    }

    /// Seam: pure filter-state transition; the exe dispatcher writes 0 into
    /// the later filter words before chaining (FUN_0043e9b0,
    /// ev_2ff873c58bc07c681711f1f723f3cb5dcb0a2d6fa3d59501e0f49bb27f52e866).
    #[test]
    fn select_filter_click_clears_the_columns_chained_after_it() {
        // The exe click path stores 0 (ALL) into the later columns
        // before chaining (level click VA 0x446d08..0x446d14, label
        // click VA 0x4473d3..0x4473df), so filters combine in click
        // order, level first.
        let mut filter = SelectMusicFilter::ALL;
        filter.choose(SelectFilterChoice::Label(SelectLabelFilter::Black));
        filter.choose(SelectFilterChoice::Genre(SelectGenreFilter::Rock));
        assert_eq!(filter.label, SelectLabelFilter::Black);
        assert_eq!(filter.genre, SelectGenreFilter::Rock);
        // A level click drops both later columns.
        filter.choose(SelectFilterChoice::Level(SelectLevelBand::Easy));
        assert_eq!(filter.level, SelectLevelBand::Easy);
        assert_eq!(filter.label, SelectLabelFilter::All);
        assert_eq!(filter.genre, SelectGenreFilter::All);
        let songs = filter_catalog_songs();
        assert_eq!(kept_song_ids(&songs, filter), vec![101, 101, 101]);
        // A label click drops only the genre column.
        filter.choose(SelectFilterChoice::Genre(SelectGenreFilter::Rock));
        filter.choose(SelectFilterChoice::Label(SelectLabelFilter::Black));
        assert_eq!(filter.level, SelectLevelBand::Easy);
        assert_eq!(filter.label, SelectLabelFilter::Black);
        assert_eq!(filter.genre, SelectGenreFilter::All);
        // Level Easy x label BLACK leaves nothing (song 101 is GOLD).
        assert!(kept_song_ids(&songs, filter).is_empty());
    }

    /// Seam: pure staged-rect hit map over synthetic placements; no exe
    /// runtime claim.
    #[test]
    fn select_filter_choice_maps_the_staged_buttons() {
        // Every filter button of the staged dialog maps to its column
        // value; the gaps between the columns and the table band map
        // to nothing.
        let placements = filter_button_placements();
        let hitters = [
            (70, 160, SelectFilterChoice::Level(SelectLevelBand::Easy)),
            (70, 248, SelectFilterChoice::Level(SelectLevelBand::Highest)),
            (
                160,
                190,
                SelectFilterChoice::Label(SelectLabelFilter::Black),
            ),
            (
                160,
                277,
                SelectFilterChoice::Label(SelectLabelFilter::Silver),
            ),
            (
                260,
                300,
                SelectFilterChoice::Genre(SelectGenreFilter::Classic),
            ),
            (260, 333, SelectFilterChoice::Genre(SelectGenreFilter::Etc)),
            (260, 130, SelectFilterChoice::Genre(SelectGenreFilter::All)),
        ];
        for (x, y, want) in hitters {
            assert_eq!(select_filter_choice_at(&placements, x, y), Some(want));
        }
        // Column gaps and the search table never answer as filters.
        for (x, y) in [(122, 160), (222, 160), (400, 160), (70, 47)] {
            assert_eq!(select_filter_choice_at(&placements, x, y), None);
        }
        assert_eq!(select_filter_choice_at(&[], 70, 160), None);
    }

    /// Exe captions: search `검색결과 (%d곡)` (VA `0x645ab8`), picked
    /// `선곡결과 (%d곡)` (VA `0x645aa8`), pager `%3d/%3d` (VA `0x645aa0`)
    /// from `FUN_00447e70` (fresh REA
    /// `ev_4541e85029772c697cada8eedcd0e4efcf29459a236cd03bd77ed7053b6b8aa2`,
    /// `ev_282cae2f7a98d7f3f14387907ec94de4a3b9449665d9a308ea1bd45a2b16e85a`).
    /// Seam: pure caption formatter.
    #[test]
    fn select_captions_count_rows_and_pages() {
        assert_eq!(select_search_caption(1608), "검색결과 (1608곡)");
        assert_eq!(select_picked_caption(), "선곡결과 (0곡)");
        assert_eq!(select_pager_caption(1608, 0), "  1/161");
        assert_eq!(select_pager_caption(1608, 2), "  3/161");
        assert_eq!(select_pager_caption(1608, 999), "161/161");
        assert_eq!(select_pager_caption(0, 0), "  1/  1");
        assert_eq!(select_pager_caption(10, 0), "  1/  1");
        assert_eq!(select_pager_caption(11, 1), "  2/  2");
    }

    /// Exe banner `%s -> %s 검색 결과입니다.` (VA `0x645a64`,
    /// `FUN_00447050`) with both slots on `전체` (fresh REA
    /// `ev_84cfab6e127c8d22c2fec2ec266691e8d509563d852d9cce3d3aed9c580bd530`).
    /// Seam: pure caption formatter.
    #[test]
    fn select_status_line_names_the_all_filter_path() {
        assert_eq!(select_status_line(), "전체 -> 전체 검색 결과입니다.");
    }

    /// Synthetic INDEX-button placements in the audited file shape:
    /// `counts` cells per row (top row first) at `pitch` x-step,
    /// codes carrying ordinals 87.. like the genuine bind pairing.
    fn index_button_placements(counts: &[usize], pitch: i32) -> Vec<ScenePlacement> {
        let mut placements = Vec::new();
        let mut ordinal = 87usize;
        for (row, count) in counts.iter().enumerate() {
            for cell in 0..*count {
                let code = 0x8C00_0000u32 | (ordinal as u32 + 1);
                placements.push(ScenePlacement {
                    role: PlacementRole::Single,
                    id: String::new(),
                    code,
                    sprite: None,
                    rect: Rect {
                        x: 345 + pitch * cell as i32,
                        y: 440 + 15 * row as i32,
                        w: 14,
                        h: 14,
                    },
                });
                ordinal += 1;
            }
        }
        placements
    }

    /// Seam: pure placement arithmetic over synthetic INDEX cells (27/15,
    /// 15 px pitch); no exe runtime claim.
    #[test]
    fn select_chosung_layout_counts_the_index_button_inventory() {
        // FILE per the audit: the grid derives from the INDEX-button
        // inventory (27 cells over 15 below) and the x-pitch is the
        // exact 15 px file step.
        let layout = select_chosung_layout(&index_button_placements(&[27, 15], 15))
            .expect("INDEX buttons stage a layout");
        assert_eq!(layout.row_cells, vec![27, 15]);
        assert_eq!(layout.pitch, 15);
    }

    /// Seam: pure placement arithmetic (smallest positive x-step); no exe
    /// runtime claim.
    #[test]
    fn select_chosung_layout_uses_the_smallest_row_pitch() {
        // A divergent pitch must reach the painter: letters land by
        // the staged file step, not the constant.
        let layout = select_chosung_layout(&index_button_placements(&[27, 15], 20))
            .expect("INDEX buttons stage a layout");
        assert_eq!(layout.row_cells, vec![27, 15]);
        assert_eq!(layout.pitch, 20);
    }

    /// Native rect of one authored control, read from the `.bnd` the
    /// ControlList block binds (never from staging output).
    fn authored_dialog_rect(placed: &o2jam_file::PlacedControl<'_>) -> Rect {
        let corners = placed.rect.expect("ordinal pairing always yields a rect");
        Rect {
            x: i32::try_from(corners.x1.min(corners.x2)).unwrap_or(i32::MAX),
            y: i32::try_from(corners.y1.min(corners.y2)).unwrap_or(i32::MAX),
            w: corners.x2.abs_diff(corners.x1),
            h: corners.y2.abs_diff(corners.y1),
        }
    }

    /// True while one staged rect is the authored rect itself or a
    /// `SET` clone inside its parent box (the exe's clone write-back).
    fn rect_is_bound_or_cloned(authored: Rect, staged: Rect) -> bool {
        if staged == authored {
            return true;
        }
        let right = authored
            .x
            .saturating_add(i32::try_from(authored.w).unwrap_or(0));
        let bottom = authored
            .y
            .saturating_add(i32::try_from(authored.h).unwrap_or(0));
        let staged_right = staged
            .x
            .saturating_add(i32::try_from(staged.w).unwrap_or(0));
        let staged_bottom = staged
            .y
            .saturating_add(i32::try_from(staged.h).unwrap_or(0));
        authored.x <= staged.x
            && staged_right <= right
            && authored.y <= staged.y
            && staged_bottom <= bottom
    }

    /// One authored control's staged rect must be its own, or a clone
    /// contained in its parent box.
    fn assert_control_keeps_its_rect(
        id: &str,
        expected: Rect,
        staged_art: &crate::staging::StagedArt,
    ) {
        let staged: Vec<_> = staged_art
            .placements
            .iter()
            .filter(|candidate| candidate.id == id)
            .collect();
        assert!(
            staged
                .iter()
                .any(|candidate| rect_is_bound_or_cloned(expected, candidate.rect)),
            "{id} must stage at its ordinal rect {expected:?}, got {:?}",
            staged
                .iter()
                .map(|candidate| candidate.rect)
                .collect::<Vec<_>>()
        );
    }

    /// Every `SET` member must sit at its parent's origin plus the
    /// template-local rect the ControlList authored for that member.
    fn assert_set_clones_keep_their_origins(
        block: &o2jam_file::ControlBlock,
        authored: &[o2jam_file::PlacedControl<'_>],
        staged_art: &crate::staging::StagedArt,
    ) {
        for set in &block.sets {
            let Some(group) = set.params.get(1).copied().filter(|code| *code != 0) else {
                continue;
            };
            let codes: Vec<u32> = set
                .entries
                .iter()
                .filter(|entry| crate::avatar::entry_takes_rect(entry) && entry.sprite.is_some())
                .map(|entry| entry.code)
                .collect();
            let members: Vec<_> = authored
                .iter()
                .filter(|placed| codes.contains(&placed.entry.code))
                .collect();
            let parents: Vec<_> = staged_art
                .placements
                .iter()
                .filter(|placed| placed.role == PlacementRole::Single)
                .filter(|placed| crate::avatar::set_group_key(placed.code) == group)
                .collect();
            assert!(
                !members.is_empty() && !parents.is_empty(),
                "SET group {group:#x} stages"
            );
            for parent in parents {
                for member in &members {
                    let template = authored_dialog_rect(member);
                    let expected = Rect {
                        x: parent.rect.x.saturating_add(template.x),
                        y: parent.rect.y.saturating_add(template.y),
                        w: template.w,
                        h: template.h,
                    };
                    assert!(
                        staged_art.placements.iter().any(|candidate| {
                            candidate.role == PlacementRole::Clone
                                && candidate.id == parent.id
                                && candidate.code == member.entry.code
                                && candidate.rect == expected
                        }),
                        "{} clone of {} must land at {expected:?}",
                        member.entry.id,
                        parent.id
                    );
                }
            }
        }
    }

    /// OPEN DEVIATION: archive-data staging invariant (134 `DAILOG_SELECTMUSIC`
    /// controls paired to `Dialog_SelectMusic.bnd`); the pairing wrapper is not
    /// freshly traced here. Next evidence step: read the exe pairing wrapper
    /// and pin from statics; test skips without install-root.
    #[test]
    fn song_dialog_controls_keep_their_ordinal_paired_rects() {
        // Ticket #404: every authored `DAILOG_SELECTMUSIC` control sits
        // on its own code-ordinal `.bnd` rect. Expected rects come from
        // an independent ControlList + bind parse; staging must place
        // each control there, or clone it inside a parent's box per the
        // exe's `SET` write-back. CI has no game data: skip cleanly.
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../install-root/O2Jam/Image/Interface1.opi");
        let Ok(archive) = std::fs::read(path) else {
            println!("SKIP song_dialog_controls_keep_their_ordinal_paired_rects: missing installed Interface1.opi");
            return;
        };
        let entries = o2jam_file::parse_opi(&archive).expect("opi parses");
        let list_entry = o2jam_file::find_opi_entry(&entries, "ControlList_Interface.txt")
            .expect("control list exists");
        let body = o2jam_file::opi_entry_body(&archive, list_entry).expect("body reads");
        let text = o2jam_file::decode_control_text(body).expect("control text decodes");
        let list = o2jam_file::parse_control_list(&text).expect("control list parses");
        let block = list
            .blocks
            .iter()
            .find(|block| block.name == super::SELECT_MUSIC_DIALOG_BLOCK)
            .expect("song-dialog block exists");
        let bind_name = block.bound_file.as_ref().expect("block binds a .bnd");
        let bind_entry =
            o2jam_file::find_opi_entry(&entries, bind_name).expect("bound .bnd entry exists");
        let bind_body = o2jam_file::opi_entry_body(&archive, bind_entry).expect("bind body reads");
        let bind = o2jam_file::parse_bnd(bind_body).expect("bind parses");
        let authored: Vec<_> = o2jam_file::pair_entries_with_rects(block, &bind)
            .into_iter()
            .collect();
        assert_eq!(authored.len(), 134, "7.55 block inventory");

        let staged_art = crate::staging::stage_dialog(
            &archive,
            crate::staging::Dialog::SelectMusic,
            crate::staging::StageContext::default(),
        )
        .art
        .expect("song dialog stages");
        let set_member_codes: Vec<u32> = block
            .sets
            .iter()
            .flat_map(|set| set.entries.iter())
            .filter(|entry| crate::avatar::entry_takes_rect(entry))
            .map(|entry| entry.code)
            .collect();
        for placed in &authored {
            if !crate::avatar::entry_takes_rect(placed.entry)
                || set_member_codes.contains(&placed.entry.code)
            {
                continue; // containers claim no rect; SET members become clones
            }
            assert_control_keeps_its_rect(
                &placed.entry.id,
                authored_dialog_rect(placed),
                &staged_art,
            );
        }
        assert_set_clones_keep_their_origins(block, &authored, &staged_art);
    }

    /// Seam: pure negative placement guard (no INDEX cells -> None); no exe
    /// runtime claim.
    #[test]
    fn select_chosung_layout_falls_back_without_index_buttons() {
        assert_eq!(select_chosung_layout(&[]), None);
        let unrelated = vec![ScenePlacement {
            role: PlacementRole::Single,
            id: String::new(),
            code: 0x8C20_0002,
            sprite: None,
            rect: Rect {
                x: 1,
                y: 2,
                w: 3,
                h: 4,
            },
        }];
        assert_eq!(select_chosung_layout(&unrelated), None);
    }

    /// OPEN DEVIATION: archive-data inventory check over the 134 installed
    /// dialog controls; no fresh exe static. Next evidence step: pin the
    /// control-class dispatch table; test skips without install-root.
    #[test]
    fn select_chrome_inventory_covers_every_bound_control() {
        // docs/select-chrome.md #285: every control in the installed
        // DAILOG_SELECTMUSIC block must resolve to an inventoried
        // family. CI has no game data, so the installed archive is a
        // skip, not an invented control list.
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../install-root/O2Jam/Image/Interface1.opi");
        let Some(archive) = std::fs::read(path).ok() else {
            println!("SKIP select_chrome_inventory_covers_every_bound_control: missing installed Interface1.opi");
            return;
        };
        let entries = o2jam_file::parse_opi(&archive).expect("opi parses");
        let list_entry = o2jam_file::find_opi_entry(&entries, "ControlList_Interface.txt")
            .expect("control list exists");
        let body = o2jam_file::opi_entry_body(&archive, list_entry).expect("body reads");
        let text = o2jam_file::decode_control_text(body).expect("control text decodes");
        let list = o2jam_file::parse_control_list(&text).expect("control list parses");
        let block = list
            .blocks
            .iter()
            .find(|block| block.name == super::SELECT_MUSIC_DIALOG_BLOCK)
            .expect("song-dialog block exists");
        let controls = block.all_entries();
        assert_eq!(controls.len(), 134, "7.55 block inventory");
        let unmapped: Vec<&str> = controls
            .iter()
            .filter(|entry| select_chrome_family(&entry.id).is_none())
            .map(|entry| entry.id.as_str())
            .collect();
        assert!(unmapped.is_empty(), "unmapped controls: {unmapped:?}");
    }

    /// Seam: pure catalog lookup; exe Waiting caption resolves the catalog
    /// title in FUN_004b2e30 (ev_eae6f2283941df39fe44eac132aeee0102a4501c4013ab33332e1a974d34fc94).
    #[test]
    fn waiting_song_title_resolves_only_real_songs() {
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        assert_eq!(waiting_song_title(&entries, 757), Some("First"));
        assert_eq!(waiting_song_title(&entries, 770), Some("Second"));
        assert_eq!(waiting_song_title(&entries, 999), None);
        assert_eq!(waiting_song_title(&[], 757), None);
    }

    fn side_rank_update(ranks: [u8; 8]) -> GameStatsUpdate {
        GameStatsUpdate {
            member_id: 0,
            kind_code: 0,
            value: 0,
            ranks,
        }
    }

    /// OPEN DEVIATION: Lanking has no exe painter, control handler or
    /// state class (`docs/parity/lanking-statics.md`), so the board's
    /// use of 4015 rank bytes is shell design; the 4015 byte layout is
    /// pinned by the Playing audit (`FUN_0055fa20`). Next evidence
    /// step: a live Lanking board capture. Seam: pure row filter.
    #[test]
    fn lanking_live_rows_follow_broadcast_order_skipping_seats() {
        let rows = live_rank_rows(Some(&side_rank_update([1, 0, 3, 0, 0, 0, 0, 2])));
        assert_eq!(
            rows,
            vec![
                LiveRankRow { slot: 0, rank: 1 },
                LiveRankRow { slot: 2, rank: 3 },
                LiveRankRow { slot: 7, rank: 2 },
            ]
        );
    }

    /// OPEN DEVIATION: same shell-side Lanking row filter as above; no
    /// exe Lanking consumer exists. Seam: pure row filter.
    #[test]
    fn lanking_live_rows_stay_empty_without_broadcast() {
        assert!(live_rank_rows(None).is_empty());
        assert!(live_rank_rows(Some(&side_rank_update([0; 8]))).is_empty());
    }

    /// CONFIRMED: level 0/1/2 map to EASY/NORMAL/HARD and the FREE button label is the exe CP949 text `튜토리얼` at file 0x247ad4 (ASCII FREE absent). Evidence: ev_757d22ecde9ec513a6272a4a8695bb82ee247c9e3943d816d65a81e3f59749bf, ev_fae1e1b6e4c57c716460c1ab21e3c93b4f0bb5268f601041f3968b228ac6f6c1; seam: pure band table.
    #[test]
    fn planet_bands_cover_every_level_slot() {
        assert_eq!(PlanetBand::of_level(0), Some(PlanetBand::Easy));
        assert_eq!(PlanetBand::of_level(1), Some(PlanetBand::Normal));
        assert_eq!(PlanetBand::of_level(2), Some(PlanetBand::Hard));
        assert_eq!(PlanetBand::of_level(3), None);
        for band in PLANET_BANDS {
            assert_eq!(PlanetBand::of_level(band.level()), Some(band));
        }
        assert_eq!(
            [
                PlanetBand::Easy.name(),
                PlanetBand::Normal.name(),
                PlanetBand::Hard.name()
            ],
            ["EASY", "NORMAL", "HARD"]
        );
        assert_eq!(PLANET_FREE_LABEL, "튜토리얼");
        assert_eq!(
            o2jam_text::decode_cp949(PLANET_CAPTIONS[3].cp949).expect("pinned CP949"),
            PLANET_FREE_LABEL,
            "FREE label equals the exe TEXT FREE CP949 string"
        );
    }

    /// CONFIRMED: three catalog songs pair with all three bands in order. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure mission builder over synthetic catalog.
    #[test]
    fn planet_missions_pair_every_song_with_every_band() {
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        let missions = planet_missions(&entries);
        assert_eq!(missions.len(), 6);
        assert_eq!(missions[0].band, PlanetBand::Easy);
        assert_eq!(missions[0].song_id, 757);
        assert_eq!(missions[2].band, PlanetBand::Hard);
        assert_eq!(missions[3].song_id, 770);
        assert_eq!(missions[5].band, PlanetBand::Hard);
        assert!(planet_missions(&[]).is_empty());
    }

    /// CONFIRMED: mission filter returns only the requested band. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure mission filter.
    #[test]
    fn planet_missions_for_band_lists_only_the_picked_band() {
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        let hard = planet_missions_for_band(&entries, PlanetBand::Hard);
        assert_eq!(hard.len(), 2);
        assert!(hard.iter().all(|mission| mission.band == PlanetBand::Hard));
        assert_eq!(hard[0].song_id, 757);
        assert_eq!(hard[1].title, "Second");
        assert!(planet_missions_for_band(&[], PlanetBand::Easy).is_empty());
    }

    /// CONFIRMED: song count skips dead catalog slots. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure catalog helper.
    #[test]
    fn planet_song_count_skips_dead_slots() {
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        assert_eq!(planet_song_count(&entries), 2);
        assert_eq!(planet_song_count(&[]), 0);
    }

    /// CONFIRMED: band census returns three bands with per-band song counts. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure census helper.
    #[test]
    fn planet_band_census_counts_every_song_per_band() {
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        let census = planet_band_census(&entries);
        assert_eq!(
            census.map(|entry| entry.band),
            [PlanetBand::Easy, PlanetBand::Normal, PlanetBand::Hard]
        );
        assert!(census.iter().all(|entry| entry.song_count == 2));
        assert!(planet_band_census(&[])
            .iter()
            .all(|entry| entry.song_count == 0));
    }

    /// CONFIRMED: band/free captions format NAME (count); the free caption uses the exe TEXT FREE label `튜토리얼` at file 0x247ad4. Evidence: ev_757d22ecde9ec513a6272a4a8695bb82ee247c9e3943d816d65a81e3f59749bf, ev_fae1e1b6e4c57c716460c1ab21e3c93b4f0bb5268f601041f3968b228ac6f6c1; seam: shell caption helper.
    #[test]
    fn planet_captions_carry_band_and_song_count() {
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        let census = planet_band_census(&entries);
        assert_eq!(planet_band_caption(&census[0]), "EASY (2)");
        assert_eq!(planet_band_caption(&census[2]), "HARD (2)");
        assert_eq!(
            planet_free_caption(planet_song_count(&entries)),
            "튜토리얼 (2)"
        );
        assert_eq!(planet_free_caption(0), "튜토리얼 (0)");
    }

    /// OPEN DEVIATION: Lanking's left list numbering is shell design; the
    /// exe has no Lanking painter or handler (`docs/parity/lanking-statics.md`).
    /// Next evidence step: live Lanking board capture. Seam: pure catalog walk.
    #[test]
    fn lanking_positions_follow_catalog_order() {
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        let rows = lanking_rows(&entries);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].position, 1);
        assert_eq!(rows[0].song_id, 757);
        assert_eq!(rows[0].title, "First");
        assert_eq!(rows[1].position, 2);
        assert_eq!(rows[1].song_id, 770);
        assert!(lanking_rows(&[]).is_empty());
    }

    /// OPEN DEVIATION: shell-side Lanking song lookup (no exe consumer).
    /// Next evidence step: live Lanking board capture. Seam: pure catalog walk.
    #[test]
    fn lanking_row_for_song_resolves_catalog_position() {
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        let row = lanking_row_for_song(&entries, 770).unwrap();
        assert_eq!(row.position, 2);
        assert_eq!(row.title, "Second");
        assert_eq!(lanking_row_for_song(&entries, 757).unwrap().position, 1);
    }

    /// OPEN DEVIATION: shell-side Lanking song lookup (no exe consumer).
    /// Next evidence step: live Lanking board capture. Seam: pure catalog walk.
    #[test]
    fn lanking_row_for_song_misses_dead_slots_and_unknown_ids() {
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        assert_eq!(lanking_row_for_song(&entries, 999), None);
        assert_eq!(lanking_row_for_song(&[], 757), None);
    }

    /// OPEN DEVIATION: the caption format is shell presentation; no exe
    /// Lanking caption writer exists. Next evidence step: live board capture.
    /// Seam: pure format.
    #[test]
    fn lanking_caption_counts_rows() {
        assert_eq!(lanking_caption(2), "RANKING (2)");
        assert_eq!(lanking_caption(0), "RANKING (0)");
    }

    fn lanking_button(code: u32, x: i32, y: i32) -> ScenePlacement {
        ScenePlacement {
            role: PlacementRole::Single,
            id: String::new(),
            code,
            sprite: None,
            rect: Rect { x, y, w: 40, h: 16 },
        }
    }

    /// OPEN DEVIATION: the sort/pager codes are authored in
    /// `ControlList_Interface.txt`, but the exe has zero literal refs to
    /// any Lanking control code and no state class
    /// (`docs/parity/lanking-statics.md`). The mapping is shell-side
    /// design; next evidence step: a live Lanking entry path and
    /// SendInput sweep. Seam: pure staged-rect dispatch.
    #[test]
    fn lanking_clicks_answer_the_exe_named_sort_and_pager_codes() {
        // Every named control answers at its authored code; the tier
        // button lands nowhere in this shell model.
        let placements = vec![
            lanking_button(LANKING_SORT_TITLE_CODE, 10, 10),
            lanking_button(LANKING_SORT_DIFF_CODE, 60, 10),
            lanking_button(LANKING_SORT_BPM_CODE, 110, 10),
            lanking_button(LANKING_SORT_ARTIST_CODE, 160, 10),
            lanking_button(LANKING_LPAGE_PREV_CODE, 10, 40),
            lanking_button(LANKING_LPAGE_NEXT_CODE, 60, 40),
            lanking_button(LANKING_RPAGE_PREV_CODE, 110, 40),
            lanking_button(LANKING_RPAGE_NEXT_CODE, 160, 40),
            lanking_button(0x5220_0009, 210, 10),
        ];
        assert_eq!(
            lanking_action_at(&placements, 15, 15),
            Some(LankingAction::Sort(LankingSort::Title))
        );
        assert_eq!(
            lanking_action_at(&placements, 65, 15),
            Some(LankingAction::Sort(LankingSort::Diff))
        );
        assert_eq!(
            lanking_action_at(&placements, 115, 15),
            Some(LankingAction::Sort(LankingSort::Bpm))
        );
        assert_eq!(
            lanking_action_at(&placements, 165, 15),
            Some(LankingAction::Sort(LankingSort::Artist))
        );
        assert_eq!(
            lanking_action_at(&placements, 15, 45),
            Some(LankingAction::LViewPrev)
        );
        assert_eq!(
            lanking_action_at(&placements, 65, 45),
            Some(LankingAction::LViewNext)
        );
        assert_eq!(
            lanking_action_at(&placements, 115, 45),
            Some(LankingAction::RViewPrev)
        );
        assert_eq!(
            lanking_action_at(&placements, 165, 45),
            Some(LankingAction::RViewNext)
        );
        assert_eq!(lanking_action_at(&placements, 215, 15), None);
        assert_eq!(lanking_action_at(&placements, 500, 500), None);
    }

    /// OPEN DEVIATION: no exe Lanking handler exists for any of these
    /// authored hit areas (`docs/parity/lanking-statics.md`). Next
    /// evidence step: live Lanking entry and input sweep. Seam: pure
    /// staged-rect dispatch.
    #[test]
    fn lanking_row_picks_answer_the_left_hit_areas() {
        // Five staged `LVIEW_EX` hit areas name the five visible
        // slots; the shared LANK template tiles over them; the
        // `RVIEW_EX` toggles stay display-only (no consumer pins
        // them) and land nowhere.
        let mut placements: Vec<ScenePlacement> = (0i32..5)
            .map(|slot| {
                lanking_button(
                    LANKING_LVIEW_TOGGLE_FIRST_CODE + slot as u32,
                    700,
                    100 + slot * 84,
                )
            })
            .collect();
        placements.push(lanking_button(LANKING_ROW_LANK_CODE, 600, 100));
        placements.push(lanking_button(LANKING_RVIEW_TOGGLE_FIRST_CODE, 500, 400));
        assert_eq!(
            lanking_lview_slots(&placements).len(),
            5,
            "five staged hit areas"
        );
        assert_eq!(
            lanking_action_at(&placements, 705, 105),
            Some(LankingAction::SelectRow(0))
        );
        assert_eq!(
            lanking_action_at(&placements, 705, 440),
            Some(LankingAction::SelectRow(4))
        );
        assert_eq!(lanking_action_at(&placements, 705, 600), None);
        // The shared LANK button resolves its slot through the
        // staged left slots.
        assert_eq!(
            lanking_action_at(&placements, 605, 105),
            Some(LankingAction::SelectRow(0))
        );
        assert_eq!(
            lanking_action_at(&placements, 605, 275),
            Some(LankingAction::SelectRow(2))
        );
        // The right-row toggle lands nowhere (display-only OPEN).
        assert_eq!(lanking_action_at(&placements, 505, 405), None);
        // No LANK template staged: its clicks land nowhere, while
        // the hit areas still answer.
        let bare: Vec<ScenePlacement> = placements[..5].to_vec();
        assert_eq!(
            lanking_action_at(&bare, 605, 105),
            None,
            "unstaged LANK template answers nothing"
        );
        assert_eq!(
            lanking_action_at(&bare, 705, 105),
            Some(LankingAction::SelectRow(0))
        );
    }

    /// OPEN DEVIATION: sort directions and field mapping are shell design
    /// (docs/parity/lanking-statics.md: no exe sort arm). Next evidence
    /// step: live Lanking board capture and SendInput sweep. Seam: pure
    /// catalog map and sort.
    #[test]
    fn lanking_songs_read_catalog_fields_and_sort_keys() {
        let blob = side_catalog();
        let entries = o2jam_file::parse_ojn_list(&blob).unwrap();
        let mut songs = lanking_songs(&entries);
        assert_eq!(songs.len(), 2);
        assert_eq!(songs[0].title, "First");
        assert_eq!(songs[0].artist, "Band");
        assert_eq!(songs[0].bpm, 124.0);
        sort_lanking_songs(&mut songs, LankingSort::Bpm);
        assert_eq!(songs[0].song_id, 757);
        sort_lanking_songs(&mut songs, LankingSort::Title);
        assert_eq!(songs[0].title, "First");
        assert_eq!(songs[1].title, "Second");
        let (start, end) = lanking_page_window(songs.len(), LANKING_LVIEW_ROWS, 0);
        assert_eq!((start, end), (0, 2));
        assert_eq!(
            lanking_page_window(songs.len(), LANKING_LVIEW_ROWS, 1),
            (2, 2)
        );
    }

    /// OPEN DEVIATION: the 2028 handler fills the row vector
    /// (`FUN_0055b230`, VA `0x55b230`,
    /// `ev_dca831cfcf6db192b0af78e8528a98b5d597ffb6c4824b2082bef63411103cdc`),
    /// but no exe painter maps fields to cells; the cell order and arrow
    /// word are shell design. Next evidence step: live Lanking capture.
    /// Seam: pure field formatter.
    #[test]
    fn lanking_rank_cells_render_fetched_lines_and_blank_fill() {
        let entry = RankEntry {
            rank: 3,
            nickname: "Rival".to_string(),
            battles: 40,
            wins: 25,
            win_rate: 62,
            delta: RankDelta::Down,
            rank_delta: 2,
        };
        assert_eq!(
            lanking_rank_cells(&entry),
            [
                "3".to_string(),
                "Rival".to_string(),
                "40".to_string(),
                "25".to_string(),
                "62".to_string(),
                "DOWN".to_string(),
            ]
        );
        // The exe's zeroed display-fill row paints no cells.
        assert!(lanking_rank_cells(&RankEntry::default())
            .iter()
            .all(String::is_empty));
    }

    #[test]
    fn payment_labels_name_both_billing_views() {
        let labels = payment_labels();
        assert_eq!(labels.len(), 2);
        assert_eq!(labels[0].block, PAYMENT_BLOCK);
        assert_eq!(labels[0].page, PAYMENT_PAGE);
        assert_eq!(
            labels[0].page, "payment_input.aspx",
            "payment_input.aspx: staged page expected payment_input.aspx, got {}",
            labels[0].page
        );
        assert_eq!(labels[1].block, PAYMENT2_BLOCK);
        assert_eq!(labels[1].page, GIFT_PAGE);
        assert_eq!(
            labels[1].page, "gift_input.aspx",
            "gift_input.aspx: staged page expected gift_input.aspx, got {}",
            labels[1].page
        );
    }

    #[test]
    fn payment_staging_rows_use_the_pinned_page_names() {
        let pages = crate::staging::PAYMENT_PAGES;
        assert_eq!(pages[0].page, PAYMENT_PAGE);
        assert_eq!(
            pages[0].page, "payment_input.aspx",
            "payment_input.aspx: staged row expected payment_input.aspx, got {}",
            pages[0].page
        );
        assert_eq!(pages[1].page, GIFT_PAGE);
        assert_eq!(
            pages[1].page, "gift_input.aspx",
            "gift_input.aspx: staged row expected gift_input.aspx, got {}",
            pages[1].page
        );
    }

    #[test]
    fn payment_url_paths_name_the_pinned_billing_rows() {
        let labels = payment_labels();
        assert_eq!(labels[0].url_path(), PAYMENT_URL_PATH);
        assert_eq!(
            labels[0].url_path(),
            "np/billing/payment/payment_input.aspx",
            "payment_input.aspx: staged path expected np/billing/payment/payment_input.aspx, got {}",
            labels[0].url_path()
        );
        assert_eq!(labels[1].url_path(), GIFT_URL_PATH);
        assert_eq!(
            labels[1].url_path(),
            "np/billing/gift/gift_input.aspx",
            "gift_input.aspx: staged path expected np/billing/gift/gift_input.aspx, got {}",
            labels[1].url_path()
        );
    }

    #[test]
    fn payment_view_captions_pair_block_with_path() {
        let labels = payment_labels();
        assert_eq!(
            payment_view_caption(&labels[0]),
            "STATE_PAYMENT np/billing/payment/payment_input.aspx"
        );
        assert_eq!(
            payment_view_caption(&labels[1]),
            "STATE_PAYMENT2 np/billing/gift/gift_input.aspx"
        );
    }

    /// OPEN DEVIATION (capture-pinned view): next evidence step is the
    /// stopped-state read of `FUN_00556680`'s argument and list.
    #[test]
    fn itemshop_charge_plate_at_b8_click_opens_cash_charge() {
        // OPEN DEVIATION (capture-pinned): the b8 drive clicks the
        // charge plate at (92,355); the plate's parsed
        // State_ItemShop.bnd rect contains that point and its control
        // code maps to the Cash Charge view. Exe `FUN_00499760` case
        // `0x14200004` only posts the type-`0x12` busy notice when
        // `FUN_00556680(0)` returns zero (`ev_cce9620b94851a0d2473106dec4f6eb062f52eb24d180de57ed1d1cfcc1dd5ec`);
        // the observed Payment view is not statically traced. Next
        // evidence step: stopped-state read of `FUN_00556680`'s argument
        // and list at the moment of the plate press.
        let plate = ScenePlacement {
            role: PlacementRole::Single,
            id: "IDC_BUTTON_SSHOP_CHARGEMONEY".to_owned(),
            code: SHOP_CHARGE_MONEY_CODE,
            sprite: Some("Shop_Btn_MCashCharge.ojs".to_owned()),
            rect: Rect {
                x: 56,
                y: 340,
                w: 91,
                h: 24,
            },
        };
        assert_eq!(
            shop_action_at(std::slice::from_ref(&plate), 92, 355),
            Some(ShopAction::OpenCashCharge)
        );
        assert_eq!(shop_action_at(std::slice::from_ref(&plate), 92, 339), None);
    }

    /// CONFIRMED: next-step note names SendInput and 0x19201006, not FIRSTSTEP. Evidence: ev_1f90400ce7f174dd84088f488e8fabd32fb4a1633ddbb018117a84257ee208a6; seam: planning constant, no runtime claim.
    #[test]
    fn planet_tutorial_plate_next_step_names_only_the_dead_plate() {
        // `S-PLAY-B3` pins Room FIRSTSTEP; only the dimmed Planet
        // TUTORIAL plate (`0x19201006`) still lacks a live click sweep.
        let step = PLANET_TUTORIAL_PLATE_NEXT_STEP;
        assert!(step.contains("SendInput"), "{step}");
        assert!(step.contains("0x19201006"), "{step}");
        assert!(!step.contains("FIRSTSTEP"), "{step}");
    }

    #[test]
    fn wallet_starts_empty_without_wire_data() {
        let state = WalletState::default();
        assert_eq!(state.gem, None);
        assert!(state.rows().iter().all(|row| row.amount.is_none()));
        assert_eq!(
            wallet_row_captions(&state),
            vec![
                "GEM --".to_owned(),
                "CASH POINT --".to_owned(),
                "POINT --".to_owned(),
                "O2 CASH --".to_owned(),
                "MUSIC CASH --".to_owned(),
                "ITEM CASH --".to_owned(),
            ]
        );
    }

    #[test]
    fn wallet_applies_cash_point_refresh_words() {
        let mut state = WalletState::default();
        state.apply_cash_point(&SyncCashPointResponse {
            gem: 1200,
            cash_point: 30,
        });
        assert_eq!(state.gem, Some(1200));
        assert_eq!(state.cash_point, Some(30));
        assert_eq!(state.point, None);
    }

    #[test]
    fn wallet_applies_sell_success_gem_word() {
        let mut state = WalletState::default();
        state.apply_cash_point(&SyncCashPointResponse {
            gem: 1200,
            cash_point: 30,
        });
        state.apply_sell_response(&SellItemResponse {
            result: 0,
            gem: Some(1500),
        });
        assert_eq!(state.gem, Some(1500));
        assert_eq!(state.cash_point, Some(30));
        assert_eq!(state.point, None);
    }

    #[test]
    fn wallet_keeps_gem_on_sell_error() {
        let mut state = WalletState::default();
        state.apply_cash_point(&SyncCashPointResponse {
            gem: 1200,
            cash_point: 30,
        });
        state.apply_sell_response(&SellItemResponse {
            result: -96,
            gem: None,
        });
        assert_eq!(state.gem, Some(1200));
        assert_eq!(state.cash_point, Some(30));
    }

    #[test]
    fn wallet_applies_purchase_prefix_words() {
        let mut state = WalletState::default();
        state.apply_purchase_prefix(&SyncItemPurchasePrefix {
            gem: 1200,
            point: 7,
            o2_cash: 450,
            cash_point: 30,
        });
        assert_eq!(state.gem, Some(1200));
        assert_eq!(state.point, Some(7));
        assert_eq!(state.o2_cash, Some(450));
        assert_eq!(state.cash_point, Some(30));
        assert_eq!(state.music_cash, None);
    }

    #[test]
    fn wallet_applies_purchase_wallet_pair() {
        let mut state = WalletState::default();
        state.apply_purchase_wallets(&SyncItemPurchaseWallets {
            music_cash: 450,
            item_cash: 125,
        });
        assert_eq!(state.music_cash, Some(450));
        assert_eq!(state.item_cash, Some(125));
        assert_eq!(state.gem, None);
    }

    #[test]
    fn wallet_applies_music_purchase_words() {
        // Live caller chain (Tier 2 proves it):
        //   OnlineSession::paint (GameLoop) -> poll_music_buy -> drain_music_buy
        //   -> ScreenGame::apply_music_purchase_response -> WalletState::apply_music_purchase.
        use o2jam_net::shop::{MusicEntry, SyncMusicPurchaseResponse};
        let mut state = WalletState::default();
        state.apply_music_purchase(&SyncMusicPurchaseResponse {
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
        });
        assert_eq!(state.gem, Some(1000));
        assert_eq!(state.point, Some(250));
        assert_eq!(state.o2_cash, Some(5000));
        assert_eq!(state.music_cash, Some(120));
        assert_eq!(state.item_cash, Some(340));
        assert_eq!(state.cash_point, Some(56));
    }

    #[test]
    fn wallet_applies_character_cash_words() {
        // Live caller chain:
        //   main.rs::run_play -> setup_online -> stage_online_identity
        //   -> ScreenGame::set_myroom_character -> WalletState::apply_character_cash.
        let mut state = WalletState::default();
        state.apply_character_cash(&CharacterInfo {
            gem: 1100,
            point: 11,
            o2_cash: 500,
            music_cash: 120,
            item_cash: 340,
            cash_point: 22,
            ..CharacterInfo::default()
        });
        assert_eq!(state.gem, Some(1100));
        assert_eq!(state.point, Some(11));
        assert_eq!(state.o2_cash, Some(500));
        assert_eq!(state.music_cash, Some(120));
        assert_eq!(state.item_cash, Some(340));
        assert_eq!(state.cash_point, Some(22));
    }

    #[test]
    fn myroom_bag_pager_frames_spell_the_exe_01_of_03() {
        // Live caller chain: `paint_side` -> `paint_scene_figures_selected`
        // -> this digit frame selector. The exe stamps the four digits from
        // the page word `+0x354` and the page count `+0x358` in `FUN_004a9050`
        // (VA `0x4a9050`, file `0xa9050`,
        // ev_f4a4d8d79069cda853fe8a315618d544a6aa499a7486c225987bf5d62710d06c):
        // current page frames `0x1550002F`/`0x15500030`, count frames
        // `0x15500031`/`0x15500032`, each digit as frame value+1. The v3
        // frame reads 01/03; stacking the ten digit frames reads 9/9/9/9.
        use super::super::side::myroom::{MYROOM_BAG_PAGE_DIGITS, MYROOM_BAG_PAGE_FIRST_CODE};
        assert_eq!(
            myroom_bag_page_digit(MYROOM_BAG_PAGE_FIRST_CODE, 0, 3),
            Some(0)
        );
        assert_eq!(
            myroom_bag_page_digit(MYROOM_BAG_PAGE_FIRST_CODE + 1, 0, 3),
            Some(1)
        );
        assert_eq!(
            myroom_bag_page_digit(MYROOM_BAG_PAGE_FIRST_CODE + 2, 0, 3),
            Some(0)
        );
        assert_eq!(
            myroom_bag_page_digit(MYROOM_BAG_PAGE_FIRST_CODE + 3, 0, 3),
            Some(3)
        );
        assert_eq!(
            myroom_bag_page_digit(MYROOM_BAG_PAGE_FIRST_CODE + MYROOM_BAG_PAGE_DIGITS, 0, 3),
            None
        );
    }

    /// Live chain: OnlineSession::paint (GameLoop) ->
    /// ScreenGame::paint_myroom_overlay -> myroom_wallet_captions.
    /// OPEN DEVIATION: the exe writes MGAME_MONEY/O2JAM_MONEY from the
    /// 5029 words (`FUN_004a3400`, VA `0x4a3400`,
    /// `ev_c1001054fb1cb9b28d65c8a6fb76b105f76040cfee0de887663b874cf2f16fab`),
    /// but full-image search finds no writer literal for
    /// `0x15400059..5B` (`ev_26a54f16b32b03a6d51aa40f63e533c69539fa9bae54871b854af49d2bf8aa49`,
    /// `ev_fc9fdf3a2c9b8d03ca0249b46ee1f7110e0f283bda51b4f376b12c9146661bbe`).
    /// Next evidence step: computed-reference sweep for the O2/MUSIC/ITEM
    /// cash captions or a live capture.
    #[test]
    fn myroom_wallet_captions_read_the_wallet() {
        let mut state = WalletState::default();
        state.apply_purchase_wallets(&SyncItemPurchaseWallets {
            music_cash: 120,
            item_cash: 340,
        });
        state.apply_purchase_prefix(&SyncItemPurchasePrefix {
            gem: 1000,
            point: 250,
            o2_cash: 5000,
            cash_point: 56,
        });
        let captions = myroom_wallet_captions(&state);
        assert_eq!(caption_text(&captions, MYROOM_O2CASH_CODE), Some("5000"));
        assert_eq!(caption_text(&captions, MYROOM_MUSICCASH_CODE), Some("120"));
        assert_eq!(caption_text(&captions, MYROOM_ITEMCASH_CODE), Some("340"));
    }

    /// Golden generation guard for the MyRoom module move: folds the
    /// cluster's dispatch, selection, rows and captions into one word.
    /// Seam: pure shell output hash, not an exe value claim (no exe
    /// evidence pin is claimed). Live caller chain: the MyRoom paint and
    /// click paths feed the hashed values.
    #[test]
    fn myroom_cluster_pins_observable_outputs_hash() {
        // Golden guard for the #139 module move: folds the cluster's
        // code dispatch, selection transitions, staged rows, and
        // captions into one word. A pure move keeps this byte-identical.
        let table = myroom_twelve_item_table();
        let inventory = vec![1, 3, 999, 0, 12];
        let mut character = CharacterInfo {
            nickname: "Pin".to_owned(),
            level: 7,
            wins: 3,
            battles: 4,
            experience: 900,
            penalty_count: 1,
            penalty_level: 2,
            ..CharacterInfo::default()
        };
        character.item_gifts.push(GiftItemInfo {
            gift_id: 7,
            item_id: 2,
            sender: "Sender".to_owned(),
        });

        let mut selection = MyRoomState::new();
        selection.record_slot_press(4);
        selection.turn_bag_page(MyRoomStep::Next, myroom_bag_pages(&inventory, &table));
        selection.pick_bag_cell(Some(1));
        selection.turn_gift_page(MyRoomStep::Next, 1);
        selection.pick_gift_cell(Some(0));

        let bag = myroom_bag_rows(&table, &inventory, selection.bag_page())
            .iter()
            .map(|row| (row.item_id, row.name))
            .collect::<Vec<_>>();
        let gift_views = myroom_gift_views(&table, &[], &character);
        let last_gift_page = myroom_gift_pages(&gift_views).saturating_sub(1);
        let gift_page = myroom_gift_page(&gift_views, selection.gift_page().min(last_gift_page));
        let mut wallet = WalletState::default();
        wallet.apply_purchase_wallets(&SyncItemPurchaseWallets {
            music_cash: 120,
            item_cash: 340,
        });
        wallet.apply_purchase_prefix(&SyncItemPurchasePrefix {
            gem: 1000,
            point: 250,
            o2_cash: 5000,
            cash_point: 56,
        });
        let hit = myroom_action_at(
            &[myroom_hit_placement(MYROOM_SLOT_FIRST_CODE + 2, 10, 10)],
            MyRoomLowerTab::Bag,
            11,
            11,
        );

        let observed = format!(
            "{:?}|{}/{:?}/{:?}/{}/{:?}|{bag:?}|{gift_page:?}|{:?}|{:?}|{:?}|{:?}|{hit:?}",
            [
                MYROOM_SLOT_FIRST_CODE,
                MYROOM_BAG_FIRST_CODE,
                MYROOM_GIFT_FIRST_CODE,
                MYROOM_BACK_CODE,
                MYROOM_NICKNAME_CODE,
            ]
            .map(myroom_action_for_code),
            selection.selected_slot(),
            selection.bag_page(),
            selection.bag_cell(),
            selection.gift_page(),
            selection.gift_cell(),
            myroom_identity_captions(&character),
            myroom_wallet_captions(&wallet),
            myroom_gift_captions(&gift_views, 0, selection.gift_cell()),
            (myroom_equip_slot(5, 3), myroom_equip_slot(1, 2)),
        );
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for byte in observed.bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
        }
        // G and W cells ink the two settled 5029 wallet words
        // (`docs/shop-buy.md` file `0x163900`); #799 changed the STATUS
        // number formats and next-up source to the exe's pinned table.
        assert_eq!(
            hash, 0xE67D_E4BA_3C80_AC78,
            "MyRoom outputs drifted: {observed}"
        );
    }

    #[test]
    fn wallet_keeps_latest_wire_words() {
        let mut state = WalletState::default();
        state.apply_cash_point(&SyncCashPointResponse {
            gem: 1200,
            cash_point: 30,
        });
        state.apply_purchase_prefix(&SyncItemPurchasePrefix {
            gem: 900,
            point: 7,
            o2_cash: 450,
            cash_point: 25,
        });
        assert_eq!(state.gem, Some(900));
        assert_eq!(state.cash_point, Some(25));
    }

    #[test]
    fn total_gem_bar_names_live_gem() {
        let mut state = WalletState::default();
        assert_eq!(total_gem_caption(&state), "TOTAL GEM --");
        state.apply_cash_point(&SyncCashPointResponse {
            gem: 1200,
            cash_point: 30,
        });
        assert_eq!(total_gem_caption(&state), "TOTAL GEM 1200");
    }

    #[test]
    fn wallet_rows_follow_display_order() {
        let mut state = WalletState::default();
        state.apply_purchase_prefix(&SyncItemPurchasePrefix {
            gem: 1200,
            point: 7,
            o2_cash: 450,
            cash_point: 30,
        });
        state.apply_purchase_wallets(&SyncItemPurchaseWallets {
            music_cash: 450,
            item_cash: 125,
        });
        let rows = state.rows();
        assert_eq!(rows.len(), WALLET_ROW_COUNT);
        assert_eq!(
            rows.map(|row| row.label),
            [
                GEM_LABEL,
                CASH_POINT_LABEL,
                POINT_LABEL,
                O2_CASH_LABEL,
                MUSIC_CASH_LABEL,
                ITEM_CASH_LABEL
            ]
        );
        assert_eq!(
            wallet_row_captions(&state),
            vec![
                "GEM 1200".to_owned(),
                "CASH POINT 30".to_owned(),
                "POINT 7".to_owned(),
                "O2 CASH 450".to_owned(),
                "MUSIC CASH 450".to_owned(),
                "ITEM CASH 125".to_owned(),
            ]
        );
    }

    #[test]
    fn wallet_row_caption_hides_unknown_amounts() {
        let row = WalletRow::named(GEM_LABEL, None);
        assert_eq!(wallet_row_caption(&row), "GEM --");
        let funded = WalletRow::named(GEM_LABEL, Some(1200));
        assert_eq!(wallet_row_caption(&funded), "GEM 1200");
    }

    fn side_free_pass_info(kind: FreePassType, expiry_secs: i32) -> SyncFreePassResponse {
        use o2jam_net::wallet::UserFreePassInfo;
        SyncFreePassResponse {
            result_code: 0,
            info: Some(UserFreePassInfo {
                gem: 1,
                point: 2,
                o2_cash: 3,
                music_cash: 4,
                item_cash: 5,
                free_pass_type: kind,
                cash_point: 6,
                duration: String::new(),
                expiry_secs,
            }),
        }
    }

    #[test]
    fn free_pass_starts_unknown_without_wire_data() {
        let state = FreePassState::default();
        assert_eq!(state.result, None);
        assert_eq!(state.kind, None);
        assert_eq!(state.expiry_secs, None);
        assert_eq!(
            free_pass_row_captions(&state),
            vec![
                "FREE PASS RESULT --".to_owned(),
                "FREE PASS --".to_owned(),
                "EXPIRY --".to_owned(),
            ]
        );
    }

    #[test]
    fn free_pass_applies_result_only_body_without_snapshot() {
        let mut state = FreePassState::default();
        state.apply_free_pass_response(&SyncFreePassResponse {
            result_code: 0,
            info: None,
        });
        assert_eq!(state.result, Some(SyncFreePassResult::Success));
        assert_eq!(state.kind, None);
        assert_eq!(state.expiry_secs, None);
        assert_eq!(
            free_pass_row_captions(&state),
            vec![
                "FREE PASS RESULT SUCCESS".to_owned(),
                "FREE PASS --".to_owned(),
                "EXPIRY --".to_owned(),
            ]
        );
    }

    #[test]
    fn free_pass_applies_snapshot_kind_and_expiry() {
        let mut state = FreePassState::default();
        state.apply_free_pass_response(&side_free_pass_info(FreePassType::PremiumTime, 3600));
        assert_eq!(state.result, Some(SyncFreePassResult::Success));
        assert_eq!(state.kind, Some(FreePassType::PremiumTime));
        assert_eq!(state.expiry_secs, Some(3600));
        assert_eq!(
            free_pass_row_captions(&state),
            vec![
                "FREE PASS RESULT SUCCESS".to_owned(),
                "FREE PASS PREMIUM TIME".to_owned(),
                "EXPIRY 3600".to_owned(),
            ]
        );
    }

    #[test]
    fn free_pass_clears_snapshot_on_result_only_follow_up() {
        let mut state = FreePassState::default();
        state.apply_free_pass_response(&side_free_pass_info(FreePassType::Top100, 60));
        state.apply_free_pass_response(&SyncFreePassResponse {
            result_code: 0,
            info: None,
        });
        assert_eq!(state.kind, None);
        assert_eq!(state.expiry_secs, None);
        assert_eq!(free_pass_kind_caption(state.kind), "--");
        assert_eq!(free_pass_expiry_caption(state.expiry_secs), "--");
    }

    #[test]
    fn free_pass_renders_placeholder_on_unknown_result_code() {
        let mut state = FreePassState::default();
        state.apply_free_pass_response(&SyncFreePassResponse {
            result_code: 7,
            info: None,
        });
        assert_eq!(state.result, None);
        assert_eq!(free_pass_result_caption(state.result), "--");
        assert_eq!(
            free_pass_row_captions(&state)[0],
            "FREE PASS RESULT --".to_owned()
        );
    }

    #[test]
    fn free_pass_names_unknown_verdict_without_guessing() {
        let mut state = FreePassState::default();
        state.apply_free_pass_response(&SyncFreePassResponse {
            result_code: 0xFFFF_FFA2,
            info: None,
        });
        assert_eq!(state.result, Some(SyncFreePassResult::Unknown));
        assert_eq!(free_pass_result_caption(state.result), "UNKNOWN");
    }

    #[test]
    fn free_pass_kind_labels_name_every_flag() {
        assert_eq!(free_pass_kind_label(FreePassType::None), "NONE");
        assert_eq!(free_pass_kind_label(FreePassType::AllMusic), "ALL MUSIC");
        assert_eq!(free_pass_kind_label(FreePassType::NewMusic), "NEW MUSIC");
        assert_eq!(
            free_pass_kind_label(FreePassType::Top100Extended),
            "TOP 100 EXTENDED"
        );
        assert_eq!(
            free_pass_kind_label(FreePassType::PremiumTime),
            "PREMIUM TIME"
        );
        assert_eq!(free_pass_kind_caption(None), "--");
        assert_eq!(
            free_pass_kind_caption(Some(FreePassType::Top100)),
            "TOP 100"
        );
    }

    /// CONFIRMED: tutorial backdrop loads from archive and rejects garbage/empty. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure archive loader.
    #[test]
    fn tutorial_backdrop_loads_from_archive() {
        let red = sprite55_blob(1, 0x0000, 1, 1, &[0x00, 0x7C]);
        let archive = archive_blob(&[(TUTORIAL_BACKGROUND_SPRITE, &red)]);
        assert_eq!(load_tutorial_backdrop(&archive).unwrap().len(), 1);
        assert!(load_tutorial_backdrop(b"garbage").is_none());
        assert!(load_tutorial_backdrop(&archive_blob(&[])).is_none());
    }

    #[test]
    fn music_shop_cash_needs_all_three_wallet_words_to_be_short() {
        // seam: the exe ladder is a pure comparison of the staged bag
        // totals with globals 0x768B4C/50/54 and 0x768B44
        // (ev_26ac6479…); the click guards own the live chain.
        let totals = MusicShopBagTotals {
            cash: Some(60),
            gem: Some(5),
        };
        let gate = MusicShopCheckoutGate {
            web_busy: false,
            bag_count: 1,
        };
        let mut short = WalletState {
            gem: Some(100),
            o2_cash: Some(50),
            music_cash: Some(40),
            item_cash: Some(200),
            ..WalletState::default()
        };
        assert_eq!(
            music_shop_checkout_decision(&totals, &short, &gate, CheckoutMode::Buy),
            MusicShopCheckoutDecision::Notice(MusicShopNotice::InsufficientCash)
        );

        short.music_cash = Some(300);
        short.item_cash = Some(300);
        assert_eq!(
            music_shop_checkout_decision(&totals, &short, &gate, CheckoutMode::Buy),
            MusicShopCheckoutDecision::Approved(CheckoutMode::Buy)
        );
    }

    #[test]
    fn an_unstaged_music_bag_price_keeps_the_checkout_unpinned() {
        // seam: no price source means no exe comparison can be claimed.
        let totals = MusicShopBagTotals {
            cash: None,
            gem: Some(5),
        };
        let gate = MusicShopCheckoutGate {
            web_busy: false,
            bag_count: 1,
        };
        let wallet = WalletState {
            gem: Some(100),
            o2_cash: Some(500),
            ..WalletState::default()
        };
        assert_eq!(
            music_shop_checkout_decision(&totals, &wallet, &gate, CheckoutMode::Buy),
            MusicShopCheckoutDecision::Unpinned
        );
    }

    #[test]
    fn an_empty_music_bag_makes_the_checkout_silent() {
        // seam: FUN_0053bbb0's zero count ends both exe arms with no
        // post and no send (ev_26ac6479…).
        let totals = MusicShopBagTotals::default();
        let gate = MusicShopCheckoutGate {
            web_busy: false,
            bag_count: 0,
        };
        assert_eq!(
            music_shop_checkout_decision(
                &totals,
                &WalletState::default(),
                &gate,
                CheckoutMode::Gift
            ),
            MusicShopCheckoutDecision::Silent
        );
    }

    /// CONFIRMED: side scene paints nothing when figures are absent. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure painter.
    #[test]
    fn side_scene_skips_figures_without_art() {
        let list = o2jam_file::parse_control_list(&side_control_text()).unwrap();
        let block = scene_block(&list, SHOP_BLOCK).unwrap();
        let bnd = o2jam_file::parse_bnd(&bnd_blob(&[(0, 0, 8, 8), (0, 0, 8, 8)])).unwrap();
        let placed = bind_side_scene(block, &bnd);
        let mut buf = vec![0x123456u32; 8 * 8];
        paint_side_scene(
            &mut Frame {
                buf: &mut buf,
                w: 8,
                h: 8,
            },
            &placed,
            &HashMap::new(),
        );
        assert_eq!(buf, vec![0x123456u32; 8 * 8]);
    }
}

#[cfg(test)]
mod cart_cell_mapping_tests {
    use super::*;

    fn good(price: u32, gem_price: Option<u32>) -> ShopGood {
        ShopGood {
            item_id: 1,
            name: "Hair".to_owned(),
            price,
            won_price_word: 0,
            gem_price_word: 0,
            purchase_kind: None,
            gem_price,
            experience_bonus_percent: 0,
            jam_money_bonus_percent: 0,
        }
    }

    fn cart_type_rows() -> (Vec<Rect>, Vec<ScenePlacement>) {
        let slots: Vec<Rect> = (0..SHOP_CART_ROWS)
            .map(|row| Rect {
                x: 137,
                y: 464 + i32::try_from(row).unwrap_or_default() * 18,
                w: 282,
                h: 15,
            })
            .collect();
        let icons = slots
            .iter()
            .map(|slot| ScenePlacement {
                role: crate::avatar::PlacementRole::Single,
                id: "IDC_IMAGE_CART_TYPE".to_owned(),
                code: SHOP_CART_TYPE_CODE,
                sprite: Some(SHOP_CART_TYPE_SPRITE.to_owned()),
                rect: Rect {
                    x: 154,
                    y: slot.y,
                    w: 14,
                    h: 15,
                },
            })
            .collect();
        (slots, icons)
    }

    /// Live chain: ScreenGame::paint_side -> paint_side_scene_selected
    /// -> the `keep` closure -> shop_cart_type_row_kept ->
    /// paint_placement_layer. Exe `FUN_004a1580` (file `0xa1580`)
    /// writes a row only while `page*5 + row` is below the cart
    /// length; empty rows take its clear arm (ev_c0925f93…).
    #[test]
    fn cart_type_icons_hide_on_rows_without_a_cart_record() {
        let (slots, icons) = cart_type_rows();
        assert!(shop_cart_type_row_kept(&icons[0], &slots, 0, 1));
        assert!(!shop_cart_type_row_kept(&icons[1], &slots, 0, 1));
        assert!(!shop_cart_type_row_kept(&icons[4], &slots, 0, 1));
        assert!(
            shop_cart_type_row_kept(&icons[4], &slots, 1, 10),
            "a filled second page keeps its last row"
        );
    }

    /// Live chain: ScreenGame::paint_side -> paint_side_scene_selected
    /// -> the frame closure -> shop_cart_type_frame. Exe
    /// `FUN_005299b0` maps record kind 0 to frame 1 (ev_33f66505…).
    #[test]
    fn cart_type_icon_uses_the_occupied_record_frame() {
        let (slots, icons) = cart_type_rows();
        let cart = [CartRecord::from_good(&good(4500, None))];
        assert_eq!(shop_cart_type_frame(&icons[0], &slots, &cart, 0), Some(0));
        assert_eq!(shop_cart_type_frame(&icons[1], &slots, &cart, 0), None);
    }

    #[test]
    fn cart_row_cells_follow_pinned_child_ordinals_and_record_offsets() {
        // Live chain: ScreenGame::paint_side -> paint_shop_board ->
        // paint_shop_cart -> CartRecord::from_good -> cart_row_cells.
        // Statics: FUN_0x5299b0 child 0..4 (ev_33c2d34d…), record
        // kind +0, currency +2, won +0xc, gem +0x10, name +0x14.
        let record = CartRecord {
            item_id: 99,
            kind: 2,
            currency: CartCurrency::Won,
            won_price: 4500,
            gem_price: 900,
            name: "Set".to_owned(),
        };
        let cells = cart_row_cells(&record, 3);
        assert_eq!(cells.number, "3", "child 0 inks the 1-based row number");
        assert_eq!(cells.type_frame, 3, "child 1 maps set kind 2 to frame 3");
        assert_eq!(cells.name, "Set", "child 2 inks record +0x14");
        assert_eq!(
            cells.price, "    4500 W",
            "child 3 formats record +0xc as right-aligned won"
        );
        assert_eq!(cells.delete_frame, None, "child 4 is never written");
    }

    #[test]
    fn cart_totals_sum_the_local_vector_by_currency_including_zero() {
        // Live chain: ScreenGame::paint_side -> paint_shop_board ->
        // paint_shop_cart_totals -> CartTotals::from_records.
        // Statics: FUN_0x53c050 sums +0xc into W on 'C' and +0x10
        // into G on 'G' (ev_14b6e27c…); empty cart prints zeroes.
        let cart = [
            CartRecord::from_good(&good(4500, None)),
            CartRecord::from_good(&good(200, Some(3000))),
        ];
        assert_eq!(
            CartTotals::from_records(&cart),
            CartTotals {
                won: 4500,
                gem: 3000
            },
            "W and G come from the cart vector's currency bytes"
        );
        assert_eq!(
            CartTotals::from_records(&[]),
            CartTotals::default(),
            "an empty vector prints zero, never a placeholder"
        );
    }

    #[test]
    fn cart_totals_follow_the_add_time_currency_not_the_catalog_class() {
        // The cart-add sheet's two buttons pass the currency byte to
        // the helper themselves (`FUN_0053ad10`, VA `0x49d013` /
        // `0x49d3cc`, ev_13d4a69d…): a row whose class is GemOrCash
        // holds both words, and the record's own byte picks the cell.
        let mut two_prices = good(0, Some(0));
        two_prices.gem_price_word = 9500;
        two_prices.won_price_word = 4500;
        two_prices.purchase_kind = Some(ItemPurchaseKind::GemOrCash);
        let gem = CartRecord::from_good_in(&two_prices, CartCurrency::Gem);
        let won = CartRecord::from_good_in(&two_prices, CartCurrency::Won);
        assert_eq!(gem.won_price, 4500, "both words land in the record");
        assert_eq!(gem.gem_price, 9500);
        assert_eq!(
            CartTotals::from_records(&[gem]),
            CartTotals { won: 0, gem: 9500 },
            "the gem button sums the gem word"
        );
        assert_eq!(
            CartTotals::from_records(&[won]),
            CartTotals { won: 4500, gem: 0 },
            "the cash button sums the won word"
        );
    }

    #[test]
    fn cart_pager_digits_zero_pads_tens_and_blanks_empty_units_from_the_vector() {
        // Live chain: ScreenGame::paint_side -> paint_shop_board ->
        // paint_shop_cart -> cart_pager_digits -> staged 0x14500080..83.
        // The v3 cart frame's sprite readout reads `01/01` (zero-padded
        // tens, like the bag `01/03` and music-shop `01/47` pagers);
        // an empty vector still blanks every cell.
        let one = cart_pager_digits(1, 0);
        assert_eq!(one.current_tens, Some('0'), "page 1 zero-pads tens");
        assert_eq!(one.current_ones, Some('1'), "page 1 units");
        assert_eq!(one.total_tens, Some('0'), "one page zero-pads tens");
        assert_eq!(one.total_ones, Some('1'), "one total page");
        let two_pages = cart_pager_digits(6, 1);
        assert_eq!(two_pages.current_ones, Some('2'), "second page");
        assert_eq!(two_pages.total_ones, Some('2'), "ceil(6/5) pages");
        let empty = cart_pager_digits(0, 0);
        assert_eq!(empty.total_ones, None, "an empty cart blanks units");
    }

    /// OPEN DEVIATION (capture-pinned frames): next evidence step is the
    /// rendered oracle manifest.
    #[test]
    fn shop_control_rows_name_the_rest_frames_and_pager_digits() {
        // Live chain: ScreenGame::paint_side -> paint_side_scene_selected
        // -> shop_button_frame_for / shop_bag_page_digit_frame /
        // shop_cart_page_digit_frame -> paint_placement_layer. Pinned
        // frames: the v3 entry/cart exe frames (layer-vs-frame pixel
        // counts name frame 0 as the rest face; pagers read 01/03 and
        // 01/01). Mutation: returning the stacked last frame (9) for a
        // digit or 1 for a button fails the frame assertions below.
        for code in [
            SHOP_GOMYROOM_CODE,
            SHOP_CHARGE_MONEY_CODE,
            SHOP_ITEMVACATE_CODE,
            SHOP_ITEMBACK_CODE,
            SHOP_BAG_LEFT_CODE,
            SHOP_CART_RIGHT_CODE,
            SHOP_BUYITEM_CODE,
            SHOP_GIFTITEM_CODE,
            SHOP_BOY_CODE,
            SHOP_PLANET_UP_CODE,
            SHOP_ITEMBUY_FIRST_CODE + 3,
            SHOP_ITEMPRE_FIRST_CODE + 2,
        ] {
            assert_eq!(shop_button_frame_for(code), Some(0), "rest frame");
        }
        assert_eq!(shop_button_frame_for(SHOP_BACK_CODE), None);
        assert_eq!(
            shop_bag_page_digit_frame(SHOP_BAG_PAGE_CUR_TENS_CODE, 0, 3),
            Some(0)
        );
        assert_eq!(
            shop_bag_page_digit_frame(SHOP_BAG_PAGE_CUR_ONES_CODE, 0, 3),
            Some(1)
        );
        assert_eq!(
            shop_bag_page_digit_frame(SHOP_BAG_PAGE_TOT_TENS_CODE, 0, 3),
            Some(0)
        );
        assert_eq!(
            shop_bag_page_digit_frame(SHOP_BAG_PAGE_TOT_ONES_CODE, 0, 3),
            Some(3)
        );
        assert_eq!(shop_bag_page_digit_frame(SHOP_BACK_CODE, 0, 3), None);
        let digits = cart_pager_digits(1, 0);
        assert_eq!(
            shop_cart_page_digit_frame(SHOP_CART_PAGE_CUR_TENS_CODE, digits),
            Some(0)
        );
        assert_eq!(
            shop_cart_page_digit_frame(SHOP_CART_PAGE_TOT_ONES_CODE, digits),
            Some(1)
        );
        assert_eq!(
            shop_cart_page_digit_frame(SHOP_CART_PAGE_CUR_ONES_CODE, cart_pager_digits(0, 0)),
            None,
            "empty cart blanks the cell"
        );
    }

    /// OPEN DEVIATION (capture-pinned pixels): next evidence step is the
    /// rendered oracle manifest.
    #[test]
    fn baked_rest_bodies_stay_hidden_at_rest_on_their_faces() {
        // Live chain: ScreenGame::paint_at -> paint_shop ->
        // paint_side_scene_selected keep filter ->
        // shop_baked_rest_kept. Pixel proof (lane shop-cells):
        // the exe entry/cart rects for these codes equal the
        // decoded State_ItemShop.ojs backdrop layer, not either
        // body frame. Mutation: keeping a baked code (or hiding a
        // cart-face plate) fails the assertions below.
        for code in SHOP_BAKED_REST_BOTH_FACES_CODES {
            assert!(!shop_baked_rest_kept(code, false), "{code:#x}: MY BAG face");
            assert!(!shop_baked_rest_kept(code, true), "{code:#x}: cart face");
        }
        for code in SHOP_BAKED_REST_MY_BAG_CODES {
            assert!(!shop_baked_rest_kept(code, false), "{code:#x}: MY BAG face");
            assert!(
                shop_baked_rest_kept(code, true),
                "{code:#x}: cart face paints"
            );
        }
        assert!(shop_baked_rest_kept(SHOP_BACK_CODE, false));
        assert!(shop_baked_rest_kept(SHOP_BUYITEM_CODE, true));
        assert!(shop_baked_rest_kept(SHOP_ITEMBUY_FIRST_CODE, false));
    }

    /// OPEN DEVIATION (capture-pinned pixels): next evidence step is the
    /// rendered oracle manifest.
    #[test]
    fn featured_face_hides_pill_bodies_so_the_card_back_shows() {
        // Live chain: ScreenGame::paint_at -> paint_shop ->
        // paint_side_scene_selected keep filter ->
        // shop_featured_pill_kept. Pixel proof (lane entry-1_1):
        // exe pill rects equal both Shop_SetItem_Back frames at
        // 100% tol-8 and neither Buy/Wear body frame; mutation:
        // unhiding any pill group on the featured face fails below.
        for code in [
            SHOP_ITEMBUY_FIRST_CODE,
            SHOP_ITEMBUY_FIRST_CODE + SHOP_ITEM_ROWS as u32 - 1,
            SHOP_ITEMPRE_FIRST_CODE,
            SHOP_ITEMPRE_FIRST_CODE + SHOP_ITEM_ROWS as u32 - 1,
            SHOP_SET_BTN_BUY_CODE,
            SHOP_SET_BTN_WEAR_CODE,
        ] {
            assert!(!shop_featured_pill_kept(code, true), "{code:#x}: featured");
            assert!(
                shop_featured_pill_kept(code, false),
                "{code:#x}: flat face paints"
            );
        }
        assert!(shop_featured_pill_kept(SHOP_BACK_CODE, true));
        assert!(shop_featured_pill_kept(SHOP_GOMYROOM_CODE, true));
    }

    /// OPEN DEVIATION (capture-pinned backdrop): next evidence step is the
    /// rendered oracle manifest.
    #[test]
    fn extmenu_backdrop_paints_only_while_the_menu_is_open() {
        // Live chain: ScreenGame::paint_at -> paint_shop ->
        // paint_side_scene_selected keep filter ->
        // shop_extmenu_kept. The backdrop plate (209,62) covers
        // card 1; the exe entry frame shows the bare card, so the
        // plate stays hidden while the menu is closed. Mutation:
        // dropping the plate from the open-only gate fails below.
        let placed = |code| ScenePlacement {
            id: String::new(),
            code,
            sprite: None,
            rect: Rect {
                x: 0,
                y: 0,
                w: 0,
                h: 0,
            },
            role: crate::avatar::PlacementRole::Single,
        };
        assert!(!shop_extmenu_kept(&placed(SHOP_EXTMENU_BACK_CODE), false));
        assert!(shop_extmenu_kept(&placed(SHOP_EXTMENU_BACK_CODE), true));
        assert!(!shop_extmenu_kept(&placed(SHOP_EXTMENU_FIRST_CODE), false));
        assert!(shop_extmenu_kept(&placed(SHOP_EXTMENU_FIRST_CODE), true));
        // The ON tab's closed face is baked into the backdrop (lane
        // entry-1_1: exe rect equals the decoded backdrop 100% tol-8
        // on entry and cart frames); its body waits for the open state.
        assert!(!shop_extmenu_kept(&placed(SHOP_EXTMENU_ON_CODE), false));
        assert!(shop_extmenu_kept(&placed(SHOP_EXTMENU_ON_CODE), true));
        assert!(shop_extmenu_kept(&placed(SHOP_GOMYROOM_CODE), false));
        // Press path: the toggle arm never disables the ON control
        // (`FUN_00499760` case `0x14200099`, `ev_179fdc61…`), so the
        // tab answers in both states while filters stay gated.
        // Mutation: gating the hit path by the paint keeper locks the
        // menu shut and fails the press assertion below.
        assert!(shop_extmenu_hit_kept(&placed(SHOP_EXTMENU_ON_CODE), false));
        assert!(shop_extmenu_hit_kept(&placed(SHOP_EXTMENU_ON_CODE), true));
        assert!(!shop_extmenu_hit_kept(
            &placed(SHOP_EXTMENU_FIRST_CODE),
            false
        ));
        assert!(shop_extmenu_hit_kept(
            &placed(SHOP_EXTMENU_FIRST_CODE),
            true
        ));
        let mut on_tab = placed(SHOP_EXTMENU_ON_CODE);
        on_tab.rect = Rect {
            x: 500,
            y: 30,
            w: 40,
            h: 20,
        };
        assert_eq!(
            shop_action_at_on_board(&[on_tab], 510, 40, false, None),
            Some(ShopAction::ToggleExtMenu),
            "closed-menu tab press must reach the toggle arm"
        );
    }

    #[test]
    fn cart_face_flag_gates_the_buy_plate_without_using_a_cart_count() {
        // Live chain: main.rs::run_play -> ... -> ScreenGame::paint_side
        // -> shop_cart_face_controls_kept -> staged 0x14200070..73/b7.
        // Statics: FUN_0x4a1010 writes the four BUYITEM codes from the
        // cart-face flag +0x2334 and BAGSORT from its inverse.
        assert!(
            !shop_cart_face_controls_kept(SHOP_BAGSORT_CODE, true),
            "face open hides BAGSORT"
        );
        assert!(
            shop_cart_face_controls_kept(SHOP_BAGSORT_CODE, false),
            "MY BAG keeps BAGSORT"
        );
        assert!(
            shop_cart_face_controls_kept(SHOP_BUYITEM_CODE, true),
            "face open enables BUYITEM"
        );
        assert!(
            !shop_cart_face_controls_kept(SHOP_BUYITEM_CODE, false),
            "MY BAG disables BUYITEM"
        );
        assert!(
            !shop_cart_face_controls_kept(SHOP_CART_RIGHT_CODE, false),
            "MY BAG disables the pager"
        );
    }
}

#[cfg(test)]
mod shop_entry_frame_tests {
    use super::*;
    use crate::avatar::PlacementRole;

    fn placement(code: u32) -> ScenePlacement {
        ScenePlacement {
            role: PlacementRole::Clone,
            id: "IDC_BUTTON_SSHOP_SETITEM_EX1".into(),
            code,
            sprite: None,
            rect: Rect {
                x: 0,
                y: 0,
                w: 1,
                h: 1,
            },
        }
    }

    /// OPEN DEVIATION (capture-pinned entry face): next evidence step is the
    /// rendered oracle manifest.
    #[test]
    fn entry_frame_selects_one_special_submenu_pair_and_the_dark_card_face() {
        // Live caller chain: ScreenGame::paint_side -> paint_side_scene_selected
        // -> shop_shop_frame_for -> paint_placement_layer. The v3 exe entry
        // frame inks 신상품/코스튬/... with 코스튬 lit, and the dark inset
        // `Shop_SetItem_Back.ojs` face behind each of the four outfits.
        let selected = Some(SHOP_SUBMENU_FIRST_CODE + 1);
        assert_eq!(
            shop_shop_frame_for(&placement(0x1420_8012), None, selected),
            Some(0),
            "first submenu cell keeps the inactive special face"
        );
        assert_eq!(
            shop_shop_frame_for(&placement(0x1420_8013), None, selected),
            Some(1),
            "the lit 코스튬 cell shows the selected special face"
        );
        assert_eq!(
            shop_shop_frame_for(&placement(SHOP_SET_CARD_BACK_CODE), None, selected),
            Some(1),
            "set-item card shows the dark inset face"
        );
        assert_eq!(
            shop_shop_frame_for(&placement(SHOP_CATEGORY_FIRST_CODE), None, selected),
            Some(1),
            "special category tab is lit on entry"
        );
        assert_eq!(
            shop_shop_frame_for(&placement(SHOP_CATEGORY_FIRST_CODE + 1), None, selected),
            Some(0),
            "fashion category tab stays unlit"
        );
    }
}

#[cfg(test)]
mod static_planet_emblem_tests {
    use super::*;

    /// CONFIRMED: all five emblem rect centers resolve planet_hit. Evidence: ev_2b4c079acb16f7951c5cb89a342d7b2caa3ce33bfce6c8b9c8ad0a3ef16f473b; live chain: window.rs::route_mouse_edge -> InputSnapshot -> ScreenGame::ingest_snapshot -> click_dispatch -> planet_hit.
    #[test]
    fn planet_board_carries_five_emblem_hit_rects() {
        // Live chain: window.rs::route_mouse_edge -> InputSnapshot ->
        // ScreenGame::ingest_snapshot -> click_dispatch ->
        // planet_pointer_down/up -> planet_hit (this production fn).
        // Exe pins five emblem buttons (HARD/NORMAL/EASY/FREE/DRUM)
        // in State_Planet.bnd rects 1..5 (docs/parity/planet.md).
        let centers = [
            (
                PLANET_HARD_RECT.x + PLANET_HARD_RECT.w as i32 / 2,
                PLANET_HARD_RECT.y + PLANET_HARD_RECT.h as i32 / 2,
            ),
            (
                PLANET_NORMAL_RECT.x + PLANET_NORMAL_RECT.w as i32 / 2,
                PLANET_NORMAL_RECT.y + PLANET_NORMAL_RECT.h as i32 / 2,
            ),
            (
                PLANET_EASY_RECT.x + PLANET_EASY_RECT.w as i32 / 2,
                PLANET_EASY_RECT.y + PLANET_EASY_RECT.h as i32 / 2,
            ),
            (
                PLANET_FREE_RECT.x + PLANET_FREE_RECT.w as i32 / 2,
                PLANET_FREE_RECT.y + PLANET_FREE_RECT.h as i32 / 2,
            ),
            (
                PLANET_DRUM_RECT.x + PLANET_DRUM_RECT.w as i32 / 2,
                PLANET_DRUM_RECT.y + PLANET_DRUM_RECT.h as i32 / 2,
            ),
        ];
        let mut hits = 0;
        for (x, y) in centers {
            if planet_hit(x, y).is_some() {
                hits += 1;
            }
        }
        assert_eq!(hits, 5, "five emblem buttons must resolve");
    }
}

#[cfg(test)]
mod static_shop_pin {
    use super::*;

    // Item Shop: eight ITEMNAME/ITEMWON/ITEMGEM cells per page
    // (file 0x9ee90 -> FUN_0049ee90, ev_ffd9cb8f...).
    #[test]
    fn item_shop_row_count_is_eight() {
        assert_eq!(SHOP_ITEM_ROWS, 8);
    }

    #[test]
    fn item_shop_itemname_range_is_eight() {
        assert_eq!(
            SHOP_ITEMNAME_FIRST_CODE + SHOP_ITEM_ROWS as u32 - 1,
            0x1440_0033
        );
    }

    #[test]
    fn item_shop_itemwon_range_is_eight() {
        assert_eq!(
            SHOP_ITEMWON_FIRST_CODE + SHOP_ITEM_ROWS as u32 - 1,
            0x1440_005B
        );
    }

    #[test]
    fn item_shop_itemgem_range_is_eight() {
        assert_eq!(
            SHOP_ITEMGEM_FIRST_CODE + SHOP_ITEM_ROWS as u32 - 1,
            0x1440_0063
        );
    }

    // Featured-card captions ADD four cards (file 0x9e8d0 -> FUN_0049e8d0).
    #[test]
    fn item_shop_featured_card_count_is_four() {
        assert_eq!(SHOP_SET_CARD_PARENT_IDS.len(), 4);
        assert_eq!(SHOP_EXTMENU_SIDE_CODES.len(), 4);
    }

    #[test]
    fn item_shop_bag_cells_is_ten() {
        assert_eq!(SHOP_BAG_CELLS, 10);
    }

    #[test]
    fn item_shop_cart_rows_is_five() {
        assert_eq!(SHOP_CART_ROWS, 5);
    }

    // `SETITEM_EX1..4` are four codes in the 0x1401d088 run; the exe
    // derives the card slot as `code - 0x1401d088` (file 0x9b423 ->
    // VA 0x49b423, ev_1e5e95a7...) and the live entry face carries one
    // control per card, so every slot of the run answers a press.
    #[test]
    fn item_shop_setitem_cards_map_all_four_staged_slots_and_no_other() {
        assert_eq!(SHOP_SETITEM_CARDS, 4);
        assert_eq!(
            (0..4_u32)
                .map(|slot| shop_setitem_card_slot(SHOP_SETITEM_CARD_FIRST_CODE + slot))
                .collect::<Vec<_>>(),
            vec![
                Some(ShopAction::SetItemCard(0)),
                Some(ShopAction::SetItemCard(1)),
                Some(ShopAction::SetItemCard(2)),
                Some(ShopAction::SetItemCard(3)),
            ],
            "the run adds every card slot the live state built"
        );
        assert_eq!(
            shop_setitem_card_slot(SHOP_SETITEM_CARD_FIRST_CODE - 1),
            None,
            "a code below the run is no card"
        );
        assert_eq!(
            shop_setitem_card_slot(SHOP_SETITEM_CARD_FIRST_CODE + 4),
            None,
            "a code past the run is no card"
        );
    }

    #[test]
    fn item_shop_category_buttons_is_five() {
        assert_eq!(SHOP_CATEGORY_BUTTONS, 5);
    }

    // Music Shop (file 0x98bc0 -> FUN_00498bc0).
    #[test]
    fn music_shop_song_rows_is_five() {
        assert_eq!(MSHOP_SONG_ROWS, 5);
    }

    #[test]
    fn music_shop_owned_rows_is_twelve() {
        assert_eq!(MSHOP_OWNED_ROWS, 12);
    }

    #[test]
    fn music_shop_cart_rows_is_five() {
        assert_eq!(MSHOP_CART_ROWS, 5);
    }

    #[test]
    fn music_shop_pager_songs_per_page_is_twelve() {
        assert_eq!(MSHOP_PAGER_SONGS_PER_PAGE, 12);
    }

    #[test]
    fn music_shop_top100_range_is_eight() {
        assert_eq!(MSHOP_TOP100_LAST_CODE - MSHOP_TOP100_CODE + 1, 8);
    }
}
