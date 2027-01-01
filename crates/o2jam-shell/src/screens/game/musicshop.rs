//! Song-shop songs, sorts, pages, and the fetched flag board
//! behind the music-shop side screen (#139 cluster 4).

use std::cmp::Ordering;
use std::collections::HashMap;

use o2jam_file::{InstalledMusic, OjnListEntry, OjnMidParamEntry, OjnMidTagEntry};
use o2jam_net::play::{MusicListAnswer, MusicListEntry};

use super::super::side::{
    lanking_page_window, lanking_songs, music_shop_checkout_decision, music_shop_rank_header_key,
    music_shop_rows, shop_page_count, song_installed, sort_lanking_songs, CheckoutMode,
    LankingSong, LankingSort, MusicShopAction, MusicShopBagTotals, MusicShopCheckoutDecision,
    MusicShopCheckoutGate, MusicShopFace, MusicShopGenreFilter, MusicShopMessengerState,
    MusicShopNotice, MusicShopPrice, MusicShopRow, OwnedSort, WalletState, MSHOP_BAG_GEM_CODE,
    MSHOP_BAG_WON_CODE, MSHOP_BPM_SORT_CODE, MSHOP_BUYITEM_INVOKE_CODE, MSHOP_CART_BUY_CODE,
    MSHOP_CART_ROWS, MSHOP_CASHFILLUP_NOTICE_ID, MSHOP_CASH_FILLUP_CODE, MSHOP_DIFF_SORT_CODE,
    MSHOP_DOWN_CANCEL_CODE, MSHOP_ENTRY_BOARD_SONG_IDS, MSHOP_EX_FIRST_CODE, MSHOP_GIFT_CODE,
    MSHOP_MUSICDELETE_CODE, MSHOP_OWNED_ROWS, MSHOP_RANK_HEADER_COUNT,
    MSHOP_RANK_HEADER_FIRST_CODE, MSHOP_SEARCH_CODE, MSHOP_SONG_ROWS, MSHOP_TIER_COUNT,
    MSHOP_TITLE_SORT_CODE, SHOP_MESSENGER_NOTICE_CONTROL,
};

/// Five-row cap on the marked owned board (`FUN_004cd310`, state
/// `+0x450 > 4` stops marking).
const MSHOP_OWNED_SELECT_CAP: usize = 5;

/// One result of a music-shop control press. The board owns the
/// state change; the caller owns the staged download queue. Payment
/// and purchase frames belong to the checkout ladder and the reply
/// replay, never to a board press (P2 pin).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MusicShopEffect {
    /// No caller-side effect.
    None,
    /// Hand these owned song ids to the staged download engine.
    StartDownloads(Vec<u16>),
    /// A confirmed DOWN_CANCEL dropped the queued fetches.
    CancelDownloads,
}

/// One owned-list row: a 4031 song id, its catalog title, the local
/// chart bit, and this page's check mark. The two per-row properties
/// are pinned; their exact sprite faces stay OPEN (no mixed-state
/// capture yet), so the shell names them by control role.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedRow {
    /// Song id from the fetched 4031 list.
    pub song_id: u16,
    /// Catalog title, or the bare id when no catalog row joined.
    pub title: String,
    /// Local `o2ma<id>.ojn` chart present (bit `0x8`, §1).
    pub installed: bool,
    /// This row's check mark on the visible owned page.
    pub marked: bool,
    /// Colour-label tier slot (OJNList table-5 bucket, `category - 1`:
    /// 0 GOLD … 4 SILVER) selecting this row's `MShop_MMY_Color` face;
    /// `None` when no label table is staged, so the tag keeps the
    /// stored gold face.
    pub label_slot: Option<usize>,
}

/// Exe's five-song selection cap (`FUN_004cdca0`, VA `0x64a7d8`).
const MAX_SELECTED_SONGS: usize = 5;
/// Exe's ten-entry shopping-bag cap (row-buy notice at VA `0x64a5f0`).
const MAX_BAG_SONGS: usize = 10;

/// Song-shop songs, sorts, pages, and the fetched flag board behind
/// the music-shop side screen (#139 cluster 4: the Data Clump of all
/// six `music_shop_*` fields). Pure board state — no side dispatch,
/// paint, or wire queue — so the board reads without touching the
/// `ScreenGame` God class. `ScreenGame` keeps thin delegates under
/// the same names, so the click seam and the snapshot surface never
/// change. Row and cart commits still queue on the outbox (cluster
/// 1): `apply_action` only reports them, the caller queues the
/// pinned 5010 send.
#[derive(Default)]
pub(crate) struct MusicShopState {
    /// Song-shop catalog (`OJNList.dat` order, owned copies; see
    /// [`super::ScreenGame::set_music_shop_catalog`]).
    pub(crate) music_shop_songs: Vec<LankingSong>,
    /// Active song-shop sort (`None`: catalog order until a sort
    /// button answers; directions ASSUMED ascending).
    pub(crate) music_shop_sort: Option<LankingSort>,
    /// Song-list page (five rows per page, the staged `MS_EX` hit
    /// areas).
    pub(crate) music_shop_page: usize,
    /// Fetched song flags (`GetMusicList` 4031 answer) staged
    /// behind the scripted-stub seam: the shell proves the rows,
    /// the wire ride stays ASSUMED until a live gateway replay.
    pub(crate) music_shop_board: Option<MusicListAnswer>,
    /// Last picked `MS_EX` row on the visible page. The exe press
    /// frame is unpinned (`E-T`); this is client-only chrome over the
    /// staged row rect, never a wire or ownership claim (#526).
    pub(crate) music_shop_selected_row: Option<usize>,
    /// Checked song-shop cart ids in pick order (the `MS_EX` row
    /// selection behind the cart `BUYITEM` commit).
    pub(crate) music_shop_cart: Vec<u32>,
    /// Bag item code chosen by each row buy's price field
    /// (`FUN_0053ad10(1, id, 0x43/0x47)`, #833).
    pub(crate) music_shop_bag_item_codes: HashMap<u32, u16>,
    /// BUYITEM control invoked through the state vtable by the last
    /// successful row add (`0x1A20005F` per #833; never hit-tested).
    pub(crate) music_shop_buyitem_invoked: Option<u32>,
    /// Cart-list page (five rows per page, the staged music-cart
    /// `CART_EX` slots).
    pub(crate) music_shop_cart_page: usize,
    /// Cart-face flag `+0x4e8` (`in_ECX[0x13a]`): the MS_EX row select
    /// and buy arms set it to one; the cart pager arms read it before
    /// stepping (`FUN_004c7f70` cases `0x1a20005e/5f`, VA `0x4c7f70`,
    /// evidence `ev_01758c076be9b7b6bcaf0ffa4ca4b24858d584085de0dab62bf3f717f254a59a`).
    pub(crate) music_shop_cart_flag: bool,
    /// Per-song gem/won prices from `OJNList.dat` table 3
    /// (`param_b`/`param_a`); the boot stages them once with the
    /// catalog, and a table without a song leaves its cells blank.
    pub(crate) music_shop_prices: HashMap<u32, MusicShopPrice>,
    /// Last pressed TOP100 board-chrome control code (`None` until a
    /// press). The qualified exe frame shows no ranking board, so
    /// this marks a client-only press inside the staged rect — never
    /// a standing, a sort, or a wire request (#408).
    pub(crate) music_shop_top100_pressed: Option<u32>,
    /// Pressed rank-table header (`0x1A20007E..83`, exe state `+0x538`).
    /// The six rank vectors and their 5011 wire source are unpinned; only
    /// the selector and the search/page reset are recorded (#828).
    pub(crate) music_shop_rank_key: Option<u32>,
    /// Last staged song-shop preview plate control code. The exe
    /// clears `0x1A200003`/`0x1A500002` on a page turn; our shell has
    /// no live producer for those art plates, so this records the
    /// staged code and only pins the clearing arm (#814).
    pub(crate) music_shop_preview_plate: Option<u32>,
    /// Active color filter. `NEW` is enabled at entry
    /// (`FUN_004c6d70`); a filter press resets the song page and
    /// stages the box-line frame at `filter index + 1` (#813).
    pub(crate) music_shop_genre_filter: MusicShopGenreFilter,
    /// Catalog ids in each labelled tier bucket, staged from OJNList.dat
    /// table 5. The exe keeps 0x1b4-stride vectors at state `+0x1c4`
    /// onwards; `FUN_004d3cc0` pages and `FUN_004d4b10` fills five rows
    /// from the vector chosen by state `+0x14e`. `None` means no labels
    /// were staged, so the old catalog order stays visible (#1210).
    pub(crate) music_shop_tier_songs: Option<[Vec<u32>; MSHOP_TIER_COUNT]>,
    /// Search-result flag (exe state `+0x88`). A filter press clears
    /// it; the SEARCH arm sets it on a successful match (#815).
    pub(crate) music_shop_search_active: bool,
    /// Text in the staged `0x1A30007B` edit. Typed characters go
    /// here while the music-shop side owns the keyboard (#815).
    pub(crate) music_shop_search_draft: String,
    /// Last committed query (exe state `+0x95`); an empty or equal
    /// draft posts the prompt instead of searching again.
    pub(crate) music_shop_search_query: Option<String>,
    /// Catalog song ids whose lowercased title contains the query.
    pub(crate) music_shop_search_hits: Vec<u32>,
    /// Lines staged for the lightboard tooltip. The exe takes a
    /// vector of 0x1C-byte line records; their source is OPEN, so
    /// this seam holds the text and the painter owns presentation
    /// (#819).
    pub(crate) music_shop_tooltip_lines: Vec<String>,
    /// Notice id posted by CASHFILLUP when the exe's web helper claims
    /// a code-0 entry (zero return from `FUN_00556680(0)`). Its text
    /// stays OPEN (#836/#528).
    pub(crate) music_shop_cashfillup_notice_id: Option<u16>,
    /// Branch behind the two MESSENGER notices. The exe reads globals
    /// at `0x7684d8`; no wire writer or fixture is pinned, so callers
    /// stage it (#829).
    pub(crate) music_shop_messenger_state: MusicShopMessengerState,
    /// Owned face selected by the two tab images (`0x1A600076/77`).
    /// The exe's two flag writes are pinned; the meaning of the flag
    /// beyond the tab names stays OPEN (no visibility frame captured).
    pub(crate) music_shop_face: MusicShopFace,
    /// Local `Music\` scan (§1); `None` means no local knowledge, so
    /// no installed mark is invented from the 4031 flag list.
    pub(crate) music_shop_installed: Option<InstalledMusic>,
    /// Check marks of the twelve owned rows on this page. The exe
    /// keeps a twelve-column per-page mark table; presses toggle one
    /// cell (`FUN_004cdca0`).
    pub(crate) music_shop_owned_marks: [bool; MSHOP_OWNED_ROWS],
    /// Visible owned-list page (twelve ids per page, exe state
    /// `+0x25`). The MYALL pager wraps left, clamps right, and is
    /// gated while a download stands (#817).
    pub(crate) music_shop_owned_page: usize,
    /// Active owned-list sort key and its per-key direction word
    /// (exe `state+0x370 + index*4`, P1 pin). Every header press
    /// flips its own word, including when the key changes.
    pub(crate) music_shop_owned_sort: Option<OwnedSort>,
    pub(crate) music_shop_owned_sort_descending: [bool; 3],
    /// Six rank-header direction words (exe `state+0x194 + index*4`).
    /// Each of `0x1A20007E..83` flips its own word on every press, and
    /// `FUN_004d5720` (VA `0x4d5720`) reads it to pick its comparator;
    /// the tier arm of `FUN_004c7f70` wipes all six to zero. The initial
    /// values are config-sourced in the exe and stay OPEN here
    /// (`FUN_004d6930(0)` is not decoded).
    pub(crate) music_shop_rank_sort_descending: [bool; MSHOP_RANK_HEADER_COUNT],
    /// Standing notice and the staged control code whose rect hosts
    /// it. The exe posts these strings through its notice helper;
    /// the host rect is ours-by-design chrome over the bnd layout.
    pub(crate) music_shop_notice: Option<(MusicShopNotice, u32)>,
    /// Last SELECTALL toggle (`None` until the first press). The exe
    /// flips a state word and walks both boards; which value is
    /// "all" is OPEN, so the shell records the observed toggle.
    pub(crate) music_shop_select_all: Option<bool>,
    /// A shop-initiated transfer stands. The exe reads its handle at
    /// `state+0x58` (`FUN_004f7a10`); the queue itself lives in the
    /// session's staged engine, so this only marks ownership.
    pub(crate) music_shop_download_active: bool,
    /// Songs completed by that transfer. The worker advances the
    /// visible index at `0x77a868+0x9c` once per finished song.
    pub(crate) music_shop_download_index: usize,
    /// Payment mode word at state `+0x14D`: BUYITEM writes 1 and
    /// GIFTITEM writes 2 before the virtual 5015 send (#834). Unlike
    /// the item shop's `+0x969`, this word lives on the music-shop
    /// state object.
    pub(crate) music_shop_payment_mode: Option<CheckoutMode>,
    /// Web-busy gate from `FUN_00556680(0)`; a busy result ends both
    /// payment arms before any comparison (#834).
    pub(crate) music_shop_checkout_gate: MusicShopCheckoutGate,
}

impl MusicShopState {
    /// Stage the song-shop catalog (`OJNList.dat` order, owned
    /// copies so the board outlives the parse borrow). Resets sort
    /// and pages.
    pub(crate) fn set_catalog(&mut self, entries: &[OjnListEntry<'_>]) {
        self.music_shop_songs = lanking_songs(entries);
        self.music_shop_sort = None;
        self.music_shop_page = 0;
        self.music_shop_cart_page = 0;
        self.music_shop_selected_row = None;
        self.music_shop_top100_pressed = None;
        self.music_shop_rank_key = None;
        self.music_shop_tier_songs = None;
        self.music_shop_search_active = false;
        self.music_shop_search_hits.clear();
    }

    /// Stage the local `Music\` scan (§1) behind the shop. The
    /// server's 4031 flags never write this bit: only a chart file
    /// the client can play does.
    pub(crate) fn set_installed(&mut self, installed: Option<&InstalledMusic>) {
        self.music_shop_installed = installed.cloned();
    }

    /// Stage the MESSENGER branch whose pinned notice a press posts
    /// (#829). The default is the connection-lost branch.
    pub(crate) fn set_messenger_state(&mut self, state: MusicShopMessengerState) {
        self.music_shop_messenger_state = state;
    }

    /// Stage the fetched song flags (`GetMusicList` 4031 answer).
    /// Resets the song-list page.
    pub(crate) fn stage_board(&mut self, answer: MusicListAnswer) {
        self.music_shop_board = Some(answer);
        self.music_shop_page = 0;
        self.music_shop_owned_page = 0;
        self.music_shop_owned_marks = [false; MSHOP_OWNED_ROWS];
        self.music_shop_owned_sort = None;
        self.music_shop_owned_sort_descending = [false; 3];
    }

    /// Stage OJNList.dat table 5's five label buckets behind the tier
    /// buttons. The exe buckets catalog records by the `+0x194` label
    /// word (`FUN_004cc980`); category 1..=5 is GOLD/BLACK/BLUE/RED/SILVER
    /// (`docs/file-formats/ojn.md`). The vector's own order is a shell
    /// seam: catalog order here, not the exe's internal sort (#1210).
    pub(crate) fn stage_tier_labels(&mut self, labels: &[OjnMidTagEntry]) {
        let mut buckets: [Vec<u32>; MSHOP_TIER_COUNT] = std::array::from_fn(|_| Vec::new());
        for label in labels {
            let Some(slot) = o2jam_file::ojn_wheel_slot(label.category) else {
                continue;
            };
            if slot < MSHOP_TIER_COUNT
                && self
                    .music_shop_songs
                    .iter()
                    .any(|song| song.song_id == label.song_id)
            {
                buckets[slot].push(label.song_id);
            }
        }
        // An empty label set means the install gave us no buckets:
        // keep the old catalog order instead of blanking the board.
        let has_buckets = buckets.iter().any(|ids| !ids.is_empty());
        self.music_shop_tier_songs = has_buckets.then_some(buckets);
    }

    /// Stage the per-song price words from `OJNList.dat` table 3.
    /// `param_b` is the gem price and `param_a` the won price;
    /// songs the table omits have no price cells.
    pub(crate) fn stage_prices(&mut self, params: &[OjnMidParamEntry]) {
        self.music_shop_prices = params
            .iter()
            .map(|param| {
                (
                    param.song_id,
                    MusicShopPrice {
                        gem: param.param_b,
                        won: param.param_a,
                    },
                )
            })
            .collect();
    }

    /// Fold the 5011 acquired-song ids into the fetched-flags board:
    /// the reply carries the server-authoritative owned list (unlike
    /// the id-less 5001 item reply), so each id joins the 4031
    /// entries and its row paints OWNED. Without a staged 4031 board
    /// the ids seed one with the free flag cleared — no free flag is
    /// invented. Merged rows carry zeroed note counts: nothing reads
    /// them, only ids feed the owned check.
    pub(crate) fn fold_purchased_songs(&mut self, song_ids: &[u16]) {
        let board = self.music_shop_board.get_or_insert(MusicListAnswer {
            entries: Vec::new(),
            free_music: false,
        });
        for song_id in song_ids {
            if !board.entries.iter().any(|entry| entry.id == *song_id) {
                board.entries.push(MusicListEntry {
                    id: *song_id,
                    notes_ex: 0,
                    notes_nx: 0,
                    notes_hx: 0,
                });
            }
        }
    }

    /// Active song-shop sort (`None`: catalog order).
    pub(crate) fn sort(&self) -> Option<LankingSort> {
        self.music_shop_sort
    }

    /// Song-list page (five rows per page).
    pub(crate) fn page(&self) -> usize {
        self.music_shop_page
    }

    /// Cart-list page (five rows per page).
    pub(crate) fn cart_page(&self) -> usize {
        self.music_shop_cart_page
    }

    /// Last picked row on the visible page, if any.
    pub(crate) fn selected_row(&self) -> Option<usize> {
        self.music_shop_selected_row
    }

    /// Completed-song index of the shop transfer (0 before the first
    /// completion). Paired with the queue length by the caller.
    pub(crate) fn download_index(&self) -> usize {
        self.music_shop_download_index
    }

    /// Whether a shop-initiated transfer owns the download panel.
    pub(crate) fn is_download_active(&self) -> bool {
        self.music_shop_download_active
    }

    /// Advance the visible row readout once per finished transfer.
    pub(crate) fn note_download_completion(&mut self, count: usize) {
        if self.music_shop_download_active {
            self.music_shop_download_index = self.music_shop_download_index.saturating_add(count);
        }
    }

    /// Payment mode word written by the last approved BUYITEM/GIFTITEM
    /// press (state `+0x14D`).
    pub(crate) fn payment_mode(&self) -> Option<CheckoutMode> {
        self.music_shop_payment_mode
    }

    /// Stage the web-busy gate read before the payment comparisons.
    pub(crate) fn stage_payment_web_busy(&mut self, busy: bool) {
        self.music_shop_checkout_gate.web_busy = busy;
    }

    /// Bag totals the exe compares with the three cash globals and the
    /// gem global. Unstaged prices leave the matching total unknown,
    /// never a zero the exe did not read.
    fn bag_totals(&self) -> MusicShopBagTotals {
        let mut cash = Some(0u32);
        let mut gem = Some(0u32);
        for (song_id, code) in &self.music_shop_bag_item_codes {
            let Some(price) = self.music_shop_prices.get(song_id) else {
                cash = if *code == MSHOP_BAG_WON_CODE {
                    None
                } else {
                    cash
                };
                gem = if *code == MSHOP_BAG_GEM_CODE {
                    None
                } else {
                    gem
                };
                continue;
            };
            match *code {
                MSHOP_BAG_WON_CODE => cash = cash.map(|sum| sum.saturating_add(price.won)),
                MSHOP_BAG_GEM_CODE => gem = gem.map(|sum| sum.saturating_add(price.gem)),
                _ => {}
            }
        }
        MusicShopBagTotals { cash, gem }
    }

    /// Control whose staged rect hosts a shortfall notice. The exe
    /// posts the cash word on CASHFILLUP (`0x1A200009`) and the gem
    /// word on the pressed control (`ev_26ac6479…`).
    fn checkout_notice_host(notice: MusicShopNotice, mode: CheckoutMode) -> u32 {
        match (notice, mode) {
            (MusicShopNotice::InsufficientCash, _) => MSHOP_CASH_FILLUP_CODE,
            (MusicShopNotice::InsufficientGem, CheckoutMode::Buy) => MSHOP_CART_BUY_CODE,
            (MusicShopNotice::InsufficientGem, CheckoutMode::Gift) => MSHOP_GIFT_CODE,
            // Other notices are posted by other arms, never here.
            _ => MSHOP_CART_BUY_CODE,
        }
    }

    /// Apply the BUYITEM/GIFTITEM ladder and report whether the caller
    /// must queue the empty 5015. A refused press only posts its
    /// pinned notice; the mode word is written on approval alone.
    pub(crate) fn approve_checkout(&mut self, mode: CheckoutMode, wallet: &WalletState) -> bool {
        let totals = self.bag_totals();
        let gate = MusicShopCheckoutGate {
            bag_count: self.bag_count(),
            ..self.music_shop_checkout_gate
        };
        match music_shop_checkout_decision(&totals, wallet, &gate, mode) {
            MusicShopCheckoutDecision::Approved(approved) => {
                self.music_shop_payment_mode = Some(approved);
                true
            }
            MusicShopCheckoutDecision::Notice(notice) => {
                let host = Self::checkout_notice_host(notice, mode);
                self.post_notice(notice, host);
                false
            }
            MusicShopCheckoutDecision::Silent | MusicShopCheckoutDecision::Unpinned => false,
        }
    }

    /// Last SELECTALL toggle, if the control was pressed.
    pub(crate) fn select_all(&self) -> Option<bool> {
        self.music_shop_select_all
    }

    /// Standing shop notice, if any, with its staging code.
    pub(crate) fn notice(&self) -> Option<(MusicShopNotice, u32)> {
        self.music_shop_notice
    }

    /// Post one notice against a staged control rect. A later notice
    /// replaces the standing one; the next board press dismisses it.
    pub(crate) fn post_notice(&mut self, notice: MusicShopNotice, code: u32) {
        self.music_shop_notice = Some((notice, code));
    }

    /// Owned-list page count (at least one, like the song pager).
    pub(crate) fn owned_pages(&self) -> usize {
        self.music_shop_board.as_ref().map_or(1, |board| {
            shop_page_count(board.entries.len(), MSHOP_OWNED_ROWS)
        })
    }

    /// Visible owned-list page index.
    pub(crate) fn owned_page(&self) -> usize {
        self.music_shop_owned_page
    }

    /// Active owned-list sort key.
    pub(crate) fn owned_sort(&self) -> Option<OwnedSort> {
        self.music_shop_owned_sort
    }

    /// Direction of the active owned-list sort key.
    pub(crate) fn owned_sort_descending(&self) -> bool {
        self.music_shop_owned_sort
            .is_some_and(|sort| self.music_shop_owned_sort_descending[sort.index()])
    }

    /// Direction word of one rank header (`0x1A20007E..83`).
    pub(crate) fn rank_header_descending(&self, code: u32) -> bool {
        rank_header_index(code).is_some_and(|index| self.music_shop_rank_sort_descending[index])
    }

    /// Flip the direction word owned by one rank header press.
    fn flip_rank_header(&mut self, code: u32) {
        if let Some(index) = rank_header_index(code) {
            self.music_shop_rank_sort_descending[index] =
                !self.music_shop_rank_sort_descending[index];
        }
    }

    /// Wipe the six rank-header direction words back to zero. The tier
    /// arm of `FUN_004c7f70` (VA `0x4c9f8f`, file `0xc9f8f`) memsets
    /// `0x18` bytes at state `+0x194` (dword index `0x65`) before it
    /// rebuilds the rows, so every header restarts on its zero-word
    /// comparator (`FUN_004d5720`, VA `0x4d5720`).
    fn clear_rank_header_directions(&mut self) {
        self.music_shop_rank_sort_descending = [false; MSHOP_RANK_HEADER_COUNT];
    }

    /// Catalog title of one owned song id, or the bare id.
    fn owned_title(&self, song_id: u16) -> String {
        self.music_shop_songs
            .iter()
            .find(|song| song.song_id == u32::from(song_id))
            .map_or_else(|| song_id.to_string(), |song| song.title.clone())
    }

    /// Staged tier slot of one song's colour label (the bucket its id
    /// sits in); `None` when no label table is staged or the song has
    /// no bucket, so its tag keeps the stored face.
    fn label_slot_for(&self, song_id: u32) -> Option<usize> {
        let buckets = self.music_shop_tier_songs.as_ref()?;
        buckets.iter().position(|ids| ids.contains(&song_id))
    }

    /// Exe-backed compare for one owned header. Play time and
    /// download date have no staged value source, so their local
    /// fallback keys are id and installed bit respectively.
    fn compare_owned_entries(
        &self,
        sort: OwnedSort,
        first: &MusicListEntry,
        second: &MusicListEntry,
    ) -> Ordering {
        let order = match sort {
            OwnedSort::Title => self
                .owned_title(first.id)
                .to_lowercase()
                .cmp(&self.owned_title(second.id).to_lowercase())
                .then_with(|| first.id.cmp(&second.id)),
            OwnedSort::PlayTime => first.id.cmp(&second.id),
            OwnedSort::DownloadStatus => {
                song_installed(u32::from(first.id), self.music_shop_installed.as_ref())
                    .cmp(&song_installed(
                        u32::from(second.id),
                        self.music_shop_installed.as_ref(),
                    ))
                    .then_with(|| first.id.cmp(&second.id))
            }
        };
        if self.music_shop_owned_sort_descending[sort.index()] {
            order.reverse()
        } else {
            order
        }
    }

    /// Owned rows from the fetched 4031 ids joined to the catalog
    /// titles and the local chart scan, twelve at most on this page.
    pub(crate) fn owned_rows(&self) -> Vec<OwnedRow> {
        let Some(board) = self.music_shop_board.as_ref() else {
            return Vec::new();
        };
        let mut entries = board.entries.clone();
        if let Some(sort) = self.music_shop_owned_sort {
            entries.sort_by(|first, second| self.compare_owned_entries(sort, first, second));
        }
        let (start, end) =
            lanking_page_window(entries.len(), MSHOP_OWNED_ROWS, self.music_shop_owned_page);
        entries[start..end]
            .iter()
            .enumerate()
            .map(|(slot, entry)| OwnedRow {
                song_id: entry.id,
                title: self.owned_title(entry.id),
                installed: song_installed(u32::from(entry.id), self.music_shop_installed.as_ref()),
                marked: self.music_shop_owned_marks[slot],
                label_slot: self.label_slot_for(u32::from(entry.id)),
            })
            .collect()
    }

    /// Right-panel rows in the exe's entry order. The v3 pair pins
    /// twelve titles (BMP[3M] … the Platinum Waves[3M]); join them
    /// back to the staged catalog for the row text. This is the
    /// Download-face board, not the 4031 owned-id page (which the
    /// CART face keeps), and no server selector is invented (#878).
    pub(crate) fn entry_panel_rows(&self) -> Vec<OwnedRow> {
        MSHOP_ENTRY_BOARD_SONG_IDS
            .iter()
            .map(|&id| {
                let slot_id = u16::try_from(id).unwrap_or(u16::MAX);
                OwnedRow {
                    song_id: slot_id,
                    title: self.owned_title(slot_id),
                    installed: false,
                    marked: false,
                    label_slot: self.label_slot_for(id),
                }
            })
            .collect()
    }

    /// Owned face selected by the two tab images.
    pub(crate) fn face(&self) -> MusicShopFace {
        self.music_shop_face
    }

    /// Visible catalog length behind the pager digit frames (#814).
    pub(crate) fn catalog_len(&self) -> usize {
        self.music_shop_songs.len()
    }

    /// Last pressed TOP100 board-chrome control code, if any.
    pub(crate) fn top100_pressed(&self) -> Option<u32> {
        self.music_shop_top100_pressed
    }

    /// Rank-table header selected by the last press, if any (#828).
    pub(crate) fn rank_key(&self) -> Option<u32> {
        self.music_shop_rank_key
    }

    /// Stage the TOP100 entry state recorded by `FUN_004c6d70`: it
    /// looks up `0x1A20007D` and writes 0 into the control property at
    /// `+0x20` (setter `FUN_00409bd0`). A fresh entry therefore carries
    /// no press and no ranking board. The property's name and any
    /// nonzero writer stay OPEN; the qualified press frame pins no board
    /// content, so none is staged (#827).
    pub(crate) fn enter_music_shop(&mut self) {
        self.music_shop_top100_pressed = None;
    }

    /// Active color filter.
    pub(crate) fn genre_filter(&self) -> MusicShopGenreFilter {
        self.music_shop_genre_filter
    }

    /// Box-line frame staged by the active filter (one-based).
    pub(crate) fn frame_index(&self) -> u32 {
        self.music_shop_genre_filter.frame_index()
    }

    /// Whether the visible songs are a search result.
    pub(crate) fn search_active(&self) -> bool {
        self.music_shop_search_active
    }

    /// Current edit text.
    pub(crate) fn search_draft(&self) -> &str {
        &self.music_shop_search_draft
    }

    /// Marked title hits from the last successful search.
    pub(crate) fn search_hits(&self) -> &[u32] {
        &self.music_shop_search_hits
    }

    /// Type one non-control character into the search edit.
    pub(crate) fn push_search_char(&mut self, typed: char) {
        if !typed.is_control() {
            self.music_shop_search_draft.push(typed);
        }
    }

    /// Erase one character from the search edit.
    pub(crate) fn delete_search_char(&mut self) {
        self.music_shop_search_draft.pop();
    }

    /// Lines staged for the lightboard tooltip.
    pub(crate) fn tooltip_lines(&self) -> &[String] {
        &self.music_shop_tooltip_lines
    }

    /// Stage tooltip lines at the board seam; an empty slice keeps
    /// the exe's fallback banner.
    pub(crate) fn stage_tooltip_lines(&mut self, lines: &[&str]) {
        self.music_shop_tooltip_lines = lines.iter().map(|line| (*line).to_owned()).collect();
    }

    /// Standing CASHFILLUP notice id, if the button was pressed.
    pub(crate) fn cashfillup_notice_id(&self) -> Option<u16> {
        self.music_shop_cashfillup_notice_id
    }

    /// Stage the search flag at the board seam. The SEARCH arm owns
    /// it once that arm lands (#815).
    pub(crate) fn stage_search_active(&mut self, active: bool) {
        self.music_shop_search_active = active;
    }

    /// Last staged preview plate code, if any.
    pub(crate) fn preview_plate(&self) -> Option<u32> {
        self.music_shop_preview_plate
    }

    /// Stage a preview plate at the board seam. No live click arm
    /// stages one yet; the pinned behavior is the page-turn clear.
    pub(crate) fn stage_preview_plate(&mut self, code: u32) {
        self.music_shop_preview_plate = Some(code);
    }

    /// Drop the art a page turn makes stale: preview plate, picked
    /// row, and pressed rank key (exe `MSALL` arm, #814).
    fn clear_page_plates(&mut self) {
        self.music_shop_preview_plate = None;
        self.music_shop_selected_row = None;
        self.music_shop_top100_pressed = None;
    }

    /// Checked song-shop cart ids in pick order.
    pub(crate) fn cart(&self) -> Vec<u32> {
        self.music_shop_cart.clone()
    }

    /// Bag item code chosen for one row buy, if that song was added
    /// through the per-row buy rectangles (#833).
    pub(crate) fn bag_item_code(&self, song_id: u32) -> Option<u16> {
        self.music_shop_bag_item_codes.get(&song_id).copied()
    }

    /// BUYITEM code invoked by the last successful row add, if any.
    pub(crate) fn buyitem_invoked(&self) -> Option<u32> {
        self.music_shop_buyitem_invoked
    }

    /// Entries added through the row-buy arm. A row pick only stages
    /// the local cart, so it must not count against the exe's bag cap.
    pub(crate) fn bag_count(&self) -> usize {
        self.music_shop_bag_item_codes.len()
    }

    /// Stage one bag entry at the seam for restores and cap guards.
    /// Production reaches the same state through `BuyRow` only.
    pub(crate) fn stage_bag_song(&mut self, song_id: u32, gem: bool) {
        if !self.music_shop_cart.contains(&song_id) {
            self.music_shop_cart.push(song_id);
        }
        self.music_shop_cart_flag = true;
        self.music_shop_bag_item_codes
            .insert(song_id, Self::bag_code_for_price(gem));
    }

    fn bag_code_for_price(gem: bool) -> u16 {
        if gem {
            MSHOP_BAG_GEM_CODE
        } else {
            MSHOP_BAG_WON_CODE
        }
    }

    /// Drop the bag and every per-row price marker after a completed
    /// purchase; the caller's 5011 answer owns that transition.
    pub(crate) fn clear_cart(&mut self) {
        self.music_shop_cart.clear();
        self.music_shop_bag_item_codes.clear();
        self.music_shop_buyitem_invoked = None;
        self.music_shop_cart_page = 0;
    }

    /// Pick one catalog song into the cart (id must exist; the
    /// click seam feeds the same cart — this stages restores).
    pub(crate) fn cart_push(&mut self, song_id: u32) {
        if self
            .music_shop_songs
            .iter()
            .any(|song| song.song_id == song_id)
            && !self.music_shop_cart.contains(&song_id)
        {
            self.music_shop_cart.push(song_id);
            self.music_shop_cart_flag = true;
        }
    }

    /// Checked music-cart songs on the current cart page (pick
    /// order, five rows at most; unknown ids drop out).
    pub(crate) fn visible_cart(&self) -> Vec<LankingSong> {
        let songs: Vec<LankingSong> = self
            .music_shop_cart
            .iter()
            .filter_map(|song_id| {
                self.music_shop_songs
                    .iter()
                    .find(|song| song.song_id == *song_id)
                    .cloned()
            })
            .collect();
        let (start, end) =
            lanking_page_window(songs.len(), MSHOP_CART_ROWS, self.music_shop_cart_page);
        songs[start..end].to_vec()
    }

    /// Music-cart page count (at least one, same empty-cart rule).
    pub(crate) fn cart_pages(&self) -> usize {
        shop_page_count(self.music_shop_cart.len(), MSHOP_CART_ROWS)
    }

    /// Song-list page count (at least one, same empty-cart rule).
    pub(crate) fn list_pages(&self) -> usize {
        shop_page_count(self.music_shop_songs.len(), MSHOP_SONG_ROWS)
    }

    /// Catalog song at one row of the visible page. The row-buy arm
    /// indexes the catalog by page `+0x27` times five plus the row,
    /// not through the sorted/filtered painter rows (#833).
    fn catalog_song_on_page(&self, slot: usize) -> Option<&LankingSong> {
        let start = self.music_shop_page.checked_mul(MSHOP_SONG_ROWS)?;
        self.music_shop_songs.get(start.checked_add(slot)?)
    }

    /// Catalog sort code that doubles as one rank header, if any.
    fn rank_header_for_sort(sort: LankingSort) -> Option<u32> {
        match sort {
            LankingSort::Title => Some(MSHOP_TITLE_SORT_CODE),
            LankingSort::Diff => Some(MSHOP_DIFF_SORT_CODE),
            LankingSort::Bpm => Some(MSHOP_BPM_SORT_CODE),
            LankingSort::Artist => None,
        }
    }

    /// Catalog rows in the selected labelled tier, or `None` when the
    /// tier is NEW or no label buckets were staged (#1210).
    fn staged_tier_songs(&self) -> Option<Vec<LankingSong>> {
        let slot = self.music_shop_genre_filter.tier_bucket()?;
        let tier = self.music_shop_tier_songs.as_ref()?;
        Some(
            tier[slot]
                .iter()
                .filter_map(|id| {
                    self.music_shop_songs
                        .iter()
                        .find(|song| song.song_id == *id)
                        .cloned()
                })
                .collect(),
        )
    }

    /// Sorted song-shop rows with live flags on the current page
    /// (owned page: small, five rows at most).
    pub(crate) fn visible_rows(&self) -> Vec<MusicShopRow> {
        let mut songs: Vec<LankingSong> = if self.music_shop_search_active {
            self.music_shop_songs
                .iter()
                .filter(|song| self.music_shop_search_hits.contains(&song.song_id))
                .cloned()
                .collect()
        } else {
            self.staged_tier_songs()
                .unwrap_or_else(|| self.music_shop_songs.clone())
        };
        if let Some(sort) = self.music_shop_sort {
            sort_lanking_songs(&mut songs, sort);
            if Self::rank_header_for_sort(sort)
                .is_some_and(|code| self.rank_header_descending(code))
            {
                songs.reverse();
            }
        }
        let (start, end) = lanking_page_window(songs.len(), MSHOP_SONG_ROWS, self.music_shop_page);
        music_shop_rows(
            &songs[start..end],
            self.music_shop_board.as_ref(),
            &self.music_shop_prices,
            self.music_shop_installed.as_ref(),
        )
    }

    /// Board action through the control-code dispatch: row picks
    /// stage the cart, sorts resort and reset the page, and the
    /// pagers step and wrap. Reports only the marked song ids for
    /// the staged worker, so this board state never touches a wire
    /// outbox (P1/P2 pins).
    pub(crate) fn apply_action(&mut self, action: MusicShopAction) -> MusicShopEffect {
        // A notice owns only the next board press: any control that
        // follows dismisses it, and the arm may post a fresh one or
        // consume an armed confirmation.
        let armed_notice = self.music_shop_notice;
        self.music_shop_notice = None;
        self.music_shop_cashfillup_notice_id = None;
        self.music_shop_buyitem_invoked = None;
        match action {
            MusicShopAction::SelectRow(slot) => {
                self.music_shop_selected_row = self.visible_rows().get(slot).map(|_| slot);
                if let Some(row) = self.visible_rows().get(slot) {
                    let song_id = row.song.song_id;
                    if !self.music_shop_cart.contains(&song_id) {
                        self.music_shop_cart.push(song_id);
                    }
                    self.music_shop_cart_flag = true;
                }
                MusicShopEffect::None
            }
            MusicShopAction::BuyRow { slot, gem } => {
                let Some(song_id) = self.catalog_song_on_page(slot).map(|song| song.song_id) else {
                    return MusicShopEffect::None;
                };
                if self.bag_count() >= MAX_BAG_SONGS {
                    self.post_notice(
                        MusicShopNotice::CartFull,
                        MSHOP_EX_FIRST_CODE + u32::try_from(slot).unwrap_or(0),
                    );
                    return MusicShopEffect::None;
                }
                if self.music_shop_bag_item_codes.contains_key(&song_id) {
                    // Exe `FUN_004c7f70` MS_EX handler posts the
                    // duplicate notice with host control `0`
                    // (`FUN_00478c90(1, 0, &DAT_006486a4, 0)`, VA
                    // `0x4c9c08`; evidence
                    // `ev_01758c076be9b7b6bcaf0ffa4ca4b24858d584085de0dab62bf3f717f254a59a`).
                    self.post_notice(MusicShopNotice::DuplicateCartItem, 0);
                    return MusicShopEffect::None;
                }
                if !self.music_shop_cart.contains(&song_id) {
                    self.music_shop_cart.push(song_id);
                }
                self.music_shop_cart_flag = true;
                self.music_shop_bag_item_codes
                    .insert(song_id, Self::bag_code_for_price(gem));
                self.music_shop_selected_row = Some(slot);
                self.music_shop_buyitem_invoked = Some(MSHOP_BUYITEM_INVOKE_CODE);
                MusicShopEffect::None
            }
            MusicShopAction::Top100Chrome { code } => {
                self.music_shop_top100_pressed = Some(code);
                if rank_header_index(code).is_some() {
                    self.flip_rank_header(code);
                    // Only 3KEY/7KEY write the tier/rank selector word
                    // (`+0x14e`, 6 and 7); the four sort headers keep it.
                    if let Some(key) = music_shop_rank_header_key(code) {
                        self.music_shop_rank_key = Some(key);
                    }
                    self.music_shop_search_active = false;
                    self.music_shop_page = 0;
                    self.music_shop_selected_row = None;
                }
                MusicShopEffect::None
            }
            MusicShopAction::Face(face) => {
                self.music_shop_face = face;
                MusicShopEffect::None
            }
            MusicShopAction::ClearPreview => {
                // FUN_004c7f70's `0x1a200003` case clears the preview
                // plate and rank-header frames, then refills the five
                // rows. Our cached plate and row mark are the local
                // mirrors; the row list is read live by the painter.
                self.clear_page_plates();
                MusicShopEffect::None
            }
            MusicShopAction::DownCancel => {
                let confirmation = Some((MusicShopNotice::CancelDownload, MSHOP_DOWN_CANCEL_CODE));
                if armed_notice == confirmation {
                    self.music_shop_download_active = false;
                    MusicShopEffect::CancelDownloads
                } else {
                    self.post_notice(MusicShopNotice::CancelDownload, MSHOP_DOWN_CANCEL_CODE);
                    MusicShopEffect::None
                }
            }
            MusicShopAction::DownStart => {
                let song_ids: Vec<u16> = self
                    .owned_rows()
                    .iter()
                    .filter(|row| row.marked)
                    .map(|row| row.song_id)
                    .collect();
                if song_ids.is_empty() {
                    MusicShopEffect::None
                } else {
                    self.music_shop_download_active = true;
                    self.music_shop_download_index = 0;
                    MusicShopEffect::StartDownloads(song_ids)
                }
            }
            MusicShopAction::MusicDelete => {
                let confirmation = Some((MusicShopNotice::DeleteFiles, MSHOP_MUSICDELETE_CODE));
                if armed_notice == confirmation {
                    // No file removal is claimed: the confirmed arm
                    // clears the marked rows, and the delete write
                    // stays OPEN until a synthetic-song capture (#824).
                    self.music_shop_owned_marks = [false; MSHOP_OWNED_ROWS];
                } else if self.owned_rows().iter().any(|row| row.marked) {
                    self.post_notice(MusicShopNotice::DeleteFiles, MSHOP_MUSICDELETE_CODE);
                }
                MusicShopEffect::None
            }
            MusicShopAction::SelectAll => {
                // Exe case `0x1a200084`: state word `+0x450` zero calls
                // `FUN_004cd310(1)`, which marks only while the word is
                // at most four (five-row cap); a non-zero word calls
                // `FUN_004cd310(0)` and clears. The toggle therefore
                // clears whenever any row is already marked. Evidence
                // `ev_12263a7e2848a3932c2749d37ff197716b7e34045d4ece75ffef5a6c723d4e04`.
                let any_marked = self.music_shop_owned_marks.iter().any(|cell| *cell);
                let select_all = !any_marked;
                self.music_shop_select_all = Some(select_all);
                self.music_shop_owned_marks = [false; MSHOP_OWNED_ROWS];
                if select_all {
                    let owned = self.owned_rows().len();
                    for (slot, cell) in self.music_shop_owned_marks.iter_mut().enumerate() {
                        if slot < owned && slot < MSHOP_OWNED_SELECT_CAP {
                            *cell = true;
                        }
                    }
                }
                MusicShopEffect::None
            }
            MusicShopAction::OwnedRow(slot) => {
                if slot < self.music_shop_owned_marks.len() && self.owned_rows().get(slot).is_some()
                {
                    let already_marked = self.music_shop_owned_marks[slot];
                    let mark_count = self
                        .music_shop_owned_marks
                        .iter()
                        .filter(|cell| **cell)
                        .count();
                    if !already_marked && mark_count >= MAX_SELECTED_SONGS {
                        // Exe `FUN_004cdca0` cap branch:
                        // `FUN_00478c90(1, 0, &DAT_0064a7d8, 0)`; host is 0
                        // (`ev_7d7568596d22eee7572a60b59480f6afc839a8704996fd49e8d90c439cbe545a`).
                        self.post_notice(MusicShopNotice::FiveSongCap, 0);
                    } else {
                        self.music_shop_owned_marks[slot] = !already_marked;
                    }
                }
                MusicShopEffect::None
            }
            MusicShopAction::Conference => {
                // Exe `FUN_004c7f70` case `0x1a200087`:
                // `FUN_00478c90(0x14, 0, 0, 0)`; host is 0
                // (`ev_3e48dcd0e3a54ec8f5c4418b5caf72d3061f6f39216b3e17bcb8262181238811`).
                self.post_notice(MusicShopNotice::Conference, 0);
                MusicShopEffect::None
            }
            MusicShopAction::Messenger => {
                // Exe `FUN_004c7f70` case `0x1a200088`: the `0x647e08`
                // branch posts with host 0; the `0x647dc0` branch posts
                // with host `0x13200048`
                // (`ev_b39c081e19dc09e8f49620edcedb7bb1c120372dc1c391439f558f001b516531`).
                let (notice, host) = match self.music_shop_messenger_state {
                    MusicShopMessengerState::Disconnected => (
                        MusicShopNotice::MessengerUnavailable,
                        SHOP_MESSENGER_NOTICE_CONTROL,
                    ),
                    MusicShopMessengerState::Loading => (MusicShopNotice::MessengerLoading, 0),
                };
                self.post_notice(notice, host);
                MusicShopEffect::None
            }
            MusicShopAction::CashFillup => {
                // The exe calls its web helper with argument 0 and posts
                // notice id 0x12 when that helper returns zero (a code-0
                // web entry was claimed). This client has no charge web
                // registry; its notice is an id-only fallback and the
                // caller stages the pinned request shape (#528).
                self.music_shop_cashfillup_notice_id = Some(MSHOP_CASHFILLUP_NOTICE_ID);
                MusicShopEffect::None
            }
            MusicShopAction::Search => {
                let draft = self.music_shop_search_draft.clone();
                if draft.is_empty()
                    || self.music_shop_search_query.as_deref() == Some(draft.as_str())
                {
                    self.post_notice(MusicShopNotice::EmptySearch, MSHOP_SEARCH_CODE);
                    return MusicShopEffect::None;
                }
                let needle = draft.to_lowercase();
                let hits: Vec<u32> = self
                    .music_shop_songs
                    .iter()
                    .filter(|song| song.title.to_lowercase().contains(&needle))
                    .map(|song| song.song_id)
                    .collect();
                if hits.is_empty() {
                    self.post_notice(MusicShopNotice::NoSearchHits, MSHOP_SEARCH_CODE);
                    return MusicShopEffect::None;
                }
                self.music_shop_search_query = Some(draft);
                self.music_shop_search_hits = hits;
                self.music_shop_search_active = true;
                self.music_shop_page = 0;
                self.clear_page_plates();
                MusicShopEffect::None
            }
            MusicShopAction::OwnedSort(sort) => {
                let direction = sort.index();
                self.music_shop_owned_sort_descending[direction] =
                    !self.music_shop_owned_sort_descending[direction];
                self.music_shop_owned_sort = Some(sort);
                self.music_shop_owned_page = 0;
                self.music_shop_owned_marks = [false; MSHOP_OWNED_ROWS];
                MusicShopEffect::None
            }
            MusicShopAction::Genre(genre) => {
                // One arm serves all six codes `0x1a201010..0x1a201015`
                // of the family (`FUN_004c7f70`, arm VA `0x4c9f8f`,
                // file `0xc9f8f`). Its writes, in order: the six
                // rank-header direction words at `+0x194`, the preview
                // plate and the pressed markers, the tier word `+0x14e`
                // (byte `+0x538`, `code - 0x1a201010`), the page word
                // `+0x9c`, the search flag `+0x220`, the four box plates
                // at tier `+ 1`, then the row rebuild through
                // `FUN_004d3cc0`/`FUN_004d4b10`. Its per-control frame
                // writes (`+0x160`, the tier buttons' `+0x60`) have no
                // state here; the full read is
                // `docs/parity/musicshop-live-input-statics.md`.
                self.clear_rank_header_directions();
                self.clear_page_plates();
                self.music_shop_genre_filter = genre;
                // The tier word is the exe's whole row-view selector, so
                // writing it drops the rank table our key mirrors.
                self.music_shop_rank_key = None;
                self.music_shop_page = 0;
                self.music_shop_search_active = false;
                // The five hints `FUN_004ca820` (VA `0x4ca820`, file
                // `0xca820`) formats are NOT part of this arm: that
                // function is the state's tooltip-text method (vtable
                // `+0x44`), reached only by message kind 4 through the
                // shared adapter `FUN_0048c130`, and its only effect is
                // the floating-tooltip painter call at ink `0xfff9`. The
                // press arm's own calls are the control lookup, the
                // plate clears, `FUN_0048c810` (six button frames) and
                // the row rebuild, so the press paints no text. The
                // kind-4 hover poster stays OPEN (#1243, next step in
                // `docs/parity/musicshop-live-input-statics.md`).
                MusicShopEffect::None
            }
            MusicShopAction::Sort(sort) => {
                self.music_shop_sort = Some(sort);
                // TITLE/DIFF/BPM double as rank headers (`0x80..82`);
                // FUN_004d5720 flips their direction word and sorts the
                // currently selected rank vector, but does not write
                // the tier/rank selector word `+0x14e`. Evidence
                // `ev_1ac029d86c652de4cffc32bcf92c6d1f2e9ee7b3990f85d17de98137f6447248`.
                if let Some(code) = Self::rank_header_for_sort(sort) {
                    self.flip_rank_header(code);
                }
                self.music_shop_search_active = false;
                self.music_shop_page = 0;
                self.music_shop_selected_row = None;
                self.music_shop_top100_pressed = None;
                MusicShopEffect::None
            }
            MusicShopAction::MsPrev => {
                // Exe case `0x1a20000a` updates the page only when it is
                // non-zero: `(page - 1 + count) % count`; page zero holds.
                if self.music_shop_page != 0 {
                    let pages = self.list_pages();
                    self.music_shop_page = (self.music_shop_page + pages - 1) % pages;
                }
                self.clear_page_plates();
                MusicShopEffect::None
            }
            MusicShopAction::MsNext => {
                let next = self.music_shop_page.saturating_add(1);
                if next < self.list_pages() {
                    self.music_shop_page = next;
                    self.clear_page_plates();
                }
                MusicShopEffect::None
            }
            MusicShopAction::MyPrev => {
                if !self.music_shop_download_active {
                    // Exe case `0x1a20000c` updates the page only when it
                    // is non-zero: `(page - 1 + count) % count`.
                    if self.music_shop_owned_page != 0 {
                        let pages = self.owned_pages();
                        self.music_shop_owned_page =
                            (self.music_shop_owned_page + pages - 1) % pages;
                    }
                    self.music_shop_owned_marks = [false; MSHOP_OWNED_ROWS];
                }
                MusicShopEffect::None
            }
            MusicShopAction::MyNext => {
                if !self.music_shop_download_active {
                    let next = self.music_shop_owned_page.saturating_add(1);
                    if next < self.owned_pages() {
                        self.music_shop_owned_page = next;
                        self.music_shop_owned_marks = [false; MSHOP_OWNED_ROWS];
                    }
                }
                MusicShopEffect::None
            }
            // P2: case 0x1A20005D sends an empty 5015 after its own
            // gates; the cart pager (0x5F) and the row-buy arm queue
            // no purchase frame here. The checkout ladder owns both
            // payment presses; the 5010 constants are reply/web only.
            MusicShopAction::CartBuy | MusicShopAction::CartGift => MusicShopEffect::None,
            MusicShopAction::CartRemove(slot) => {
                if let Some(song) = self.visible_cart().get(slot) {
                    let song_id = song.song_id;
                    self.music_shop_cart.retain(|id| *id != song_id);
                    self.music_shop_bag_item_codes.remove(&song_id);
                    let last_page = self.cart_pages().saturating_sub(1);
                    if self.music_shop_cart_page > last_page {
                        self.music_shop_cart_page = last_page;
                    }
                }
                MusicShopEffect::None
            }
            MusicShopAction::CartPrev => {
                // Exe case `0x1a20005e` updates the page only while it
                // is non-zero and the cart-face flag is set: the step
                // is `(page - 1 + count) % count`. Page zero holds.
                if self.music_shop_cart_flag && self.music_shop_cart_page != 0 {
                    let pages = self.cart_pages();
                    self.music_shop_cart_page = (self.music_shop_cart_page + pages - 1) % pages;
                }
                MusicShopEffect::None
            }
            MusicShopAction::CartNext => {
                if self.music_shop_cart_flag
                    && self.music_shop_cart_page.saturating_add(1) < self.cart_pages()
                {
                    self.music_shop_cart_page = self.music_shop_cart_page.saturating_add(1);
                }
                MusicShopEffect::None
            }
            // BACK is a side leave: `click_music_shop` owns the
            // transition, so the board state never changes here.
            MusicShopAction::BackToLobby => MusicShopEffect::None,
        }
    }
}

/// Zero-based direction-word index behind one rank header code.
fn rank_header_index(code: u32) -> Option<usize> {
    let offset = code.checked_sub(MSHOP_RANK_HEADER_FIRST_CODE)?;
    let index = usize::try_from(offset).ok()?;
    (index < MSHOP_RANK_HEADER_COUNT).then_some(index)
}
