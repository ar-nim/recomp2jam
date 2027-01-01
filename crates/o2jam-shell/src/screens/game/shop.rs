//! Item-shop goods, pages, and the checked cart behind the shop
//! side screen (#139 cluster 3).

use super::super::sheet_controls::shopping_bag_add::{ShopAddSheet, ShopAddSheetButton};
use super::super::side::{
    exe_new_arrivals_goods, lanking_page_window, shop_checkout_decision, shop_goods,
    shop_next_planet_index, shop_page_count, shop_try_on_decision, CartCurrency, CartRecord,
    CartTotals, CheckoutDecision, CheckoutGate, CheckoutMode, CheckoutNotice, ItemPurchaseKind,
    ShopAction, ShopBagNotice, ShopCartEntry, ShopChromeNotice, ShopGender, ShopGood,
    ShopMessengerNotice, ShopMessengerState, ShopPanel, ShopRefresh, ShopRefreshContext,
    TryOnDecision, TryOnGate, TryOnNotice, WalletState, SHOP_BAG_CELLS, SHOP_CART_ROWS,
    SHOP_CATEGORY_BUTTONS, SHOP_CATEGORY_FIRST_CODE, SHOP_EXTMENU_BUTTONS, SHOP_ITEM_ROWS,
    SHOP_KIND0_CART_LIMIT, SHOP_LEVEL_CAPTION_PREFIX, SHOP_LUCKYBAG_CATEGORY_CODE,
    SHOP_LUCKYBAG_GENDER_BYTE, SHOP_LUCKYBAG_PLANET_INDEX, SHOP_LUCKYBAG_SUBMENU_CODE,
    SHOP_PLANET_FIRST_INDEX, SHOP_PLANET_GRID_CELLS, SHOP_PLANET_LAST_INDEX,
    SHOP_PLANET_LAYOUT_FLAGS, SHOP_ROWS_PER_SCROLL_VALUE, SHOP_SCROLL_AUTHORED_SPAN,
    SHOP_SCROLL_OVERSHOOT_TRAIL, SHOP_SCROLL_RANGE_LEAD, SHOP_SKILLCOUNT_CELLS,
    SHOP_SUBMENU_BUTTONS, SHOP_SUBMENU_FIRST_CODE,
};
use o2jam_net::{CharacterInfo, EQUIPMENT_SLOTS};
use std::collections::HashMap;

use super::ui_effect::ShopGreeting;

/// Item category byte selected by each of the five shop tabs.
/// Exe `DAT_00648530` (VA `0x648530`, file `0x248530`) holds six
/// category words per tab; a category press resets the submenu word to
/// zero, so the first column is the category selected by the tab press
/// (`FUN_00498bc0`, file `0x498bc0`, `ev_1240440e…`). The same table is
/// read by `FUN_0049ead0` (file `0x9ead0`) to rebuild the goods vector.
const SHOP_TAB_CATEGORY_BYTES: [u8; SHOP_CATEGORY_BUTTONS] = [0x1d, 0x13, 0x0b, 0x06, 0x10];

/// Equipped block the ITEMBACK arm restores. The exe takes `0x2190`
/// bytes from global `0x77cd00` and writes them over the local copy at
/// object `+0x65` before repainting (`ev_f3ad15be…`, arm
/// `0x1420006c`): a whole-block revert, never a per-part undo. Only
/// the worn-equipment slice is modeled here — the rest of that block
/// (wallet, inventory) belongs to server-authoritative state and is
/// never minted locally.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EquippedAvatarBlock {
    equipment: [i32; EQUIPMENT_SLOTS],
}

impl EquippedAvatarBlock {
    /// Snapshot the equipped slice when a character stages.
    pub(crate) fn from_character(character: &CharacterInfo) -> Self {
        Self {
            equipment: character.equipment,
        }
    }

    /// Overwrite every equipped slot from the snapshot.
    pub(crate) fn restore_equipment(&self, character: &mut CharacterInfo) {
        character.equipment = self.equipment;
    }
}

/// Item-list scroll state: the exe's continuous row offset
/// (`state+0x78`, an `int`) and the scroll composite's drag words —
/// the thumb value `+0xb8` in track pixels, the range maximum `+0xbc`
/// and the held word `+0xc4`.
///
/// The exe has no page for this list. `FUN_0049ee90` (VA `0x49ee90`,
/// file `0x9ee90`) inks eight consecutive goods from the row offset
/// and clears the cells past the vector end; the two notify arms
/// `FUN_0049c640` (VA `0x49c640`, file `0x9c640`, word `0x13`) and
/// `FUN_0049c840` (VA `0x49c840`, file `0x9c840`, word `0x14`) move
/// that offset by [`SHOP_ROWS_PER_SCROLL_VALUE`] rows per unit of the
/// delta the scroll composite reports. The composite's press pump
/// (`FUN_0050e8d0`, VA `0x50e8d0`) starts a drag on a track press and
/// re-dispatches the cursor, so that press already grabs the value;
/// the motion tick (`FUN_0050e7c0`, VA `0x50e7c0`) reports every
/// later delta.
#[derive(Default)]
struct GoodsScroll {
    /// First visible goods row. Signed: the forward arm can leave it
    /// below zero on a short vector, and the exe then inks no row (it
    /// compares the offset as unsigned, past the vector end).
    row_offset: i32,
    /// Thumb value in track pixels (composite `+0xb8`).
    value: i32,
    /// Held word (composite `+0xc4`): a track or thumb press arms the
    /// drag; motion without the held word changes nothing.
    held: bool,
    /// The composite's value maximum `+0xbc`, staged on every catalog
    /// landing (`FUN_0050f030`, VA `0x50f030`). The setters clamp the
    /// value to `0..maximum - +0xc0`.
    maximum: i32,
    /// The staged thumb and track widths the composite's step double
    /// `+0xc8` derives from; zero until the shop side mounts and
    /// threads them ([`ShopScrollSpans`]).
    spans: ShopScrollSpans,
}

/// The item-list scroll's two staged face widths along the bar's
/// travel axis: the composite reads the thumb rect (`+0x98..+0xa0`)
/// and the track rect (`+0xa8..+0xb0`) and keeps their difference as
/// one number of track pixels. `FUN_0050f030` (VA `0x50f030`, file
/// `0x10f030`, `ev_c02fad46…`) takes the thumb word for the
/// `O2_SBS_HORZ` style (`+0x64 == 2`) as `+0xa0 - +0x98` and the track
/// word as `+0xb0 - +0xa8`; the `O2_SBS_VERT` style reads the y pair
/// instead. The shipped `.bnd` stages the thumb (`SITEMBAR`,
/// `0x1420004A`) 63 px wide inside the 509 px track (`SITEMRANGE`,
/// `0x1420004B`), so the travel is 446 px.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct ShopScrollSpans {
    /// Track face width in canvas pixels (`+0xb0 - +0xa8`).
    pub(crate) track: i32,
    /// Thumb face width in canvas pixels (`+0xa0 - +0x98`).
    pub(crate) thumb: i32,
}

impl ShopScrollSpans {
    /// The composite's step double `+0xc8`: the staged thumb travel
    /// `track - thumb` spread over the value range
    /// `0..=+0xbc - +0xc0`, i.e. **track pixels per value unit**. The
    /// range setter stores zero when the authored span `+0xc0` is not
    /// below the maximum `+0xbc` (an unsigned compare), so a list short
    /// enough to be covered by the span has no step at all.
    pub(crate) fn pixels_per_unit(self, value_max: i32) -> f64 {
        let range = value_max.saturating_sub(SHOP_SCROLL_AUTHORED_SPAN);
        if range <= 0 {
            return 0.0;
        }
        let travel = self.track.saturating_sub(self.thumb);
        f64::from(travel) / f64::from(range)
    }

    /// Value units one arrow press moves. The pump's arrow branches
    /// call the step wrapper `FUN_0050ebf0` (VA `0x50ebf0`, file
    /// `0x10ebf0`, `ev_548e35f…`) with `±1`, and that wrapper multiplies
    /// the argument by the step double `+0xc8` before the relative
    /// setter `FUN_0050ec20` (VA `0x50ec20`, file `0x10ec20`,
    /// `ev_7d2f10b…`) **divides it by the same double** and truncates
    /// (`FUN_005f7260`, VA `0x5f7260`). The quotient therefore cancels:
    /// one press moves exactly one value unit while the staged double is
    /// non-zero, whatever the two face widths are. A zero double makes
    /// the setter divide zero by zero; the truncated conversion lands on
    /// no movement once the value's clamps run, so the press is inert.
    pub(crate) fn arrow_units(self, value_max: i32) -> i32 {
        i32::from(self.pixels_per_unit(value_max) != 0.0)
    }
}

impl GoodsScroll {
    /// First visible goods row (`+0x78`).
    fn row_offset(&self) -> i32 {
        self.row_offset
    }

    /// Thumb value in track pixels (`+0xb8`).
    fn value(&self) -> i32 {
        self.value
    }

    /// Value->thumb write (`FUN_0050ee50`): thumb offset in track
    /// pixels = trunc(value * step double `+0xc8`), i.e. value in the
    /// value domain spread over the staged travel.
    pub(crate) fn thumb_offset_px(&self) -> i32 {
        let ppu = self.spans.pixels_per_unit(self.maximum);
        (self.value as f64 * ppu).trunc() as i32
    }

    /// Whether a strip press holds the drag (`+0xc4`).
    fn held(&self) -> bool {
        self.held
    }

    /// The staged face widths the step double derives from.
    fn spans(&self) -> ShopScrollSpans {
        self.spans
    }

    /// Thread the staged face widths the step double derives from.
    fn stage_spans(&mut self, spans: ShopScrollSpans) {
        self.spans = spans;
    }

    /// Press on the scroll strip. The pump's track branch sets the
    /// held word, then forwards the cursor to its children as
    /// `(x + 1, y)`; the composite is one of those children, so its
    /// own motion tick runs once with the held word already set and
    /// grabs the value to the forwarded track pixel. A press that only
    /// reaches the thumb face forwards nothing and moves nothing.
    ///
    /// `forwarded` is the track-relative pixel of `(x + 1, y)`, or
    /// `None` when the press is not on the track or the forwarded
    /// point falls off it (the tick's own reject).
    fn arm(&mut self, forwarded: Option<i32>, rows: usize) {
        // Exe `FUN_0050e8d0` case 1 (VA `0x50e8d0`, file `0x10e8d0`):
        // the track branch sets the held word `+0xc4`, captures the
        // control, and forwards `(x + 1, y)` to `FUN_00548940`
        // (VA `0x548940`), which walks the manager's controls and calls
        // the composite's tick `FUN_0050e7c0` (VA `0x50e7c0`). The tick
        // takes the forwarded cursor and calls the absolute setter
        // `FUN_0050ed00` (VA `0x50ed00`), which divides the track pixel
        // by the step double `+0xc8` and truncates to value units.
        // Evidence `ev_e0a5454f99997e520ad7621ef4e8e9898b14f918e0f6175648b57b6cf7bfc991`
        // (`FUN_0050f030`, `FUN_0050ee50`, `FUN_0050e8d0`, `FUN_0050e7c0`),
        // `ev_c167fbf01d2b11e0cc4db37c0b1ac1e1bc1a9f0a8c09b93c5107333f9064d3e0`
        // (`FUN_0050ed00`, `FUN_0050ee50`), `ev_74504586c6df61c0289b0ab1f3f66e58c2c9d2d6a545297667475fac8f4f6c46`
        // (setter assembly), `ev_218b86e80af4f3f3b142cb86f3ea773561896bd781da8092098b440a3ce49529`
        // (truncation helper).
        // The thumb-only branch forwards nothing and leaves the value.
        self.held = true;
        if let Some(track_pixel) = forwarded {
            self.set_from_track_pixel(track_pixel, rows);
        }
    }

    /// Release: the pump clears the held word. No value change and no
    /// notify belong to that branch.
    fn release(&mut self) {
        self.held = false;
    }

    /// Cursor motion inside the track while the drag is held: the
    /// value takes the cursor's track-relative pixel, which the setter
    /// clamps and reports as a delta.
    fn drag_to(&mut self, track_pixel: i32, rows: usize) {
        if !self.held {
            return;
        }
        self.set_from_track_pixel(track_pixel, rows);
    }

    /// Absolute cursor setter: divide the track pixel by the step
    /// double `+0xc8` and truncate (x86 `FUN_005f7260`, CVTTSD2SI), then
    /// clamp through [`Self::set_value`]. A zero double turns the
    /// division into x86's invalid-conversion sentinel (`INT_MIN`), so
    /// the clamp lands on the range end just as the machine code does.
    fn set_from_track_pixel(&mut self, track_pixel: i32, rows: usize) {
        let ppu = self.spans.pixels_per_unit(self.maximum);
        let value = if ppu > 0.0 {
            (f64::from(track_pixel) / ppu).trunc() as i32
        } else {
            i32::MIN
        };
        self.set_value(value, rows);
    }

    /// One arrow press: the value takes one derived step unit and the
    /// same setter chain reports the delta.
    fn step(&mut self, direction: i32, rows: usize) {
        let units = self.spans.arrow_units(self.maximum);
        let stepped = self.value.saturating_add(direction.saturating_mul(units));
        self.set_value(stepped, rows);
    }

    /// A catalog landing resets both words and re-stages the range:
    /// the rebuild zeroes the row offset before it repaints, its tail
    /// stages `+0xbc = count/2 + 1 + column` (`FUN_0050f030`) and then
    /// stores the value through the clamped setter, which lands on
    /// zero because the offset already is (`FUN_0049ead0`, file
    /// `0x9ead0`).
    fn stage(&mut self, rows: usize, column: i32) {
        self.row_offset = 0;
        self.value = 0;
        self.maximum = Self::value_max(rows, column);
    }

    /// Absolute set (`FUN_0050ed00`, VA `0x50ed00`, and
    /// `FUN_0050edb0`): store the value under the composite's two
    /// clamps and notify the parent with the change. A zero change
    /// posts nothing — `FUN_0050ee50` takes the forward word only for
    /// a positive delta and the backward word only for a negative one.
    ///
    /// The clamps, in the exe's order: a value whose sum with the
    /// authored span passes `+0xbc` stores `+0xbc - +0xc0`, and a
    /// negative store becomes zero. A short list therefore reaches
    /// zero and does not scroll at all (`count/2 + 1` below the span of
    /// [`SHOP_SCROLL_AUTHORED_SPAN`]).
    fn set_value(&mut self, value: i32, rows: usize) {
        let mut settled = value;
        if self.maximum < settled.saturating_add(SHOP_SCROLL_AUTHORED_SPAN) {
            settled = self.maximum.saturating_sub(SHOP_SCROLL_AUTHORED_SPAN);
        }
        if settled < 0 {
            settled = 0;
        }
        let delta = settled - self.value;
        self.value = settled;
        self.spend(delta, rows);
    }

    /// The composite's value maximum `+0xbc`. The shop stages it on
    /// every catalog landing as `count/2 + 1 + column` (`FUN_0049ead0`
    /// tail calls `FUN_0050f030`, VA `0x50f030`); the column word
    /// `+0x16c` is the EXTMENU_ON face's state (`FUN_00499760` case
    /// `0x14200099` toggles it, `1` while the filter column is shown).
    fn value_max(rows: usize, column: i32) -> i32 {
        let half = i32::try_from(rows / 2).unwrap_or(i32::MAX);
        half.saturating_add(SHOP_SCROLL_RANGE_LEAD)
            .saturating_add(column)
    }

    /// The shop's two scroll notify arms. A non-zero delta moves the row
    /// offset by `2 * delta`; the arm the notify word selects then
    /// clamps it. Word `0x13` (positive delta) resets an offset past the
    /// goods count to `count/2 - 7`; word `0x14` (negative delta) clamps
    /// at zero and has no other reset.
    fn spend(&mut self, delta: i32, rows: usize) {
        if delta == 0 {
            return;
        }
        self.row_offset = self
            .row_offset
            .saturating_add(delta.saturating_mul(SHOP_ROWS_PER_SCROLL_VALUE));
        if delta < 0 {
            self.row_offset = self.row_offset.max(0);
            return;
        }
        let rows = i32::try_from(rows).unwrap_or(i32::MAX);
        if self.row_offset > rows {
            self.row_offset = rows / 2 - SHOP_SCROLL_OVERSHOOT_TRAIL;
        }
    }
}

/// Item-shop goods, pages, and the checked cart behind the shop
/// side screen (#139 cluster 3: the Data Clump of all four
/// `shop_*` fields). Pure board state — no side dispatch, paint,
/// or wire queue — so the board reads without touching the
/// `ScreenGame` God class. `ScreenGame` keeps thin delegates under
/// the same names, so the click seam and the snapshot surface never
/// change. The cart commit reports itself to the caller (cluster 1):
/// `apply_action` opens no wire queue; the caller mounts the local web
/// purchase surface instead (#397).
#[derive(Default)]
pub(crate) struct ShopState {
    /// Lower-left panel face (`MY BAG` on entry, `SHOPPING BAG`
    /// after a row pick; audit D4).
    pub(crate) panel: ShopPanel,
    /// Item-shop goods on the active tab (owned copies; see
    /// [`Self::set_catalog`] and [`Self::stage_exe_catalog`]).
    pub(crate) shop_goods: Vec<ShopGood>,
    /// Unfiltered catalog a tab press filters from. The exe keeps the
    /// item buckets in the state object and rebuilds the eight goods
    /// from the pressed category (`FUN_0049ead0`, file `0x9ead0`).
    catalog_goods: Vec<ShopGood>,
    /// Parsed category byte per item id (`item_type & 0xff`, the
    /// parsed form of the exe goods entry `+4`).
    item_categories: HashMap<u32, u8>,
    /// True after the state-3 new-arrivals landing, whose four
    /// featured goods mount the set-item card face instead of the
    /// eight raw `ITEMNAME` rows (ticket #877).
    entry_catalog: bool,
    /// Item-list scroll: the exe's continuous row offset (`state+0x78`)
    /// plus the composite words that move it ([`GoodsScroll`]). The
    /// goods list is a window over this offset, never a page index.
    goods_scroll: GoodsScroll,
    /// Checked cart records in append order: the item id plus the
    /// currency byte its add call chose. A repeated ordinary pick
    /// pushes another record; it never removes or merges
    /// (`FUN_0x53dff0`, ev_de12588e…).
    pub(crate) shop_cart: Vec<ShopCartEntry>,
    /// Component ids of the kind-2 sets in `shop_cart`. The exe
    /// reads these from its 0x118 set records; no file→set map is
    /// pinned for our catalog, so callers stage them explicitly.
    cart_set_components: HashMap<u32, Vec<u32>>,
    /// Previewed catalog item id (`ITEMPRE` try-on, ticket #196):
    /// paints in the avatar pane without touching the equipped set
    /// or queueing wire. `None` shows the equipped avatar.
    pub(crate) shop_try_on: Option<u32>,
    /// Cart-list page (five rows per page, the staged `CART_EX`
    /// slots).
    pub(crate) shop_cart_page: usize,
    /// Planet index `0x17` (1..=12). Our board opens on planet 1;
    /// the exe's entry word is unpinned.
    planet_index: u8,
    /// Number of staged nonzero cells in the exe's 12×3 grid.
    planet_grid_nonzero: usize,
    /// Whether the figure-read helper arms `FUN_0042f870`.
    planet_caption_armed: bool,
    /// Caption setter argument from the last planet turn.
    planet_caption_arg: Option<u8>,
    /// Cells hidden by the last planet turn's first grid pass.
    planet_hidden_cells: usize,
    /// `FUN_00411e60` calls on the last turn (two: `+0x8d2/+0x8d3`).
    planet_reseeds: u32,
    /// Three layout words reset after the seeds (`+0x8d4..6`).
    planet_layout_flags: [u8; 3],
    /// Refresher call made by the last planet press.
    last_planet_refresh: Option<ShopRefresh>,
    /// Gender byte `+0x60` (seeded at entry, then written by the
    /// GIRL/BOY arms).
    gender: Option<ShopGender>,
    /// Raw gender byte `+0x60` mirror (default 0 before entry).
    gender_byte_60: u8,
    /// Avatar item table behind the entry new-arrivals list, kept so
    /// `enter_side` / GIRL-BOY presses re-filter with `+0x60` like `0x49e2d0`.
    entry_table: Option<o2jam_file::AvatarItemTable>,
    /// Which context refresher the object state selects.
    refresh_context: ShopRefreshContext,
    /// The exe's "lucky" word (1 at planet 12), staged by the
    /// planet arm; passed to every context refresher.
    lucky_view: bool,
    /// Last refresher call from a gender press (test affordance).
    last_gender_refresh: Option<ShopRefresh>,
    /// Selected category tab (`None` on entry). The FASHION press
    /// frame `d4074ce7…` moves the highlight and emits no wire frame;
    /// the earlier "highlight only" reading omitted the exe's local
    /// goods rebuild (`FUN_00498bc0`, file `0x498bc0`), which now
    /// filters [`Self::catalog_goods`] (ticket #1181).
    pub(crate) shop_category: Option<usize>,
    /// Ext-menu theme tab `state+0x5C` (0-based over the twelve
    /// `0x1420109B..A6` tabs). `None` until a theme tab answers; the
    /// `0xC` new-arrivals word has no staged control here.
    theme: Option<usize>,
    /// Previewed item id (`ITEMPRE` pick, `ITEMBACK` clears; `None`
    /// until picked). Ids stay stable across pages (unlike slots).
    pub(crate) preview: Option<u32>,
    /// Try-on gate words staged per item id (`+4`/`+6` of the exe
    /// record). The file→record join is not pinned, so an ungated
    /// good never stages a figure.
    try_on_gates: HashMap<u32, TryOnGate>,
    /// Active worn slot (exe global `0x77cd28`) and its occupancy
    /// word (object `+0x8ad`); slot 2 bypasses both slot checks.
    active_worn_slot: Option<u8>,
    occupied_worn_slot: bool,
    /// Last notice the ITEMPRE gate posted (`None` on a clean try-on
    /// or ITEMBACK). The notice sheet that mounts these bytes stays
    /// OPEN.
    last_try_on_notice: Option<TryOnNotice>,
    /// Staged BUYITEM/GIFTITEM gate inputs and the resulting mode
    /// word (`+0x969`) plus notice. The 5015 send itself belongs to
    /// the outbox, not this board state.
    checkout_gate: CheckoutGate,
    payment_mode: Option<CheckoutMode>,
    checkout_notice: Option<CheckoutNotice>,
    /// Owned-panel page (ten `MYBAGITEM` icons per page, the staged
    /// `BAGLEFT`/`BAGRIGHT` pager).
    pub(crate) bag_page: usize,
    /// Exe's selected row word `DAT_0077ccc0` (global owned index,
    /// `None` is the exe's cleared `-1`).
    bag_selection: Option<usize>,
    /// Notice posted by the last bag-cell press.
    bag_notice: Option<ShopBagNotice>,
    /// Ext-menu state `0x5b` (true: filters shown).
    ext_menu_open: bool,
    /// Gate word `0x5f`. The exe writer is unpinned; a staged
    /// EXTMENU control is our ready seam.
    ext_menu_ready: bool,
    /// Accepted toggle count (gate-closed presses do not toggle).
    ext_menu_toggles: u32,
    /// `FUN_00411e60` calls on ext-menu toggles (one per press).
    ext_menu_reseeds: u32,
    /// Word `0x5d`, cleared on every open.
    ext_menu_secondary_word: u8,
    /// Notice posted by ITEMVACATE or CONFERENCE.
    chrome_notice: Option<ShopChromeNotice>,
    /// The mounted cart-add sheet: the item word its type-`0x11` notice
    /// carried. `None` while nothing mounts. The exe keeps the notice
    /// queued and mounts once per distinct queued code (pump compare at
    /// VA `0x4766a2`), which is the same "one sheet per notice" rule
    /// this field models.
    add_sheet: Option<ShopAddSheet>,
    /// Messenger branch selected by the staged read of global `0x7684d8`.
    messenger_state: ShopMessengerState,
    /// Notice posted by the last MESSENGER press.
    messenger_notice: Option<ShopMessengerNotice>,
    /// Submenu control forced by LUCKYBAG (`0x14208015`).
    selected_submenu: Option<u32>,
    /// Object **byte `+0x58`** (the category byte) written by LUCKYBAG
    /// at VA `0x4999bb`; it is not the GIRL/BOY gender byte `+0x60`.
    /// The field name keeps the older decompiler dword-index reading.
    lucky_gender_byte: Option<u8>,
    /// Object flag `+0x8d5` set by SHOPMASTER.
    shopmaster_flag: bool,
    /// The greeting voice the next SHOPMASTER press cues. The exe keeps
    /// this counter in global `DAT_0067e018` (shipped value `4`), so it
    /// lives as long as the process does — outside any one shop visit.
    /// Evidence
    /// `ev_b236b6fb27b6987b6621cf0a97a232115de11ddc0f7446331dec113f5f370044`.
    shopmaster_greeting: ShopGreeting,
    /// Level and nickname read from the live character record
    /// (exe globals `0x77cd20` / `0x77cd05`).
    player_identity: Option<(i32, String)>,
    /// Counts inked into the ten SKILLCOUNT cells. The exe's content
    /// writer is OPEN, so nothing is inferred from an unstaged slot.
    skill_counts: [Option<u32>; SHOP_SKILLCOUNT_CELLS],
    /// Caption for the staged `NOTICE_TEXT` cell. No 7.55 writer is
    /// pinned, so callers stage it explicitly; `None` inks nothing.
    notice_text: Option<String>,
    /// Staged confirmation-pair result for the vacate ladder.
    vacate_confirmed: bool,
    /// Staged item code for the vacate ladder (`0x23`/`0x24` branch).
    vacate_item_code: u32,
    /// Staged item word inked into the type-2 vacate string.
    vacate_item_word: u32,
    /// Staged category bytes for owned items (`+4` of the exe entry).
    bag_item_categories: HashMap<u32, u8>,
    /// Staged worn-slot occupancy for owned items.
    bag_item_worn: HashMap<u32, bool>,
    /// Staged special-item pair that refuses a selection.
    bag_item_locked: HashMap<u32, bool>,
}

impl ShopState {
    /// Stage the item-shop catalog (`Itemdata_Korea.dat` order,
    /// owned copies so the board outlives the parse borrow). Resets
    /// the item page, the preview pick, and the owned-panel page;
    /// the cart keeps its checks.
    pub(crate) fn set_catalog(&mut self, table: &o2jam_file::AvatarItemTable) {
        self.stage_catalog(shop_goods(table), table, false);
    }

    /// Stage the catalog the exe shows on state-3 entry: the
    /// new-arrivals buckets in reverse id order, not raw file order.
    /// Live callers reach this through
    /// `ScreenGame::stage_exe_item_shop_catalog`.
    pub(crate) fn stage_exe_catalog(&mut self, table: &o2jam_file::AvatarItemTable) {
        self.entry_table = Some(table.clone());
        self.stage_catalog(
            exe_new_arrivals_goods(table, self.gender_byte_60),
            table,
            true,
        );
        // The 7.55 entry frame (`~/scratch/paired-shots-v3/states/
        // itemshop-entry/exe.png`) lights the second special-shop
        // submenu (코스튬). The reset helper in `FUN_00498bc0`
        // (`ev_5bee92ef…be`) selects that cell before any press.
        self.selected_submenu = Some(SHOP_SUBMENU_FIRST_CODE + 1);
    }

    /// Re-run the `0x49e2d0(1)` category-28 + gender (`+0x60`) filter when
    /// the entry catalog is active and the gender byte changes.
    fn restage_new_arrivals_for_gender(&mut self) {
        if !self.entry_catalog {
            return;
        }
        let Some(table) = self.entry_table.clone() else {
            return;
        };
        self.stage_catalog(
            exe_new_arrivals_goods(&table, self.gender_byte_60),
            &table,
            true,
        );
        self.selected_submenu = Some(SHOP_SUBMENU_FIRST_CODE + 1);
    }

    /// One catalog landing keeps the full vector for tab filtering,
    /// resets the browse faces, and keeps the cart's checks.
    fn stage_catalog(
        &mut self,
        goods: Vec<ShopGood>,
        table: &o2jam_file::AvatarItemTable,
        entry: bool,
    ) {
        self.item_categories = table
            .rows
            .iter()
            .map(|row| {
                (
                    row.item_id,
                    u8::try_from(row.item_type & 0xff).unwrap_or_default(),
                )
            })
            .collect();
        self.reset_catalog(goods);
        // Exe category tab press (`FUN_00498bc0`) rebuilds via `FUN_0049ead0`
        // from full item buckets, not from the 6-row featured entry list.
        self.catalog_goods = shop_goods(table);
        self.entry_catalog = entry;
    }

    fn reset_catalog(&mut self, goods: Vec<ShopGood>) {
        self.panel = ShopPanel::MyBag;
        self.catalog_goods = goods.clone();
        self.shop_goods = goods;
        self.stage_goods_range();
        self.preview = None;
        self.bag_page = 0;
        self.shop_category = None;
        self.theme = None;
        self.bag_selection = None;
        self.bag_notice = None;
        self.chrome_notice = None;
        self.add_sheet = None;
        self.messenger_notice = None;
    }

    /// The item-list scroll words in one read, for the guards and the
    /// observable-state fold.
    pub(crate) fn scroll_snapshot(&self) -> super::ShopScrollSnapshot {
        super::ShopScrollSnapshot {
            row_offset: self.goods_scroll.row_offset(),
            value: self.goods_scroll.value(),
            held: self.goods_scroll.held(),
            rows: self.shop_goods.len(),
            track_span: self.goods_scroll.spans().track,
            thumb_span: self.goods_scroll.spans().thumb,
        }
    }

    /// Thumb offset in track pixels for the value->thumb write
    /// (`FUN_0050ee50`).
    pub(crate) fn thumb_offset_px(&self) -> i32 {
        self.goods_scroll.thumb_offset_px()
    }

    /// Arm the goods drag on a press on the staged scroll's track or
    /// thumb. A track press forwards its cursor (`(x + 1, y)`) and the
    /// composite's own tick grabs the value to that pixel; a thumb-only
    /// press stores the held word and moves nothing (exe `FUN_0050e8d0`,
    /// case 1).
    pub(crate) fn arm_goods_drag(&mut self, forwarded: Option<i32>) {
        let rows = self.shop_goods.len();
        self.goods_scroll.arm(forwarded, rows);
    }

    /// Re-stage the composite's range maximum `+0xbc` from the live
    /// goods count and the column word `+0x16c`, the way every catalog
    /// landing does (`FUN_0049ead0` tail, `FUN_0050f030`).
    fn stage_goods_range(&mut self) {
        let rows = self.shop_goods.len();
        let column = self.column_word();
        self.goods_scroll.stage(rows, column);
    }

    /// The column word `+0x16c` (dword index `0x5b`): the state of the
    /// `EXTMENU_ON` face (`0x14200099`), `1` while the filter column is
    /// shown. The catalog landing adds it to the range maximum and the
    /// row paint skips two grid cells for it (`FUN_0049ead0`,
    /// `FUN_0049ee90`).
    fn column_word(&self) -> i32 {
        i32::from(self.ext_menu_open)
    }

    /// Thread the staged scroll faces' widths into the board: the
    /// composite's step double `+0xc8` derives from them, so the arrow
    /// press cannot move before the shop side mounts
    /// ([`ShopScrollSpans`]). The exe restages the double at every
    /// catalog landing from rects it already holds, so threading once
    /// per mount is the same input on the same terms.
    pub(crate) fn stage_scroll_spans(&mut self, spans: ShopScrollSpans) {
        self.goods_scroll.stage_spans(spans);
    }

    /// One cursor motion while the drag is held, as the cursor's
    /// track-relative pixel (exe `FUN_0050e7c0`).
    pub(crate) fn drag_goods_to(&mut self, track_pixel: i32) {
        let rows = self.shop_goods.len();
        self.goods_scroll.drag_to(track_pixel, rows);
    }

    /// End the goods drag on the release edge (exe `FUN_0050e8d0`,
    /// case 2). No row moves.
    pub(crate) fn end_goods_drag(&mut self) {
        self.goods_scroll.release();
    }

    /// Cart-list page (five rows per page).
    pub(crate) fn cart_page(&self) -> usize {
        self.shop_cart_page
    }

    /// Refresh the five cart rows by clamping the page index to the
    /// local vector's page count (`FUN_0x4a1580`, file `0xa1580`,
    /// `ev_c15c056e…`).
    fn refresh_cart_rows(&mut self) {
        let pages = self.cart_pages();
        if self.shop_cart_page >= pages {
            self.shop_cart_page = pages.saturating_sub(1);
        }
    }

    /// Erase the cart record one staged row displays and refresh the
    /// strip. Exe `FUN_0053b9b0` (VA `0x53b9b0`, file `0x13b9b0`)
    /// removes the record whose `(u16 @ +0, u32 @ +4)` key matches and
    /// then `FUN_0053c050` (VA `0x53c050`, file `0x13c050`) zeroes and
    /// resums the cash (`+0x14`) and gem (`+0x18`) totals over what is
    /// left. Our totals derive from [`Self::shop_cart`], so the erase
    /// resums them by construction. An empty row carries the cleared
    /// key and evicts nothing, so the press only repaints.
    fn remove_cart_row(&mut self, slot: usize) {
        let index = self
            .shop_cart_page
            .saturating_mul(SHOP_CART_ROWS)
            .saturating_add(slot);
        if index < self.shop_cart.len() {
            self.shop_cart.remove(index);
        }
        self.refresh_cart_rows();
    }

    /// Cart flag (exe object `+0x8cd`): only the SHOPPING BAG face
    /// answers MYCART_LEFT/RIGHT. MYBACK clears it, MYCART_POS sets
    /// it, and a row check enters the face (`ev_f3ad15be…`).
    pub(crate) fn cart_face_open(&self) -> bool {
        self.panel == ShopPanel::ShoppingBag
    }

    /// Current planet index (1..=12).
    pub(crate) fn planet_index(&self) -> u8 {
        self.planet_index.max(SHOP_PLANET_FIRST_INDEX)
    }

    /// Argument the last planet turn passed to `FUN_0042f870`.
    pub(crate) fn planet_caption_arg(&self) -> Option<u8> {
        self.planet_caption_arg
    }

    /// Grid cells hidden by the last planet turn.
    pub(crate) fn planet_hidden_cells(&self) -> usize {
        self.planet_hidden_cells
    }

    /// Reseed count from the last planet turn (two in the exe).
    pub(crate) fn planet_reseeds(&self) -> u32 {
        self.planet_reseeds
    }

    /// Three layout words after the last planet turn.
    pub(crate) fn planet_layout_flags(&self) -> [u8; 3] {
        self.planet_layout_flags
    }

    /// Refresher call made by the last planet press.
    pub(crate) fn planet_refresh(&self) -> Option<ShopRefresh> {
        self.last_planet_refresh
    }

    /// Stage how many 12×3 grid cells currently hold planet art.
    pub(crate) fn stage_planet_grid_nonzero(&mut self, cells: usize) {
        self.planet_grid_nonzero = cells.min(SHOP_PLANET_GRID_CELLS);
    }

    /// Stage whether the caption setter is armed by the figure read.
    pub(crate) fn stage_planet_caption_armed(&mut self, armed: bool) {
        self.planet_caption_armed = armed;
    }

    /// Gender byte `+0x60`: seeded at entry from the character record
    /// and rewritten by the GIRL/BOY arms.
    pub(crate) fn gender(&self) -> Option<ShopGender> {
        self.gender
    }

    /// Shop entry (`FUN_004984d0`): copy the character record's gender
    /// byte into object `+0x60` and let it pick the clickable face. A
    /// fresh visit carries no press, so the last refresher clears too.
    pub(crate) fn enter_side(&mut self, record_gender_byte: u8) {
        self.gender = Some(ShopGender::for_record_gender_byte(record_gender_byte));
        self.gender_byte_60 = record_gender_byte;
        self.restage_new_arrivals_for_gender();
        self.last_gender_refresh = None;
    }

    /// Refresher call made by the last gender press.
    pub(crate) fn gender_refresh(&self) -> Option<ShopRefresh> {
        self.last_gender_refresh
    }

    /// Stage which object context selects the press refresher. The
    /// screen→object-word mapping stays OPEN (frame pair).
    pub(crate) fn stage_refresh_context(&mut self, context: ShopRefreshContext) {
        self.refresh_context = context;
    }

    /// Stage the "lucky" word (planet index 12 sets it).
    pub(crate) fn stage_lucky_view(&mut self, lucky_view: bool) {
        self.lucky_view = lucky_view;
    }

    /// Selected category tab (`None` until a tab press). A press
    /// rebuilds the goods vector; the highlight alone never closes
    /// this behavior (#1181).
    pub(crate) fn category(&self) -> Option<usize> {
        self.shop_category
    }

    /// Rebuild the visible goods from one tab press. The exe writes
    /// state `+0x58`, resets `+0x59`, clears both face flags, and
    /// rebuilds eight goods from the tab's category word. No wire
    /// frame belongs to the arm (`FUN_00498bc0`, file `0x498bc0`).
    fn select_category(&mut self, slot: usize) {
        let Some(category) = SHOP_TAB_CATEGORY_BYTES.get(slot).copied() else {
            return;
        };
        // A fixture with no staged category bytes carries no exe
        // item-bucket join, so a tab cannot filter it. Real 7.55
        // tables always carry category words; the gate keeps legacy
        // zero-byte fixture boards honest instead of blanking them.
        let has_categories = self.catalog_goods.iter().any(|good| {
            self.item_categories
                .get(&good.item_id)
                .is_some_and(|byte| SHOP_TAB_CATEGORY_BYTES.contains(byte))
        });
        if has_categories {
            self.shop_goods = self
                .catalog_goods
                .iter()
                .filter(|good| self.item_categories.get(&good.item_id).copied() == Some(category))
                .cloned()
                .collect();
        }
        self.shop_category = Some(slot);
        self.selected_submenu = None;
        self.panel = ShopPanel::MyBag;
        self.stage_goods_range();
    }

    /// Selected ext-menu theme tab (0..=11), `None` before a press.
    pub(crate) fn theme(&self) -> Option<usize> {
        self.theme
    }

    /// Checked cart item ids in toggle order.
    pub(crate) fn cart(&self) -> Vec<u32> {
        self.shop_cart.iter().map(|entry| entry.item_id).collect()
    }

    /// One catalog good by item id, for the cart strip and the add
    /// sheet's text cells.
    pub(crate) fn good(&self, item_id: u32) -> Option<ShopGood> {
        self.shop_goods
            .iter()
            .find(|good| good.item_id == item_id)
            .cloned()
    }

    /// Stage the exe's try-on gate words for one catalog good.
    pub(crate) fn stage_try_on_gate(&mut self, item_id: u32, category: u8, worn_slot: u8) {
        if self.shop_goods.iter().any(|good| good.item_id == item_id) {
            self.try_on_gates.insert(
                item_id,
                TryOnGate {
                    category,
                    worn_slot,
                },
            );
        }
    }

    /// Stage the occupied-slot word (exe object `+0x8ad`).
    pub(crate) fn stage_occupied_worn_slot(&mut self, occupied: bool) {
        self.occupied_worn_slot = occupied;
    }

    /// Notice posted by the last try-on press, if any.
    pub(crate) fn try_on_notice(&self) -> Option<TryOnNotice> {
        self.last_try_on_notice
    }

    /// Stage the exe's gem-price word for one good. The parsed table
    /// carries no gem word, so only an explicitly staged pin may set
    /// it (#395).
    pub(crate) fn stage_item_gem_price(&mut self, item_id: u32, price: u32) {
        if let Some(good) = self
            .shop_goods
            .iter_mut()
            .find(|good| good.item_id == item_id)
        {
            good.gem_price = Some(price);
        }
    }

    /// Stage the owned-bag capacity used by the BUYITEM ladder.
    pub(crate) fn stage_checkout_bag_capacity(&mut self, slots: usize) {
        self.checkout_gate.bag_slots = Some(slots);
    }

    /// Stage the owned-bag rows already used (`0x77cce4` list count).
    pub(crate) fn stage_checkout_bag_used(&mut self, used: usize) {
        self.checkout_gate.bag_used = used;
    }

    /// Stage the web-busy gate (`FUN_00556680(0)`).
    pub(crate) fn stage_payment_web_busy(&mut self, busy: bool) {
        self.checkout_gate.web_busy = busy;
    }

    /// Mode word written at `+0x969` by the last approved press.
    pub(crate) fn payment_mode(&self) -> Option<CheckoutMode> {
        self.payment_mode
    }

    /// Notice posted by the last checkout press, if any.
    pub(crate) fn checkout_notice(&self) -> Option<CheckoutNotice> {
        self.checkout_notice
    }

    /// Run the exe's validation ladder. Returns `true` only when the
    /// mode word was written and the caller must queue 5015.
    pub(crate) fn approve_checkout(&mut self, mode: CheckoutMode, wallet: &WalletState) -> bool {
        let records = self.cart_records();
        let decision = shop_checkout_decision(&records, wallet, &self.checkout_gate, mode);
        match decision {
            CheckoutDecision::Approved(approved) => {
                self.payment_mode = Some(approved);
                self.checkout_notice = None;
                true
            }
            CheckoutDecision::Notice(notice) => {
                // Exe BUYITEM gem-shortfall arm (`FUN_00499760`, case
                // `0x14200070`, ev_650b7cf9…): posts the `0x648b14`
                // notice, then calls `FUN_0053acd0` which clears the
                // cart record vector and repages. The cash-shortfall
                // arm keeps the cart (it opens the type-2 confirm
                // sheet instead), so only the gem shortfall clears.
                if notice == CheckoutNotice::InsufficientGem {
                    self.shop_cart.clear();
                    self.shop_cart_page = 0;
                }
                self.checkout_notice = Some(notice);
                false
            }
            CheckoutDecision::Silent | CheckoutDecision::Unpinned => {
                self.checkout_notice = None;
                false
            }
        }
    }

    /// Local cart-vector totals by currency (saturating; unknown ids
    /// drop out like the cart rows do). Each record sums the word its
    /// own currency byte selects (`FUN_0053c050`).
    fn cart_totals(&self) -> CartTotals {
        let records = self.cart_records();
        CartTotals::from_records(&records)
    }

    /// Every checked record resolved against the staged goods, in
    /// toggle order; records whose id left the catalog drop out.
    fn cart_records(&self) -> Vec<CartRecord> {
        self.shop_cart
            .iter()
            .filter_map(|entry| {
                self.catalog_goods
                    .iter()
                    .find(|good| good.item_id == entry.item_id)
                    .map(|good| CartRecord::from_good_in(good, entry.currency))
            })
            .collect()
    }

    /// Summed won prices over the checked cart.
    pub(crate) fn cart_total(&self) -> u32 {
        self.cart_totals().won
    }

    /// Summed gem prices over the checked cart.
    pub(crate) fn cart_gem_total(&self) -> u32 {
        self.cart_totals().gem
    }

    /// Previewed catalog item id (`None`: equipped avatar shows).
    pub(crate) fn try_on(&self) -> Option<u32> {
        self.shop_try_on
    }

    /// Preview the visible row's good (`ITEMPRE` try-on): applies the
    /// pinned category/slot/occupancy gate, stages the id only when
    /// the exe would repaint, and records a notice otherwise. Never
    /// touches the cart or the wire.
    pub(crate) fn preview_slot(&mut self, slot: usize) -> bool {
        let Some(good) = self.visible_goods().get(slot).cloned() else {
            return false;
        };
        let gate = self.try_on_gates.get(&good.item_id).copied();
        match shop_try_on_decision(gate, self.active_worn_slot, self.occupied_worn_slot) {
            TryOnDecision::Stage => {
                self.shop_try_on = Some(good.item_id);
                if let Some(gate) = gate {
                    self.active_worn_slot = Some(gate.worn_slot);
                }
                self.last_try_on_notice = None;
                true
            }
            TryOnDecision::SkippedCategory => {
                self.last_try_on_notice = None;
                false
            }
            TryOnDecision::Notice(notice) => {
                self.last_try_on_notice = Some(notice);
                false
            }
        }
    }

    /// Revert the preview to the equipped avatar (`ITEMBACK`).
    pub(crate) fn clear_try_on(&mut self) {
        self.shop_try_on = None;
        self.last_try_on_notice = None;
    }

    /// Check one catalog good into the cart (id must exist; the
    /// click seam feeds the same cart — this stages restores). The
    /// record's currency is the catalog class's default.
    pub(crate) fn cart_push(&mut self, item_id: u32) {
        if let Some(good) = self.good(item_id) {
            if !self.shop_cart.iter().any(|entry| entry.item_id == item_id) {
                let (currency, _, _) = good.cart_record_words();
                self.shop_cart.push(ShopCartEntry::new(item_id, currency));
            }
        }
    }

    /// Previewed good, if the picked id still catalogs (`None`
    /// until an `ITEMPRE` pick lands, or after `ITEMBACK`).
    pub(crate) fn preview_good(&self) -> Option<ShopGood> {
        let picked = self.preview?;
        self.shop_goods
            .iter()
            .find(|good| good.item_id == picked)
            .cloned()
    }

    /// Pick one visible row for preview (`ITEMPRE` slot on the
    /// current page; unknown slots keep the old pick).
    pub(crate) fn select_preview(&mut self, slot: usize) {
        if let Some(good) = self.visible_goods().get(slot).cloned() {
            self.preview = Some(good.item_id);
        }
    }

    /// Clear the preview pick (`ITEMBACK`).
    pub(crate) fn clear_preview(&mut self) {
        self.preview = None;
    }

    /// Whether the 12 ext-menu filters are currently shown.
    pub(crate) fn ext_menu_open(&self) -> bool {
        self.ext_menu_open
    }

    /// Accepted ext-menu toggle count.
    pub(crate) fn ext_menu_toggles(&self) -> u32 {
        self.ext_menu_toggles
    }

    /// Reseeds made by ext-menu toggles.
    pub(crate) fn ext_menu_reseeds(&self) -> u32 {
        self.ext_menu_reseeds
    }

    /// Word `0x5d` after the last toggle.
    pub(crate) fn ext_menu_secondary_word(&self) -> u8 {
        self.ext_menu_secondary_word
    }

    /// Stage the gate word `0x5f` that allows an ext-menu toggle.
    pub(crate) fn stage_ext_menu_ready(&mut self, ready: bool) {
        self.ext_menu_ready = ready;
    }

    /// Notice posted by the last ITEMVACATE/CONFERENCE press.
    pub(crate) fn chrome_notice(&self) -> Option<ShopChromeNotice> {
        self.chrome_notice
    }

    /// Stage the branch read from messenger global `0x7684d8`.
    pub(crate) fn stage_messenger_state(&mut self, state: ShopMessengerState) {
        self.messenger_state = state;
        self.messenger_notice = None;
    }

    /// Notice posted by the last MESSENGER press.
    pub(crate) fn messenger_notice(&self) -> Option<ShopMessengerNotice> {
        self.messenger_notice
    }

    /// Submenu control forced by the last LUCKYBAG press.
    pub(crate) fn selected_submenu(&self) -> Option<u32> {
        self.selected_submenu
    }

    /// Whether the live new-arrivals face staged the set-item cards.
    pub(crate) fn is_entry_catalog(&self) -> bool {
        self.entry_catalog
    }

    /// Object byte `+0x58` written by LUCKYBAG.
    pub(crate) fn lucky_gender_byte(&self) -> Option<u8> {
        self.lucky_gender_byte
    }

    /// Object flag `+0x8d5` staged by SHOPMASTER.
    pub(crate) fn shopmaster_flag(&self) -> bool {
        self.shopmaster_flag
    }

    /// The greeting voice this press cues, advancing the cycle. The exe
    /// arm `0x14600053` in `FUN_00498bc0` (file `0x98bc0`) cues
    /// `0x551870(DAT_0067e018 + 0x28, 0)` first and only then increments
    /// the global (wrapping it to `4` once it passes `6`), so the cue
    /// carries the pre-increment index. Evidence
    /// `ev_b236b6fb27b6987b6621cf0a97a232115de11ddc0f7446331dec113f5f370044`.
    pub(crate) fn take_shopmaster_greeting(&mut self) -> ShopGreeting {
        let greeting = self.shopmaster_greeting;
        self.shopmaster_greeting = greeting.next();
        greeting
    }

    /// Stage the level and nickname the exe reads from globals.
    pub(crate) fn stage_player_identity(&mut self, level: i32, nickname: &str) {
        self.player_identity = Some((level, nickname.to_owned()));
    }

    /// ` Lv.%d:%s` caption for the staged player identity.
    pub(crate) fn identity_caption(&self) -> Option<String> {
        self.player_identity
            .as_ref()
            .map(|(level, nickname)| format!("{SHOP_LEVEL_CAPTION_PREFIX}{level}:{nickname}"))
    }

    /// Stage one SKILLCOUNT cell (content source stays OPEN).
    pub(crate) fn stage_skill_count(&mut self, slot: usize, count: u32) {
        if let Some(cell) = self.skill_counts.get_mut(slot) {
            *cell = Some(count);
        }
    }

    /// Counts inked by the staged SKILLCOUNT cells.
    pub(crate) fn skill_counts(&self) -> &[Option<u32>; SHOP_SKILLCOUNT_CELLS] {
        &self.skill_counts
    }

    /// Stage the notice caption for the top-strip TEXT cell.
    pub(crate) fn stage_notice_text(&mut self, text: &str) {
        self.notice_text = Some(text.to_owned());
    }

    /// Staged notice caption (`None` until a caller supplies one).
    pub(crate) fn notice_text(&self) -> Option<&str> {
        self.notice_text.as_deref()
    }

    /// Stage the confirmation-pair result for the vacate ladder.
    pub(crate) fn stage_vacate_confirmed(&mut self, confirmed: bool) {
        self.vacate_confirmed = confirmed;
    }

    /// Stage the item code the vacate ladder branches on.
    pub(crate) fn stage_vacate_item_code(&mut self, code: u32) {
        self.vacate_item_code = code;
    }

    /// Stage the item word the type-2 vacate notice inks.
    pub(crate) fn stage_vacate_item_word(&mut self, word: u32) {
        self.vacate_item_word = word;
    }

    /// Selected owned row (global index across all bag pages).
    pub(crate) fn bag_selection(&self) -> Option<usize> {
        self.bag_selection
    }

    /// Notice posted by the last bag-cell press.
    pub(crate) fn bag_notice(&self) -> Option<ShopBagNotice> {
        self.bag_notice
    }

    /// Clear the exe's selected-row word (`DAT_0077ccc0 = -1`) and
    /// the notice that selection posted.
    fn clear_bag_selection(&mut self) {
        self.bag_selection = None;
        self.bag_notice = None;
    }

    /// Stage one owned item's category byte. The file→entry join is
    /// not pinned, so callers stage it explicitly.
    pub(crate) fn stage_bag_item_category(&mut self, item_id: u32, category: u8) {
        self.bag_item_categories.insert(item_id, category);
    }

    /// Stage whether one owned item occupies a worn slot.
    pub(crate) fn stage_bag_item_worn(&mut self, item_id: u32, worn: bool) {
        self.bag_item_worn.insert(item_id, worn);
    }

    /// Stage the special-item pair that refuses a selection.
    pub(crate) fn stage_bag_item_locked(&mut self, item_id: u32, locked: bool) {
        self.bag_item_locked.insert(item_id, locked);
    }

    /// Owned bag page (ten `MYBAGITEM` icons per page).
    pub(crate) fn bag_page(&self) -> usize {
        self.bag_page
    }

    /// Owned goods in inventory order, skipping zero and unknown
    /// ids exactly like the avatar-room bag join: one bad id never
    /// blanks the panel.
    pub(crate) fn bag_goods(&self, inventory: &[i32]) -> Vec<ShopGood> {
        inventory
            .iter()
            .filter_map(|id| {
                u32::try_from(*id)
                    .ok()
                    .filter(|id| *id != 0)
                    .and_then(|item_id| {
                        self.shop_goods
                            .iter()
                            .find(|good| good.item_id == item_id)
                            .cloned()
                    })
            })
            .collect()
    }

    /// Owned goods on the current bag page (owned page: small, ten
    /// cells at most).
    pub(crate) fn visible_bag(&self, inventory: &[i32]) -> Vec<ShopGood> {
        let owned = self.bag_goods(inventory);
        let (start, end) = lanking_page_window(owned.len(), SHOP_BAG_CELLS, self.bag_page);
        owned[start..end].to_vec()
    }

    /// Owned-panel page count (at least one, same empty-panel rule
    /// as the cart pager).
    pub(crate) fn bag_pages(&self, inventory: &[i32]) -> usize {
        shop_page_count(self.bag_goods(inventory).len(), SHOP_BAG_CELLS)
    }

    /// Sorted catalog goods the repainter inks: eight consecutive rows
    /// from the scroll row offset (`FUN_0049ee90`, file `0x9ee90`),
    /// fewer when the vector ends first. A negative offset inks no row
    /// at all — the exe compares it as unsigned, past the vector end,
    /// and clears every cell. No sorts exist on the item board:
    /// catalog order always.
    pub(crate) fn visible_goods(&self) -> Vec<ShopGood> {
        let Ok(start) = usize::try_from(self.goods_scroll.row_offset()) else {
            return Vec::new();
        };
        let end = start
            .saturating_add(SHOP_ITEM_ROWS)
            .min(self.shop_goods.len());
        if start >= end {
            return Vec::new();
        }
        self.shop_goods[start..end].to_vec()
    }

    /// Checked cart records on the current cart page (toggle order,
    /// five rows at most; unknown ids drop out). The strip paints the
    /// 0x118-byte record fields, so it reads records, not goods.
    pub(crate) fn visible_cart(&self) -> Vec<CartRecord> {
        let records = self.cart_records();
        let (start, end) = lanking_page_window(records.len(), SHOP_CART_ROWS, self.shop_cart_page);
        records[start..end].to_vec()
    }

    /// Cart page count (at least one: the pager paints `1/1` on an
    /// empty cart, never `0/0`).
    pub(crate) fn cart_pages(&self) -> usize {
        shop_page_count(self.shop_cart.len(), SHOP_CART_ROWS)
    }

    /// Eight-row windows in the goods vector (at least one, same
    /// empty-cart rule). The exe has no page for this list — the
    /// scroll moves the row offset itself — so this count serves the
    /// pager readout and guard arithmetic only.
    pub(crate) fn list_pages(&self) -> usize {
        shop_page_count(self.shop_goods.len(), SHOP_ITEM_ROWS)
    }

    /// Stage a kind-2 set record and the component ids its dup check
    /// reads (`FUN_0x53bf30`, ev_b965d39…). Our parsed catalog has no
    /// set kind, so this is the only local source; the exe's
    /// file→component map stays OPEN.
    pub(crate) fn stage_cart_set(&mut self, set_item_id: u32, components: &[u32]) {
        if self
            .cart_set_components
            .insert(set_item_id, components.to_vec())
            .is_none()
        {
            let currency = self
                .good(set_item_id)
                .map_or(CartCurrency::Won, |good| good.cart_record_words().0);
            self.shop_cart
                .push(ShopCartEntry::new(set_item_id, currency));
        }
    }

    /// Whether the picked id is already a component of a staged set.
    fn is_cart_set_component(&self, item_id: u32) -> bool {
        self.cart_set_components
            .values()
            .any(|components| components.contains(&item_id))
    }

    /// Count only the kind-0 records; the exe's ten-item cap does not
    /// count kind-2 sets (`FUN_0x53bd70`, ev_b965d39…).
    fn kind0_cart_records(&self) -> usize {
        self.shop_cart
            .iter()
            .filter(|entry| !self.cart_set_components.contains_key(&entry.item_id))
            .count()
    }

    /// Row pick through the control-code dispatch: stage the cart record
    /// the catalog row's purchase class allows. A row whose class is 3
    /// (both price words set) stages the cart-add sheet notice and adds
    /// no record; a row whose class is 0 (no price) adds none either.
    /// Only then is a set-component pick refused, and ten kind-0 records
    /// cap ordinary picks. Never commits.
    pub(crate) fn toggle_row(&mut self, slot: usize) {
        let Some(good) = self.visible_goods().get(slot).cloned() else {
            return;
        };
        match good.purchase_kind {
            // Class 3 returns from the arm before the ceiling and wallet
            // gates, so a full cart still opens the sheet.
            Some(ItemPurchaseKind::GemOrCash) => {
                self.chrome_notice = Some(ShopChromeNotice::AddSheet(good.item_id));
                return;
            }
            // Class 0 never reaches an add call.
            Some(ItemPurchaseKind::Unpriced) => return,
            Some(ItemPurchaseKind::GemOnly | ItemPurchaseKind::CashOnly) | None => {}
        }
        if self.is_cart_set_component(good.item_id)
            || self.kind0_cart_records() >= SHOP_KIND0_CART_LIMIT
        {
            return;
        }
        let (currency, _, _) = good.cart_record_words();
        self.push_cart_record(good.item_id, currency);
    }

    /// Append one 0x118-byte cart record: the exe's append call
    /// `FUN_0053dff0` (file `0x13dff0`) after the resum writer
    /// `FUN_0053c050`. Both prices come from the catalog row and the
    /// currency byte from the arm that calls the helper.
    fn push_cart_record(&mut self, item_id: u32, currency: CartCurrency) {
        self.shop_cart.push(ShopCartEntry::new(item_id, currency));
    }

    /// The mounted cart-add sheet, if any.
    pub(crate) fn add_sheet(&self) -> Option<ShopAddSheet> {
        self.add_sheet
    }

    /// The modal pump's cart-add pass: mount the sheet when the staged
    /// notice is a type-`0x11`/host-`0x18` cart-add notice and no sheet
    /// covers that code yet.
    ///
    /// Exe: `FUN_00476330` walks the notice queue at `manager + 0x168`,
    /// takes the record's code `(type << 16) | (host & 0xfff)`, and
    /// dispatches only when it differs from the mounted dialog's own
    /// code at `manager + 0x178` (VA `0x4766a2`–`0x4766c0`). The type
    /// word minus one indexes the case map at VA `0x477928`, which
    /// sends type `0x11` to the `CDShoppingBagAdd` block at VA `0x476d5c`
    /// (constructor call VA `0x476d8e`). Two class-3 picks carry the
    /// same code, so the second one does not restack the sheet.
    ///
    /// Returns whether a sheet mounted on this pass.
    pub(crate) fn pump_add_sheet(&mut self) -> bool {
        let Some(ShopChromeNotice::AddSheet(item_id)) = self.chrome_notice else {
            return false;
        };
        if self.add_sheet.is_some() {
            // One sheet at a time: the exe pops the top dialog on the
            // type-0x64 notice and only a later pass builds the next
            // one, and two class-3 picks carry the same code anyway.
            return false;
        }
        self.add_sheet = Some(ShopAddSheet::mount(item_id));
        true
    }

    /// One press on the mounted sheet's three buttons.
    ///
    /// Exe: the handler `FUN_0045da70` posts a textless type-`0x64`
    /// notice (the close, pump case 27 at VA `0x47748f`) and forwards
    /// `(0xf, dialog code, mode, 0)` to the screen's secondary slot,
    /// which drains into `FUN_0049c960`'s `(0x11, 0x18)` arm. Mode `3`
    /// (cash) adds currency `'C'`, mode `2` (gem) currency `'G'`, and
    /// mode `0` matches neither branch. The arm sets the cart-face flag
    /// `+0x8cd`, adds through `FUN_0053ad10`, repaints and self-clicks
    /// cart-RIGHT; a kind-2 set component and a full ten-record cart are
    /// refused before the add.
    ///
    /// Our gem arm defers the exe's gem-wallet gate (`DAT_00768b44`) to
    /// checkout, the same recorded gap the class-1 row pick carries.
    ///
    /// Returns whether a cart record was added.
    pub(crate) fn press_add_sheet(&mut self, button: ShopAddSheetButton) -> bool {
        let Some(sheet) = self.add_sheet.take() else {
            return false;
        };
        let item_id = sheet.item_id();
        // Closing consumes the queued notice: the close case drops the
        // front record and re-points `+0x178` at the new head (VA
        // `0x47748f`–`0x4776b7`).
        self.chrome_notice = None;
        let currency = match button {
            ShopAddSheetButton::Cancel => return false,
            ShopAddSheetButton::Gem => CartCurrency::Gem,
            ShopAddSheetButton::Cash => CartCurrency::Won,
        };
        // The arm's gates run in the exe's order: ceiling first, then
        // the set-component walk; both sit above the add call.
        if self.kind0_cart_records() >= SHOP_KIND0_CART_LIMIT
            || self.is_cart_set_component(item_id)
            || self.good(item_id).is_none()
        {
            return false;
        }
        self.panel = ShopPanel::ShoppingBag;
        self.push_cart_record(item_id, currency);
        self.refresh_cart_rows();
        true
    }

    /// Board action through the control-code dispatch: row toggles
    /// check the cart, all three pagers step and hold at the ends,
    /// `ITEMPRE` picks preview the row and `ITEMBACK` clears it.
    /// Reports whether the action commits the cart (`BUYITEM` on a
    /// non-empty cart): the caller opens the local web purchase
    /// surface, so this board state never touches the wire.
    /// Preview and bag-pager arms report no commit.
    /// `owned` is the staged owned-good list the bag pager and the
    /// cell selector read (same empty-panel rule as the cart pager).
    pub(crate) fn apply_action(&mut self, action: ShopAction, owned: &[ShopGood]) -> bool {
        match action {
            ShopAction::ToggleRow(slot) => {
                self.toggle_row(slot);
                self.panel = ShopPanel::ShoppingBag;
                false
            }
            ShopAction::TryOn(slot) => {
                self.preview_slot(slot);
                false
            }
            ShopAction::RevertTryOn => {
                self.clear_try_on();
                false
            }
            ShopAction::ToggleExtMenu => {
                // Static arm `0x14200099` (`ev_f3ad15be…`): the `0x5f`
                // gate opens the press once, then `0x5b` flips and one
                // seed is taken; open clears `0x5d` and hides the row
                // groups, close restores them and hides the filters.
                if !self.ext_menu_ready {
                    return false;
                }
                self.ext_menu_ready = false;
                self.ext_menu_open = !self.ext_menu_open;
                self.ext_menu_toggles = self.ext_menu_toggles.saturating_add(1);
                self.ext_menu_reseeds = self.ext_menu_reseeds.saturating_add(1);
                if self.ext_menu_open {
                    self.ext_menu_secondary_word = 0;
                }
                // Each branch ends in a catalog rebuild while the two
                // cart-face words `+0x168`/`+0x144` are clear, and every
                // rebuild reads the new column word `+0x16c` into the
                // range maximum through `FUN_0050f030`
                // (`FUN_00499760`, case `0x14200099`).
                self.stage_goods_range();
                false
            }
            ShopAction::VacateItem => {
                // Static arm `0x14200005` (`ev_f3ad15be…`): no arm at
                // all while the cart face is open (`0x8cd` set);
                // otherwise a confirmation pair, a special item code,
                // or the item word selects the notice.
                self.chrome_notice = if self.cart_face_open() {
                    None
                } else if self.vacate_confirmed {
                    Some(ShopChromeNotice::VacateConfirmed)
                } else if matches!(self.vacate_item_code, 0x23 | 0x24) {
                    Some(ShopChromeNotice::VacateSpecialItem)
                } else {
                    Some(ShopChromeNotice::VacateItem(self.vacate_item_word))
                };
                false
            }
            ShopAction::Conference => {
                // Static arm `0x142000b6`: type `0x14`, no text.
                self.chrome_notice = Some(ShopChromeNotice::Conference);
                false
            }
            ShopAction::LuckyBag => {
                // Static arm `0x14600086` (`ev_f3ad15be…`): hide the
                // nonempty 12x3 cells, force planet 12, byte `+0x16`,
                // the SET tab and submenu `0x14208015`, ink the planet
                // caption when armed, then reseed twice and reset the
                // three layout words.
                self.planet_hidden_cells = self.planet_grid_nonzero;
                self.planet_grid_nonzero = 0;
                self.planet_index = SHOP_LUCKYBAG_PLANET_INDEX;
                self.lucky_gender_byte = Some(SHOP_LUCKYBAG_GENDER_BYTE);
                if let Some(slot) = SHOP_LUCKYBAG_CATEGORY_CODE
                    .checked_sub(SHOP_CATEGORY_FIRST_CODE)
                    .and_then(|slot| usize::try_from(slot).ok())
                {
                    self.select_category(slot);
                }
                self.selected_submenu = Some(SHOP_LUCKYBAG_SUBMENU_CODE);
                self.planet_caption_arg = self.planet_caption_armed.then_some(self.planet_index);
                self.lucky_view = true;
                self.planet_reseeds = self.planet_reseeds.saturating_add(2);
                self.planet_layout_flags = SHOP_PLANET_LAYOUT_FLAGS;
                false
            }
            ShopAction::ShopMaster => {
                // Static arm `0x14600053`: only the `+0x8d5` flag.
                self.shopmaster_flag = true;
                false
            }
            ShopAction::OpenMessenger => {
                // Static arm `0x142000b8`: `FUN_004a3060(0)` advances
                // the two lamp rects (staging only), then the branch
                // on global `0x7684d8` posts one notice. No opcode.
                self.messenger_notice = Some(match self.messenger_state {
                    ShopMessengerState::Disconnected => ShopMessengerNotice::Disconnected,
                    ShopMessengerState::Loading => ShopMessengerNotice::Loading,
                    ShopMessengerState::Available => ShopMessengerNotice::Available,
                });
                false
            }
            ShopAction::SelectBagItem(slot) => {
                // Static arm `0x1460003d..46`: index = cell + page*10,
                // then sound 0x18 (not modeled here), the selection
                // word, and a category or worn-slot notice.
                let index = slot.saturating_add(self.bag_page.saturating_mul(SHOP_BAG_CELLS));
                let Some(good) = owned.get(index) else {
                    return false;
                };
                if self
                    .bag_item_locked
                    .get(&good.item_id)
                    .copied()
                    .unwrap_or(false)
                {
                    return false;
                }
                self.bag_selection = Some(index);
                self.bag_notice = if self
                    .bag_item_worn
                    .get(&good.item_id)
                    .copied()
                    .unwrap_or(false)
                {
                    Some(ShopBagNotice::SlotOccupied)
                } else {
                    self.bag_item_categories
                        .get(&good.item_id)
                        .copied()
                        .and_then(ShopBagNotice::for_category)
                };
                false
            }
            ShopAction::PlanetUp | ShopAction::PlanetDown => {
                // Static arms `0x14200008/09` (`ev_f3ad15be…`):
                // hide the 12×3 grid, step the index, ink the caption
                // when armed, rerun the three-way context refresh with
                // the index-12 word, then reseed twice and reset the
                // three layout flags.
                self.planet_hidden_cells = self.planet_grid_nonzero;
                self.planet_index = shop_next_planet_index(self.planet_index(), action);
                self.planet_caption_arg = self.planet_caption_armed.then_some(self.planet_index);
                self.lucky_view = self.planet_index == SHOP_PLANET_LAST_INDEX;
                self.last_planet_refresh = Some(self.refresh_context.resolve(self.lucky_view));
                self.planet_reseeds = self.planet_reseeds.saturating_add(2);
                self.planet_layout_flags = SHOP_PLANET_LAYOUT_FLAGS;
                false
            }
            ShopAction::SelectGender(gender) => {
                // Static arm `0x14202006/07` (`ev_f3ad15be…`): write
                // byte `+0x60`, hand the *other* face to `FUN_0049ff10`
                // (which makes it the clickable one), and call the
                // context refresher the object state selects. The sound
                // slot is not modeled here.
                self.gender = Some(gender);
                self.gender_byte_60 = gender.byte();
                self.restage_new_arrivals_for_gender();
                self.last_gender_refresh = Some(self.refresh_context.resolve(self.lucky_view));
                false
            }
            ShopAction::GiftRow(_) | ShopAction::GiftCart => false,
            ShopAction::OpenCashCharge | ShopAction::BackToLobby | ShopAction::GoMyRoom => false,
            ShopAction::SelectCategory(slot) => {
                self.select_category(slot);
                false
            }
            ShopAction::SelectSubmenu(slot) => {
                // `state+0x59 = code - 0x14208012` (clamped to six).
                // Caption word gating stays in `shop_submenu_caption_kept`;
                // the selected frame follows through `shop_shop_frame_for`.
                self.selected_submenu = u32::try_from(slot)
                    .ok()
                    .and_then(|offset| SHOP_SUBMENU_FIRST_CODE.checked_add(offset))
                    .filter(|code| *code < SHOP_SUBMENU_FIRST_CODE + SHOP_SUBMENU_BUTTONS as u32);
                false
            }
            ShopAction::SelectTheme(slot) => {
                // Tab handler case at `0x499399` (`ev_1240440e…`):
                // `state+0x5C = 0..0xB`, hide the 12x3 planet grid and
                // reseed its layout words. The exact reseed call count
                // stays OPEN (next step: one stopped-state trace of the
                // layout writes), so model one pass, not an invented
                // count. No send, and the goods grid is untouched.
                self.theme = (slot < SHOP_EXTMENU_BUTTONS).then_some(slot);
                if self.theme.is_some() {
                    self.planet_hidden_cells = self.planet_grid_nonzero;
                    self.planet_grid_nonzero = 0;
                    self.planet_reseeds = self.planet_reseeds.saturating_add(1);
                    self.planet_layout_flags = SHOP_PLANET_LAYOUT_FLAGS;
                }
                false
            }
            ShopAction::CartBuy => {
                // The BUYITEM arm refreshes the five rows from the
                // local vector first; on an empty vector it ends
                // silently (no notice, no send).
                self.refresh_cart_rows();
                !self.shop_cart.is_empty()
            }
            ShopAction::ItemPrev => {
                // Arrow step (`FUN_0050ebf0` → `FUN_0050ec20`): one
                // value step, spent by the backward notify arm.
                let rows = self.shop_goods.len();
                self.goods_scroll.step(-1, rows);
                false
            }
            ShopAction::ItemNext => {
                let rows = self.shop_goods.len();
                self.goods_scroll.step(1, rows);
                false
            }
            ShopAction::CartPrev => {
                // Exe `0x14200072`: `(page - 1 + count) % count`, only
                // while page and the cart flag are both non-zero. The
                // guard makes the modulo equal to `page - 1`.
                if self.cart_face_open() && self.shop_cart_page != 0 {
                    self.shop_cart_page = (self.shop_cart_page - 1) % self.cart_pages();
                }
                false
            }
            ShopAction::CartNext => {
                // Exe `0x14200073`: hold at the last page, never wrap.
                if self.cart_face_open()
                    && self
                        .shop_cart_page
                        .saturating_add(1)
                        .saturating_mul(SHOP_CART_ROWS)
                        < self.shop_cart.len()
                {
                    self.shop_cart_page = (self.shop_cart_page + 1) % self.cart_pages();
                }
                false
            }
            ShopAction::RemoveCartRow(slot) => {
                // Static arm `0x1401b076..0x1401b07a`
                // (`ev_c0d23931…`): the press erases the record the
                // clicked row cached and resums the two totals from the
                // remaining records (`FUN_0053b9b0`, call at VA
                // `0x499ed3` / file `0x99ed3`), then repaints the five
                // rows (`FUN_004a1580`). No notice, no wire frame.
                self.remove_cart_row(slot);
                false
            }
            ShopAction::SetItemCard(_) => {
                // Static arm `0x1401d088..0x1401d08b` (VA `0x49b1f7`,
                // file `0x9b1f7`, `ev_c62e11ad…`): after the control
                // resolves and its `+0x6c` data flag is set
                // (`ev_852d2fec…`), the arm reads mode `+0x70`
                // (`ev_384aa6b1…`) and item word `+0x74`
                // (`ev_eb4c8a7e…`). Mode `1` jumps away at VA `0x49b252`
                // and any mode other than `2` falls to the jump at VA
                // `0x49b866` / file `0x9b866` (`ev_6a170a12…`), which
                // lands on the shared stack-cookie epilogue at VA
                // `0x49bfc0` (`ev_86930ff5…`). So a mode-0 card press
                // stores nothing, posts no notice, sends no frame and
                // repaints nothing; the item word it read is unused.
                // The entry face measured mode `0` on all four live
                // cards (rig read 2026-12-06,
                // `~/scratch/rig-stopped-state-2/findings.md`), so this
                // is that path.
                false
            }
            ShopAction::ShowMyBag => {
                self.panel = ShopPanel::MyBag;
                false
            }
            ShopAction::ShowShoppingBag => {
                self.panel = ShopPanel::ShoppingBag;
                false
            }
            ShopAction::BagPrev => {
                // Exe `0x1420004c` (VA `0x49760` case, `ev_cce9620b94851a0d2473106dec4f6eb062f52eb24d180de57ed1d1cfcc1dd5ec`):
                // the page is updated only while it is non-zero, as
                // `(page - 1 + count) % count`; at page zero it holds.
                // Both pager arms then clear the selection word and refresh.
                let count = shop_page_count(owned.len(), SHOP_BAG_CELLS);
                if self.bag_page != 0 {
                    self.bag_page = (self.bag_page - 1) % count;
                }
                self.clear_bag_selection();
                false
            }
            ShopAction::BagNext => {
                // Exe `0x1420004d`: hold at the last page, never wrap.
                if self
                    .bag_page
                    .saturating_add(1)
                    .saturating_mul(SHOP_BAG_CELLS)
                    < owned.len()
                {
                    self.bag_page = self.bag_page.saturating_add(1);
                }
                self.clear_bag_selection();
                false
            }
            // Sorting changes no staged board state: the exe's sort
            // semantics stay OPEN and the wire send belongs to the
            // click caller, not to this pure board.
            ShopAction::SortBag => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screens::side::{CartCurrency, CartRecord, SHOP_SCROLL_FORWARD_X_BIAS};
    use o2jam_file::AvatarItemRow;

    /// Synthetic table with one row per id. The category byte is the
    /// low byte of `item_type`, the parsed form of the exe entry `+4`.
    fn catalog(count: usize, category: u8) -> o2jam_file::AvatarItemTable {
        catalog_with_submenu(count, category, 1)
    }

    fn catalog_with_submenu(
        count: usize,
        category: u8,
        submenu: u8,
    ) -> o2jam_file::AvatarItemTable {
        o2jam_file::AvatarItemTable {
            rows: (1..=count)
                .map(|item_id| AvatarItemRow {
                    item_id: u32::try_from(item_id).expect("fixture id fits u32"),
                    item_type: u32::from(category) | (u32::from(submenu) << 8),
                    price: 100,
                    // Cash-only class: the won word carries the same value.
                    params: [0, 100, 0, 0],
                    flags: (2, 0),
                    name: format!("Good{item_id}"),
                    description: String::new(),
                    sprites: Vec::new(),
                })
                .collect(),
        }
    }

    fn visible_ids(board: &ShopState) -> Vec<u32> {
        board
            .visible_goods()
            .iter()
            .map(|good| good.item_id)
            .collect()
    }

    /// Four goods in each of five category bytes. The bytes are the
    /// exe's `DAT_00648530` tab-column words (file `0x248530`).
    fn mixed_catalog() -> o2jam_file::AvatarItemTable {
        let categories = [0x1du8, 0x13, 0x0b, 0x06, 0x10];
        o2jam_file::AvatarItemTable {
            rows: (0..20)
                .map(|index| AvatarItemRow {
                    item_id: u32::try_from(index + 1).expect("fixture id fits u32"),
                    item_type: u32::from(categories[index / 4]) | (1 << 8),
                    price: 100,
                    // Cash-only class: the won word carries the same value.
                    params: [0, 100, 0, 0],
                    flags: (2, 0),
                    name: format!("Good{}", index + 1),
                    description: String::new(),
                    sprites: Vec::new(),
                })
                .collect(),
        }
    }

    /// The shipped scroll's two staged face widths: the thumb
    /// (`SITEMBAR`, `0x1420004A`) 63 px inside the 509 px track
    /// (`SITEMRANGE`, `0x1420004B`), as `Interface1.opi` stages them.
    fn shipped_scroll_spans() -> ShopScrollSpans {
        ShopScrollSpans {
            track: 509,
            thumb: 63,
        }
    }

    /// The scroll constants the port spends, pinned one per assertion
    /// so a wrong port breaks the value it read from the exe: the two
    /// notify arms move `2 * delta` rows (`FUN_0049c640`), the shop
    /// stages `+0xbc = rows/2 + 1 + column` (`FUN_0049ead0` tail) and
    /// the ControlList comment supplies `+0xc0 = 4` (`FUN_0050e320`),
    /// the pump forwards the child cursor as `(x + 1, y)`, the arrow
    /// step derives from the two staged scroll faces (its own test
    /// below), and the forward arm resets an overshoot to `rows/2 - 7`
    /// (`FUN_0049c640`).
    /// Seam suffices: pure staged constants with no runtime caller
    /// beyond the board.
    #[test]
    fn goods_scroll_constants_match_the_pinned_exe_arithmetic() {
        assert_eq!(SHOP_ROWS_PER_SCROLL_VALUE, 2);
        assert_eq!(SHOP_SCROLL_RANGE_LEAD, 1);
        assert_eq!(SHOP_SCROLL_AUTHORED_SPAN, 4);
        assert_eq!(SHOP_SCROLL_OVERSHOOT_TRAIL, 7);
        assert_eq!(SHOP_SCROLL_FORWARD_X_BIAS, 1);
        assert_eq!(GoodsScroll::value_max(20, 0), 11, "rows/2 + 1");
        assert_eq!(GoodsScroll::value_max(4, 0), 3, "rows/2 + 1");
        assert_eq!(GoodsScroll::value_max(20, 1), 12, "rows/2 + 1 + column");
    }

    #[test]
    fn thumb_offset_px_truncates_value_times_step_double() {
        // FUN_0050ee50: thumb = track origin + trunc(value * +0xc8).
        let spans = ShopScrollSpans {
            track: 509,
            thumb: 63,
        };
        let value_max = 11;
        let ppu = spans.pixels_per_unit(value_max);
        let mut scroll = GoodsScroll::default();
        scroll.stage_spans(spans);
        scroll.stage(20, 0);
        // value 0 -> offset 0
        assert_eq!(
            scroll.thumb_offset_px(),
            0,
            "value 0 pins the thumb at origin"
        );
        // move value to 1 via set_value
        scroll.set_value(1, 20);
        let expected = (1.0_f64 * ppu).trunc() as i32;
        assert_eq!(
            scroll.thumb_offset_px(),
            expected,
            "ppu={ppu} value=1 -> trunc(1*ppu)={expected}"
        );
        println!("ppu={ppu} expected_offset={expected}");
    }

    /// The pump's track branch forwards the press point `(x + 1, y)` to
    /// the manager's controls, and the scroll composite is one of them:
    /// the held word is already set, so its own motion tick runs and
    /// grabs the value to the forwarded pixel. A track press moves the
    /// list at press time (`FUN_0050e8d0` case 1 → `FUN_00548940` →
    /// `FUN_0050e7c0` → `FUN_0050ed00` → `FUN_0050ec20`/`FUN_0050ee50`).
    /// Evidence `ev_e0a5454f99997e520ad7621ef4e8e9898b14f918e0f6175648b57b6cf7bfc991`
    /// (`FUN_0050f030`, `FUN_0050ee50`, `FUN_0050e8d0`, `FUN_0050e7c0`),
    /// `ev_3a2a9d26a8dc13f47e694f54aa93b91921cd1964dde3848b4e8ad70cef98ef71`
    /// (`FUN_00548940`, `FUN_00547cd0`, `FUN_005488f0`, `FUN_0050e320`),
    /// `ev_74504586c6df61c0289b0ab1f3f66e58c2c9d2d6a545297667475fac8f4f6c46`
    /// (setter assembly). Seam suffices: the forward is a staged point
    /// and a pure setter call; the from-boot leg drives the same call.
    #[test]
    fn a_track_press_grabs_the_value_to_the_forwarded_cursor_pixel() {
        let mut board = ShopState::default();
        board.set_catalog(&catalog(20, 0x13));
        // 20 rows: maximum 11, authored span 4, range 7. A 7 px travel
        // stages a step double of 1 px per value unit.
        board.stage_scroll_spans(ShopScrollSpans { track: 7, thumb: 0 });
        assert_eq!(board.scroll_snapshot().row_offset, 0);

        board.arm_goods_drag(Some(6));
        assert!(board.scroll_snapshot().held, "the press holds the drag");
        assert_eq!(
            board.scroll_snapshot().value,
            6,
            "the value grabs the forwarded track pixel through the step double"
        );
        assert_eq!(
            board.scroll_snapshot().row_offset,
            12,
            "the grab spends 2 * 6 rows"
        );
        assert_eq!(visible_ids(&board), (13..=20).collect::<Vec<_>>());
    }

    /// A press that only reaches the thumb face takes the pump's thumb
    /// branch: it sets the held word but forwards nothing, so the value
    /// and the rows stay where they are (7.55 `FUN_0050e8d0`, VA
    /// `0x50e8d0`, `ev_d4c20129…`). The staged thumb sticks one pixel
    /// out of the track's left edge, which is the one column this branch
    /// owns.
    /// Seam suffices: the branch is the absence of a forwarded point.
    #[test]
    fn a_thumb_only_press_holds_the_drag_and_moves_nothing() {
        let mut board = ShopState::default();
        board.set_catalog(&catalog(20, 0x13));

        board.arm_goods_drag(None);
        assert!(board.scroll_snapshot().held, "the press holds the drag");
        assert_eq!(board.scroll_snapshot().value, 0, "no forward, no value");
        assert_eq!(board.scroll_snapshot().row_offset, 0, "no forward, no row");
    }

    /// The column word `+0x16c` (the `EXTMENU_ON` face's state) feeds the
    /// range maximum: with the filter column shown, the landing stages
    /// `rows/2 + 1 + 1`, so the arrow steps reach one value unit further
    /// before the span holds them (`FUN_0049ead0` tail → `FUN_0050f030`,
    /// 7.55 VA `0x49ead0`, `ev_414c7fa7…`). Each arrow press moves one
    /// derived value unit, so the widened range takes eight presses (row
    /// 16) where the closed column holds at seven (row 14).
    /// Seam suffices: the landing arithmetic over a staged catalog.
    #[test]
    fn the_ext_menu_column_widens_the_scroll_range_by_one_unit() {
        let mut board = ShopState::default();
        board.set_catalog(&catalog(20, 0x13));
        board.stage_scroll_spans(shipped_scroll_spans());
        board.stage_ext_menu_ready(true);
        assert!(!board.apply_action(ShopAction::ToggleExtMenu, &[]));
        assert!(board.ext_menu_open(), "the press opens the filter column");

        for _ in 0..9 {
            assert!(!board.apply_action(ShopAction::ItemNext, &[]));
        }
        assert_eq!(
            board.scroll_snapshot().value,
            8,
            "the widened range settles at 12 - 4"
        );
        assert_eq!(
            board.scroll_snapshot().row_offset,
            16,
            "eight steps reach row 16, not the closed column's 14"
        );

        // The close branch lands again: the maximum drops back to 11,
        // the value resets with the landing and seven steps reach row 14.
        board.stage_ext_menu_ready(true);
        assert!(!board.apply_action(ShopAction::ToggleExtMenu, &[]));
        assert!(!board.ext_menu_open(), "the second press closes the column");
        assert_eq!(board.scroll_snapshot().value, 0, "the landing resets it");
        for _ in 0..8 {
            assert!(!board.apply_action(ShopAction::ItemNext, &[]));
        }
        assert_eq!(
            board.scroll_snapshot().row_offset,
            14,
            "the closed column holds at row 14"
        );
    }

    /// The composite's step double `+0xc8`, pinned as the two staged
    /// face widths spread over the value range: `(509 - 63) / 7` track
    /// pixels per value unit for a 20-row board (`FUN_0050f030`, VA
    /// `0x50f030`). A wrong numerator order, divisor or rounding breaks
    /// one of these literals.
    /// Seam suffices: pure arithmetic over the two staged widths.
    #[test]
    fn scroll_step_double_is_the_staged_travel_over_the_value_range() {
        let spans = shipped_scroll_spans();
        assert!(
            (spans.pixels_per_unit(11) - 63.714_285_714_285_715).abs() < f64::EPSILON,
            "446 px over 7 units for a 20-row board: {}",
            spans.pixels_per_unit(11)
        );
        assert!(
            (spans.pixels_per_unit(479) - 446.0 / 475.0).abs() < f64::EPSILON,
            "446 px over the 475 units of the 957-row entry vector"
        );
        assert_eq!(spans.pixels_per_unit(4), 0.0, "span 4 covers max 3");
        assert_eq!(spans.pixels_per_unit(3), 0.0, "a negative range stores 0");
        assert_eq!(
            ShopScrollSpans::default().pixels_per_unit(11),
            0.0,
            "no staged faces, no travel"
        );
    }

    /// One arrow press, through the exe's two helpers: the wrapper
    /// (`FUN_0050ebf0`, VA `0x50ebf0`) multiplies its `±1` argument by
    /// the step double and the relative setter (`FUN_0050ec20`, VA
    /// `0x50ec20`) divides that amount by the same double, so the
    /// quotient cancels and a press moves exactly one value unit. A zero
    /// double leaves the press inert.
    /// Seam suffices: pure arithmetic over the two staged widths.
    #[test]
    fn arrow_press_moves_one_value_unit_while_the_step_double_is_staged() {
        let spans = shipped_scroll_spans();
        assert_eq!(spans.arrow_units(11), 1, "one unit on a 20-row board");
        assert_eq!(spans.arrow_units(479), 1, "one unit on the 957-row board");
        assert_eq!(spans.arrow_units(4), 0, "no range, no press");
        assert_eq!(
            ShopScrollSpans::default().arrow_units(11),
            0,
            "no staged faces, no press"
        );
    }

    /// The setters' range is `0..+0xbc - +0xc0`, so a list short enough
    /// that `rows/2 + 1` cannot pass the authored span of four value
    /// units never scrolls: the store falls to `rows/2 + 1 - 4`, which
    /// is negative and then clamps to zero (`FUN_0050edb0`, VA
    /// `0x50edb0`). A press on such a list leaves the offset alone.
    /// Seam suffices: pure board arithmetic over staged words.
    #[test]
    fn short_lists_hold_at_the_first_row_because_the_span_swallows_the_range() {
        let mut board = ShopState::default();
        board.set_catalog(&catalog(4, 0x13));
        board.stage_scroll_spans(shipped_scroll_spans());
        assert_eq!(visible_ids(&board), vec![1, 2, 3, 4]);

        board.apply_action(ShopAction::ItemNext, &[]);
        assert_eq!(board.scroll_snapshot().value, 0, "3 - 4 falls to zero");
        assert_eq!(
            board.scroll_snapshot().row_offset,
            0,
            "a four-row list never scrolls"
        );
        board.arm_goods_drag(None);
        board.drag_goods_to(30);
        assert_eq!(
            board.scroll_snapshot().value,
            0,
            "the span holds the drag too"
        );
        assert_eq!(board.scroll_snapshot().row_offset, 0);
    }

    /// The forward arm's reset `+0x78 = count/2 - 7` fires only when a
    /// single delta drives the offset past the goods count. With the
    /// authored span of four the live path cannot reach it: the value
    /// stops at `count/2 - 3`, so the offset stops at `count - 6` rows.
    /// The arm is ported verbatim anyway, and this seam call is the
    /// only way to reach it.
    /// Seam suffices: the notch is unreachable from a cursor, so the
    /// seam is the whole behavior.
    #[test]
    fn forward_arm_resets_an_offset_past_the_count_to_half_minus_seven() {
        let mut scroll = GoodsScroll::default();
        scroll.spend(20, 20);
        assert_eq!(scroll.row_offset(), 3, "20/2 - 7 after 40 rows");
        let mut short = GoodsScroll::default();
        short.spend(9, 8);
        assert_eq!(short.row_offset(), -3, "8/2 - 7 after 18 rows");
    }

    /// The backward arm's own clamp: a negative delta that would drive
    /// the offset below the first row stores zero (`FUN_0049c840`).
    /// Seam suffices: the live path keeps the offset equal to
    /// `2 * value`, so only a direct spend can start below zero.
    #[test]
    fn backward_arm_clamps_the_offset_at_the_first_row() {
        let mut scroll = GoodsScroll::default();
        scroll.spend(-3, 20);
        assert_eq!(scroll.row_offset(), 0, "a negative offset stores zero");
    }

    /// Exe `FUN_0049ee90` (file `0x9ee90`) inks eight rows from the
    /// vector starting at the scroll offset; `FUN_0049ead0` (file
    /// `0x9ead0`) resets that offset on a catalog landing. An arrow
    /// press moves the value one derived unit and the forward arm
    /// spends that as two rows (`FUN_0049c640`); the value range
    /// `+0xbc - +0xc0` holds the last window.
    /// Seam suffices: the window arithmetic is a pure function of the
    /// staged catalog, the staged face widths and the two click arms.
    #[test]
    fn arrow_presses_step_two_rows_and_the_range_holds_the_last_window() {
        let mut board = ShopState::default();
        board.set_catalog(&catalog(20, 0x13));
        board.stage_scroll_spans(shipped_scroll_spans());
        assert_eq!(visible_ids(&board), (1..=8).collect::<Vec<_>>());

        // One unit of value is one row pair: the first press leaves the
        // window one row short of a full overlap.
        assert!(!board.apply_action(ShopAction::ItemNext, &[]));
        assert_eq!(board.scroll_snapshot().value, 1, "one derived unit");
        assert_eq!(board.scroll_snapshot().row_offset, 2);
        assert_eq!(visible_ids(&board), (3..=10).collect::<Vec<_>>());

        // The range is `20/2 + 1 - 4 = 7` units, so six more presses
        // reach its end and the seventh holds.
        for _ in 0..6 {
            assert!(!board.apply_action(ShopAction::ItemNext, &[]));
        }
        assert_eq!(board.scroll_snapshot().value, 7, "rows/2 + 1 - span");
        assert_eq!(board.scroll_snapshot().row_offset, 14);
        assert_eq!(visible_ids(&board), (15..=20).collect::<Vec<_>>());
        assert!(!board.apply_action(ShopAction::ItemNext, &[]));
        assert_eq!(
            board.scroll_snapshot().row_offset,
            14,
            "the last window holds"
        );

        // The backward arm has no reset of its own: it clamps at zero.
        assert!(!board.apply_action(ShopAction::ItemPrev, &[]));
        assert_eq!(board.scroll_snapshot().row_offset, 12);
        for _ in 0..6 {
            assert!(!board.apply_action(ShopAction::ItemPrev, &[]));
        }
        assert_eq!(board.scroll_snapshot().row_offset, 0, "the first row holds");
        assert!(!board.apply_action(ShopAction::ItemPrev, &[]));
        assert_eq!(board.scroll_snapshot().row_offset, 0, "the first row holds");
    }

    /// An unstaged composite has no face rects, so its step double stays
    /// zero and this port keeps the arrow press inert.
    /// OPEN DEVIATION: the exe's zero-double relative setter
    /// (`FUN_0050ec20`, VA `0x50ec20`, `ev_c167fbf01d2b11e0cc4db37c0b1ac1e1bc1a9f0a8c09b93c5107333f9064d3e0`)
    /// divides through `FUN_005f7260`, whose path depends on the runtime
    /// global `0x796bc4`; the shipped-initial value is zero
    /// (`ev_e4907aa20daebf4501689bdf2935517dcf828648618234adc0286cf49ee02c35`)
    /// and the executable has no direct immediate writer to that word
    /// (`ev_11fd11322436b39091394f1681722c7c26382187b65a3f555c0e22c6a20b8fcf`).
    /// Next evidence step: stopped-state read of `0x796bc4` at the arrow
    /// call. Seam suffices for the board: no live path reaches an arrow
    /// before the shop side mounts its staged faces.
    #[test]
    fn arrow_press_without_staged_faces_moves_no_row() {
        let mut board = ShopState::default();
        board.set_catalog(&catalog(20, 0x13));
        assert!(!board.apply_action(ShopAction::ItemNext, &[]));
        assert_eq!(board.scroll_snapshot().value, 0, "no step double");
        assert_eq!(board.scroll_snapshot().row_offset, 0);
    }

    /// A strip press only arms the composite's drag: the pump's track
    /// branch stores the held word and forwards the cursor, and no
    /// value, offset or notify follows (`FUN_0050e8d0`, VA `0x50e8d0`,
    /// `ev_67c8b95d…`). The release clears the held word the same way.
    /// Seam suffices: the pump stores are pure board state and the
    /// from-boot leg covers the live press.
    #[test]
    fn strip_press_arms_the_drag_and_moves_no_row() {
        let mut board = ShopState::default();
        board.set_catalog(&catalog(20, 0x13));

        board.arm_goods_drag(None);
        assert!(board.scroll_snapshot().held);
        assert_eq!(
            board.scroll_snapshot().row_offset,
            0,
            "a press steps no row"
        );
        assert_eq!(board.scroll_snapshot().value, 0, "a press stores no value");

        board.end_goods_drag();
        assert!(!board.scroll_snapshot().held);
        assert_eq!(board.scroll_snapshot().row_offset, 0);
    }

    /// The motion tick (`FUN_0050e7c0`) only answers a held drag, hands
    /// the cursor's track-relative pixel to the absolute setter
    /// `FUN_0050ed00` (divides by the staged step double and truncates),
    /// and the forward arm spends the change as `2 * delta` rows
    /// (`FUN_0049c640`). Evidence
    /// `ev_e0a5454f99997e520ad7621ef4e8e9898b14f918e0f6175648b57b6cf7bfc991`,
    /// `ev_c167fbf01d2b11e0cc4db37c0b1ac1e1bc1a9f0a8c09b93c5107333f9064d3e0`,
    /// `ev_1cff17585e38a59d67066c6461ff1a7c7bd2c6abdbea8f8cb8045ba1e9da5e9e`.
    /// Seam suffices: the notify arithmetic is a pure board function.
    #[test]
    fn drag_motion_moves_two_rows_per_track_pixel() {
        let mut board = ShopState::default();
        board.set_catalog(&catalog(40, 0x13));
        // 40 rows: maximum 21, authored span 4, range 17. A 17 px
        // travel stages a step double of 1 px per value unit, so one
        // track pixel is one value unit and each unit spends two rows.
        board.stage_scroll_spans(ShopScrollSpans {
            track: 17,
            thumb: 0,
        });

        // Motion without the held word changes nothing at all.
        board.drag_goods_to(5);
        assert_eq!(board.scroll_snapshot().row_offset, 0, "no drag, no motion");
        assert_eq!(board.scroll_snapshot().value, 0, "no drag, no value");

        board.arm_goods_drag(None);
        board.drag_goods_to(5);
        assert_eq!(board.scroll_snapshot().value, 5);
        assert_eq!(board.scroll_snapshot().row_offset, 10, "2 * delta rows");
        assert_eq!(visible_ids(&board), (11..=18).collect::<Vec<_>>());

        // One more pixel of motion moves exactly two rows further.
        board.drag_goods_to(6);
        assert_eq!(board.scroll_snapshot().row_offset, 12, "2 * delta rows");

        // Dragging back past the origin clamps the offset at zero.
        board.drag_goods_to(0);
        assert_eq!(
            board.scroll_snapshot().row_offset,
            0,
            "the backward arm clamps at zero"
        );

        // The release ends the drag: later motion changes nothing.
        board.drag_goods_to(3);
        assert_eq!(board.scroll_snapshot().row_offset, 6);
        board.end_goods_drag();
        board.drag_goods_to(9);
        assert_eq!(
            board.scroll_snapshot().row_offset,
            6,
            "a released drag ignores motion"
        );

        // The range stops the drag at `rows/2 + 1 - span` value units.
        board.arm_goods_drag(None);
        board.drag_goods_to(400);
        assert_eq!(board.scroll_snapshot().value, 17, "40/2 + 1 - 4");
        assert_eq!(board.scroll_snapshot().row_offset, 34, "2 * value rows");
    }

    /// A catalog landing stages `+0xbc = count/2 + 1 + column` and sets
    /// the value to zero, and the rebuild zeroes the row offset before
    /// it repaints (`FUN_0049ead0`, file `0x9ead0`): a tab press cannot
    /// leave a banked drag behind. Evidence
    /// `ev_cce9620b94851a0d2473106dec4f6eb062f52eb24d180de57ed1d1cfcc1dd5ec`.
    /// Seam suffices: pure staged-catalog reset.
    #[test]
    fn catalog_landing_clears_the_row_offset_and_the_thumb_value() {
        let mut board = ShopState::default();
        board.set_catalog(&catalog(40, 0x13));
        board.stage_scroll_spans(ShopScrollSpans {
            track: 17,
            thumb: 0,
        });
        board.arm_goods_drag(None);
        board.drag_goods_to(4);
        assert_eq!(board.scroll_snapshot().row_offset, 8);

        board.apply_action(ShopAction::SelectCategory(1), &[]);
        assert_eq!(
            board.scroll_snapshot().row_offset,
            0,
            "the rebuild zeroes the offset"
        );
        assert_eq!(
            board.scroll_snapshot().value,
            0,
            "the landing zeroes the value"
        );
    }

    /// Same eight-row window after `stage_exe_catalog`: the #861
    /// new-arrivals vector uses the same row map, so an arrow step
    /// cannot fade into the four featured cards.
    /// Seam suffices: pure catalog window arithmetic.
    #[test]
    fn exe_entry_catalog_uses_the_same_row_window() {
        let mut board = ShopState::default();
        board.stage_exe_catalog(&catalog_with_submenu(10, 0x1c, 1));
        board.stage_scroll_spans(shipped_scroll_spans());
        assert_eq!(board.scroll_snapshot().row_offset, 0);
        assert_eq!(board.visible_goods().len(), 8);
        board.apply_action(ShopAction::ItemNext, &[]);
        assert_eq!(
            board.scroll_snapshot().row_offset,
            2,
            "one derived unit moves one row pair"
        );
        assert_eq!(board.visible_goods().len(), 8);
    }

    /// CONFIRMED: 0x49e2d0(1) selects category 28 sub-buckets 1..=11 with worn slot gender/2 and id-descending order. Evidence: ev_212c36635989eb748b392aca1721deb0b341cf5e6f1598e82ba732abb503ba76, ev_bb188aded9cf074f8cd3a2fc6a1199415a2435704fa1b1946a7a398899cba1f2, ev_7ccde62b4032a3d5729150ee61c3c86507bbdaed420732206ebeb6fa713467d9.
    #[test]
    fn new_arrivals_goods_filters_category_28_gender_and_sorts_by_id_desc() {
        use crate::screens::side::exe_new_arrivals_goods;
        let row = |id: u32, cat: u8, sub: u8, worn: u32| AvatarItemRow {
            item_id: id,
            item_type: u32::from(cat) | (u32::from(sub) << 8) | (worn << 23),
            price: 100,
            params: [0, 100, 0, 0],
            flags: (2, 0),
            name: format!("I{id}"),
            description: String::new(),
            sprites: Vec::new(),
        };
        let table = o2jam_file::AvatarItemTable {
            rows: vec![
                row(200, 28, 1, 0),
                row(195, 28, 11, 2),
                row(190, 28, 1, 1),
                row(180, 28, 12, 2),
                row(175, 28, 0, 2),
                row(170, 27, 5, 2),
                row(160, 29, 5, 2),
            ],
        };
        let boy_ids: Vec<u32> = exe_new_arrivals_goods(&table, 0)
            .iter()
            .map(|good| good.item_id)
            .collect();
        let girl_ids: Vec<u32> = exe_new_arrivals_goods(&table, 1)
            .iter()
            .map(|good| good.item_id)
            .collect();
        assert_eq!(boy_ids, vec![200, 195]);
        assert_eq!(girl_ids, vec![195, 190]);

        let mut board = ShopState::default();
        board.stage_exe_catalog(&table);
        board.enter_side(0);
        assert_eq!(board.visible_goods().len(), 2);
        assert_eq!(board.visible_goods()[0].item_id, 200);
        assert_eq!(board.visible_goods()[1].item_id, 195);
        board.enter_side(1);
        assert_eq!(board.visible_goods().len(), 2);
        assert_eq!(board.visible_goods()[0].item_id, 195);
        assert_eq!(board.visible_goods()[1].item_id, 190);
    }

    /// Exe `FUN_00498bc0` (file `0x498bc0`) writes the pressed tab into
    /// state `+0x58`, resets `+0x59` to zero and both face flags, then
    /// rebuilds the goods vector through `FUN_0049ead0` (file
    /// `0x9ead0`) from `DAT_00648530[tab][0]` (the first column, that
    /// submenu reset selects). It sends no wire frame; the filter is
    /// local (no request to answer). Fresh batch evidence
    /// `ev_1a0656ec…bcfd23` (exe SHA-256 `83a04541…72c823b`): the
    /// tab arm stores `code - 0x1420100a` at `+0x58` clamped to 4,
    /// zeroes `+0x59`, `+0x168` and `+0x144`, and calls
    /// `FUN_0049ead0`; the rebuild reads the `[submenu][category]`
    /// word and zeroes the row offset `+0x78` before repainting.
    /// Seam suffices: the category filter is pure staged-catalog
    /// logic; the live press chain is the tier-3 shop legs over the
    /// same `SelectCategory` action.
    #[test]
    fn category_tab_filters_the_catalog_and_resets_the_offset() {
        assert_eq!(
            SHOP_TAB_CATEGORY_BYTES,
            [0x1d, 0x13, 0x0b, 0x06, 0x10],
            "the first column of DAT_00648530, one category byte per tab"
        );
        let mut board = ShopState::default();
        board.set_catalog(&mixed_catalog());
        board.stage_scroll_spans(shipped_scroll_spans());
        board.selected_submenu = Some(SHOP_SUBMENU_FIRST_CODE + 1);
        board.apply_action(ShopAction::ItemNext, &[]);
        assert_eq!(board.scroll_snapshot().row_offset, 2);

        assert!(!board.apply_action(ShopAction::SelectCategory(1), &[]));
        assert_eq!(
            board.selected_submenu(),
            None,
            "a tab press resets the submenu word +0x59 to zero"
        );
        assert_eq!(board.category(), Some(1));
        assert_eq!(
            board.scroll_snapshot().row_offset,
            0,
            "a tab press starts the category at row one"
        );
        assert_eq!(visible_ids(&board), vec![5, 6, 7, 8]);
        assert_eq!(board.list_pages(), 1);

        board.apply_action(ShopAction::SelectCategory(3), &[]);
        assert_eq!(board.category(), Some(3));
        assert_eq!(visible_ids(&board), vec![13, 14, 15, 16]);

        board.apply_action(ShopAction::SelectCategory(0), &[]);
        assert_eq!(board.category(), Some(0));
        assert_eq!(visible_ids(&board), vec![1, 2, 3, 4]);

        board.apply_action(ShopAction::SelectCategory(2), &[]);
        assert_eq!(board.category(), Some(2));
        assert_eq!(visible_ids(&board), vec![9, 10, 11, 12]);

        board.apply_action(ShopAction::SelectCategory(4), &[]);
        assert_eq!(board.category(), Some(4));
        assert_eq!(visible_ids(&board), vec![17, 18, 19, 20]);
    }

    /// Exe `FUN_0049ee90` clears every row cell when the rebuilt vector
    /// is empty. The painted empty state is a lit tab over blank row
    /// cells, not a stale page and not a `0/0` pager.
    /// Seam suffices: pure staged-catalog state.
    #[test]
    fn empty_category_tab_holds_the_first_row_with_blank_rows() {
        let mut board = ShopState::default();
        board.set_catalog(&catalog_with_submenu(8, 0x06, 1));
        board.apply_action(ShopAction::SelectCategory(4), &[]);
        assert_eq!(board.category(), Some(4));
        assert!(board.visible_goods().is_empty());
        assert_eq!(board.scroll_snapshot().row_offset, 0);
        assert_eq!(board.list_pages(), 1);
        // An empty vector stages `+0xbc = 1`, below the authored span,
        // so the step double is zero and the arrow press is inert: both
        // ends ink nothing, exactly like the exe's cleared cells.
        assert!(!board.apply_action(ShopAction::ItemNext, &[]));
        assert_eq!(
            board.scroll_snapshot().row_offset,
            0,
            "an empty list has no range"
        );
        assert!(board.visible_goods().is_empty());
    }

    /// Cart-row arm `0x1401b076..0x1401b07a` (`FUN_00499760`, file
    /// `0x99760`): the press erases the record at `page * 5 + slot`
    /// (`FUN_0053b9b0`, VA `0x53b9b0`), a row whose key the writer
    /// cleared evicts nothing, and the totals resum over what is left
    /// (`FUN_0053c050`, VA `0x53c050`).
    /// Seam suffices: the erase is a pure window over the staged cart
    /// vector with no runtime caller beyond the click arm.
    #[test]
    fn cart_row_press_erases_the_record_at_the_page_relative_slot() {
        let mut board = ShopState::default();
        board.set_catalog(&catalog(20, 0x1d));
        for item_id in 1..=8 {
            board.cart_push(item_id);
        }
        board.shop_cart_page = 1;

        assert!(!board.apply_action(ShopAction::RemoveCartRow(2), &[]));
        assert_eq!(board.cart(), vec![1, 2, 3, 4, 5, 6, 7]);

        // An empty row carries the cleared key: nothing is erased.
        assert!(!board.apply_action(ShopAction::RemoveCartRow(4), &[]));
        assert_eq!(board.cart(), vec![1, 2, 3, 4, 5, 6, 7]);

        // Five records leave one page, so the page cannot stand at 1.
        board.apply_action(ShopAction::RemoveCartRow(0), &[]);
        board.apply_action(ShopAction::RemoveCartRow(0), &[]);
        assert_eq!(board.cart(), vec![1, 2, 3, 4, 5]);
        assert_eq!(board.shop_cart_page, 0);
    }

    /// One row per purchase class `+0xd`: gem only (1), cash only (2),
    /// both (3), neither (0).
    fn class_catalog() -> o2jam_file::AvatarItemTable {
        o2jam_file::AvatarItemTable {
            rows: [
                (1u8, 9_500u32, 0u32),
                (2, 0, 4_500),
                (3, 3_000, 300),
                (0, 0, 0),
            ]
            .into_iter()
            .enumerate()
            .map(|(index, (class, gem, won))| AvatarItemRow {
                item_id: u32::try_from(index + 1).expect("fixture id fits u32"),
                item_type: 0x13 | (1 << 8),
                price: gem,
                params: [0, won, 0, 0],
                flags: (class, 0),
                name: format!("Good{}", index + 1),
                description: String::new(),
                sprites: Vec::new(),
            })
            .collect(),
        }
    }

    /// The row pick stages what the catalog class `+0xd` allows.
    /// Arm: `FUN_00499760` VA `0x49aa05` / file `0x9aa05` reads the
    /// class at VA `0x49ab0f` / file `0x9ab0f`; class 3 posts the
    /// type-`0x11` notice (push at VA `0x49ab47` / file `0x9ab47`) and returns
    /// at VA `0x49ab54`; class 2 adds currency `0x43` (VA `0x49ad15` /
    /// file `0x9ad15`) and class 1 currency `0x47` (VA `0x49ad45` /
    /// file `0x9ad45`) through `FUN_0053ad10`, which no class-0 row
    /// ever reaches (both add calls sit inside the class 1/2 arms).
    /// Seam suffices here: the class-3 live chain (row pick, mount,
    /// button press) is covered by the tier-3 leg
    /// `tier3_live_itemshop_class3_row_pick_mounts_the_add_sheet_from_boot`;
    /// this guard pins the class decision itself against a four-row
    /// fixture, which no shipped page is guaranteed to show.
    #[test]
    fn row_pick_stages_the_cart_record_the_catalog_class_allows() {
        let mut board = ShopState::default();
        board.set_catalog(&class_catalog());
        let goods = board.visible_goods();
        assert_eq!(
            CartRecord::from_good(&goods[0]),
            CartRecord {
                item_id: 1,
                kind: 0,
                currency: CartCurrency::Gem,
                won_price: 0,
                gem_price: 9_500,
                name: "Good1".to_owned(),
            },
            "a gem-only row fills the record's gem word"
        );
        assert_eq!(
            CartRecord::from_good(&goods[1]),
            CartRecord {
                item_id: 2,
                kind: 0,
                currency: CartCurrency::Won,
                won_price: 4_500,
                gem_price: 0,
                name: "Good2".to_owned(),
            },
            "a cash-only row fills the record's won word"
        );

        assert!(!board.apply_action(ShopAction::ToggleRow(0), &[]));
        assert!(!board.apply_action(ShopAction::ToggleRow(1), &[]));
        assert_eq!(board.cart(), vec![1, 2], "one record per priced pick");

        assert!(!board.apply_action(ShopAction::ToggleRow(2), &[]));
        assert_eq!(
            board.cart(),
            vec![1, 2],
            "a both-price row opens the sheet instead of adding"
        );
        assert_eq!(
            board.chrome_notice(),
            Some(ShopChromeNotice::AddSheet(3)),
            "the row pick posts the sheet notice with the row's item word"
        );

        assert!(!board.apply_action(ShopAction::ToggleRow(3), &[]));
        assert_eq!(board.cart(), vec![1, 2], "an unpriced row adds nothing");

        // The class-3 arm returns before the ten-record ceiling, so a
        // full cart still opens the sheet; an ordinary pick on that cart
        // adds nothing.
        for _ in 0..SHOP_KIND0_CART_LIMIT {
            board.apply_action(ShopAction::ToggleRow(0), &[]);
        }
        assert_eq!(
            board.shop_cart.len(),
            SHOP_KIND0_CART_LIMIT,
            "ten kind-0 records fill the cart"
        );
        board.chrome_notice = None;
        board.apply_action(ShopAction::ToggleRow(0), &[]);
        assert_eq!(
            board.shop_cart.len(),
            SHOP_KIND0_CART_LIMIT,
            "the eleventh ordinary pick is refused"
        );
        board.apply_action(ShopAction::ToggleRow(2), &[]);
        assert_eq!(
            board.chrome_notice(),
            Some(ShopChromeNotice::AddSheet(3)),
            "a both-price pick opens the sheet even on a full cart"
        );
        board.apply_action(ShopAction::ToggleRow(2), &[]);
        assert_eq!(
            board.chrome_notice(),
            Some(ShopChromeNotice::AddSheet(3)),
            "a both-price pick opens the sheet even on a full cart"
        );
    }

    /// The modal pump turns the staged type-`0x11` notice into one
    /// sheet, and a button press consumes both.
    ///
    /// Exe: `FUN_00476330` (VA `0x476330`) dispatches a queued notice
    /// only when its code differs from the mounted dialog's own code at
    /// `manager + 0x178` (compare at VA `0x4766a2`), and type `0x11`
    /// maps to the `CDShoppingBagAdd` block at VA `0x476d5c` (constructor
    /// call VA `0x476d8e`). The close case 27 (type `0x64`, VA
    /// `0x47748f`) drops the queued record and pops the dialog. Evidence
    /// `ev_9264052a8ecedc72184bd8cef9643d69e5de0ed7799935727cff36eba945320e`,
    /// `ev_08427f7b400ad277d9586d7050843dcccb268a73e36e0901a035d824f2f0058a`,
    /// `ev_ee51fc4d7380e20be06273aaf3c2777198ed1b3be2f94dccd695681d71953287`.
    /// Seam suffices: the live chain from boot is the tier-3 leg
    /// `tier3_live_itemshop_class3_row_pick_mounts_the_add_sheet_from_boot`;
    /// this guard pins the one-sheet-per-notice rule and the press's
    /// two effects (close plus record decision) without game data.
    #[test]
    fn add_sheet_mounts_once_per_notice_code_and_closes_on_the_next_press() {
        let mut board = ShopState::default();
        board.set_catalog(&class_catalog());
        assert_eq!(board.add_sheet(), None, "nothing mounts before a notice");

        board.apply_action(ShopAction::ToggleRow(2), &[]);
        assert!(
            board.pump_add_sheet(),
            "the class-3 notice mounts the sheet"
        );
        assert_eq!(
            board.add_sheet().map(ShopAddSheet::item_id),
            Some(3),
            "the sheet shows the item the notice carried"
        );
        assert!(
            !board.pump_add_sheet(),
            "a second pass over the same notice does not restack the sheet"
        );
        assert_eq!(board.add_sheet().map(ShopAddSheet::item_id), Some(3));

        assert!(!board.press_add_sheet(ShopAddSheetButton::Cancel));
        assert_eq!(board.add_sheet(), None, "cancel closes the sheet");
        assert_eq!(
            board.chrome_notice(),
            None,
            "the close consumes the queued notice"
        );
        assert!(
            !board.pump_add_sheet(),
            "a consumed notice cannot remount the sheet"
        );
    }

    /// Each button adds the record its mode picks, and cancel adds
    /// nothing.
    ///
    /// Exe: `FUN_0045da70` (VA `0x45da70`) forwards modes 2 / 3 / 0 and
    /// `FUN_0049c960`'s `(0x11, 0x18)` arm adds currency `'G'` for mode
    /// 2 and `'C'` for mode 3 through `FUN_0053ad10`, matching neither
    /// branch for mode 0 (evidence `ev_13d4a69d…`). The helper copies
    /// both catalog words into the 0x118-byte record, so the buttons
    /// differ only in the record's currency byte and therefore in the
    /// total cell that grows.
    /// Seam suffices: the live chain from boot is the tier-3 legs
    /// `tier3_live_itemshop_add_sheet_gem_button_adds_a_gem_record_from_boot`
    /// and `..._cash_button_...`; this guard pins the mode mapping on a
    /// fixture whose row carries both price words.
    #[test]
    fn add_sheet_buttons_add_their_pinned_currency_and_cancel_adds_nothing() {
        let mounted = || {
            let mut board = ShopState::default();
            board.set_catalog(&class_catalog());
            board.apply_action(ShopAction::ToggleRow(2), &[]);
            assert!(board.pump_add_sheet());
            board
        };

        let mut gem = mounted();
        assert!(gem.press_add_sheet(ShopAddSheetButton::Gem));
        assert_eq!(gem.cart(), vec![3], "the gem button adds one record");
        assert_eq!(
            (gem.cart_gem_total(), gem.cart_total()),
            (3_000, 0),
            "the gem button sums the row's gem word"
        );
        assert!(gem.cart_face_open(), "the arm sets the cart face `+0x8cd`");

        let mut cash = mounted();
        assert!(cash.press_add_sheet(ShopAddSheetButton::Cash));
        assert_eq!(cash.cart(), vec![3]);
        assert_eq!(
            (cash.cart_gem_total(), cash.cart_total()),
            (0, 300),
            "the cash button sums the row's won word"
        );

        let mut cancel = mounted();
        assert!(!cancel.press_add_sheet(ShopAddSheetButton::Cancel));
        assert!(cancel.cart().is_empty(), "mode 0 matches no add branch");
        assert_eq!(cancel.add_sheet(), None);
    }
}
