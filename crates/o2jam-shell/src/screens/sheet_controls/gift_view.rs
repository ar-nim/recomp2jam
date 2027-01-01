//! GiftView sheet dispatch and live page state, ported from `FUN_0045a430`
//! in 7.55 (VA `0x45a430`, file `0x5a430`).
//!
//! OK closes the sheet and queues its control message. GO_TO_GIFTBOX
//! navigates to the gift box only while that box is not already open.
//! LEFT and RIGHT step the gift page and refresh its rows and pager plates.
//! The page count is the gift-row run (`DAT_0076fc7c..DAT_0076fc80`,
//! stride `0x168`) and the cursor sits at `+0x184`.
//!
//! The 5018 answer mounts this sheet: the wire handler derives the run
//! count and posts scene message `0xc` (VA `0x490e86`, file `0x90e86`);
//! the pump (`FUN_00476330`, file `0x76330`) constructs `CDGiftView`
//! (`FUN_0045a0d0`, file `0x5a0d0`) for that word. The show
//! (`FUN_0045a210`, file `0x5a210`, vftable `+0x68`) runs the row writer
//! (`FUN_0045a620`, file `0x5a620`) and the pager writer (`FUN_0045ad30`,
//! file `0x5ad30`); which caller invokes that slot for this class stays
//! OPEN in `docs/parity/myroom-live-input-statics.md`.
//!
//! Batch evidence (chrome arm, show, row and pager writers, mount arms):
//! `ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b`,
//! `ev_f15edf3413448c2293992ed852f8f1470e367b1d2c6239a9c432571931f87398`,
//! `ev_2706b79fc8917d60e01c95e9c769f6597a3ddc451ff25765799ce4aa73cb1d0f`,
//! `ev_5e92f4ad6c4af8458f746116ad25584d5599ff9c4c150dc998e52b41ba2840d4`,
//! `ev_5794f2e44f2959c2e1d28f884a3c4bd40aba2397f6a48be64c5c95777288492f`.

use o2jam_net::gift::GiftMessage;

use super::{ControlMessage, SheetEvent};

/// `IDC_BUTTON_GIFT_OK`. File `0x5a430`, `FUN_0045a430`.
pub const OK_CODE: u32 = 0x2c20_0002;
/// `IDC_BUTTON_GIFT_GOGIFTBOX`. File `0x5a430`, `FUN_0045a430`.
pub const GO_TO_GIFT_BOX_CODE: u32 = 0x2c20_0003;
/// `IDC_BUTTON_GIFT_LEFT`. File `0x5a430`, `FUN_0045a430`.
pub const LEFT_CODE: u32 = 0x2c20_0004;
/// `IDC_BUTTON_GIFT_RIGHT`. File `0x5a430`, `FUN_0045a430`.
pub const RIGHT_CODE: u32 = 0x2c20_0005;
/// Close event posted through `FUN_00478c90`. File `0x5a430`.
pub const CLOSE_EVENT: SheetEvent = SheetEvent::new(100, 0);
/// Control message the OK arm queues after the close event. File `0x5a430`,
/// `FUN_0045a430`; the exe passes the pressed code and a zero payload.
pub const OK_CLOSE_MESSAGE: ControlMessage = ControlMessage::new(PAGE_EVENT, OK_CODE, 0);
/// Event the navigate, OK and row-refresh messages carry. File `0x5a430`,
/// `FUN_0045a620`; `FUN_00478d50` packs it as `(0x12 << 0x10) | 0xc`.
pub const PAGE_EVENT: SheetEvent = SheetEvent::new(0x12, 0xc);
/// Byte stride of one gift record between `DAT_0076fc7c` and
/// `DAT_0076fc80`. Files `0x5a430`, `0x5a620`.
pub const GIFT_ROW_STRIDE: u32 = 0x168;
/// Radix of the two pager plates. File `0x5ad30`, `FUN_0045ad30`.
pub const PAGER_RADIX: u32 = 10;
/// Sprite frame for an empty digit plate; `FUN_0042f870` takes frames,
/// not human digits, and frame 1 paints nothing. File `0x5ad30`.
pub const FIRST_DIGIT_FRAME: u32 = 1;
/// `ReadGiftMessage` opcode the OK and GO arms send once per remembered
/// message id. VA `0x4954b4`, file `0x954b4`; the send case appends one
/// `i32` (VA `0x4919c2`, file `0x919c2`).
pub const READ_GIFT_MESSAGE_COMMAND: u16 = 5019;

/// Sender text control. The row writer fills it from record `+0x1d`,
/// the run's second string (`FUN_0045a620`, file `0x5a620`); the census
/// control name `IDC_TEXT_GIFT_SEND_NICKNAME` agrees.
pub const SENDER_CODE: u32 = 0x2c40_0006;
/// Write-date text control. The row writer fills it from record `+5`,
/// the run's first string (`FUN_0045a620`, file `0x5a620`); the census
/// control name `IDC_TEXT_GIFT_SEND_DATETIME` agrees.
pub const DATE_CODE: u32 = 0x2c40_0007;
/// First of the two title text controls (record `+0x35` line run).
/// File `0x5a620`, `FUN_0045a620`.
pub const TITLE_CODE: u32 = 0x2c40_0008;
/// First of the six content text controls (record `+0x65` line run).
/// File `0x5a620`, `FUN_0045a620`.
pub const CONTENT_CODE: u32 = 0x2c40_000a;
/// Tens plate of the page count (`+0x180`). File `0x5ad30`, `FUN_0045ad30`.
pub const COUNT_TENS_CODE: u32 = 0x2c50_0013;
/// Ones plate of the page count (`+0x180`). File `0x5ad30`, `FUN_0045ad30`.
pub const COUNT_ONES_CODE: u32 = 0x2c50_0012;
/// Tens plate of the current page (`+0x184`). File `0x5ad30`, `FUN_0045ad30`.
pub const CURRENT_TENS_CODE: u32 = 0x2c50_0011;
/// Ones plate of the current page (`+0x184`). File `0x5ad30`, `FUN_0045ad30`.
pub const CURRENT_ONES_CODE: u32 = 0x2c50_0010;
/// The four chrome codes the arm answers, in press order.
pub const CHROME_CODES: [u32; 4] = [OK_CODE, GO_TO_GIFT_BOX_CODE, LEFT_CODE, RIGHT_CODE];

/// Page state the exe keeps at `+0x180` (count) and `+0x184` (current).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GiftPageState {
    /// Dword `+0x184`: zero-based current gift page.
    pub current_page: u32,
    /// Dword `+0x180`: page count derived from the gift row bytes.
    pub page_count: u32,
    /// Byte length of the gift run; zero means no gift rows exist.
    pub gift_row_bytes: u32,
    /// Whether the gift box sheet is already open.
    pub gift_box_open: bool,
}

/// Two-digit frame words the refresh writes to the pager plates.
/// `FUN_0042f870` takes sprite frames, not human digits: one means empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageDigits {
    /// Tens frame for the page count plate.
    pub page_tens: u32,
    /// Ones frame for the page count plate.
    pub page_ones: u32,
    /// Tens frame for the current-page plate.
    pub current_tens: u32,
    /// Ones frame for the current-page plate.
    pub current_ones: u32,
}

/// What a GiftView chrome does to the sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GiftViewAction {
    /// Close the sheet.
    Close {
        /// Close event posted to the parent.
        event: SheetEvent,
        /// Control message queued after the close event.
        message: ControlMessage,
    },
    /// Ask the host to open the gift box.
    OpenGiftBox {
        /// Navigation message queued for the parent.
        message: ControlMessage,
    },
    /// Step the page and rebuild its rows and plates.
    PageChanged {
        /// New zero-based page.
        current_page: u32,
        /// Frame words the refresh writes.
        digits: PageDigits,
        /// Message the row rebuild emits.
        refresh: ControlMessage,
    },
    /// The arm found no work; no event is queued.
    NoAction,
}

/// Resolve one GiftView control. Unknown codes have no arm.
#[must_use]
pub fn action_for(code: u32, state: GiftPageState) -> Option<GiftViewAction> {
    match code {
        OK_CODE => Some(GiftViewAction::Close {
            event: CLOSE_EVENT,
            message: OK_CLOSE_MESSAGE,
        }),
        GO_TO_GIFT_BOX_CODE => Some(if state.gift_box_open {
            GiftViewAction::NoAction
        } else {
            GiftViewAction::OpenGiftBox {
                message: ControlMessage::new(PAGE_EVENT, GO_TO_GIFT_BOX_CODE, 0),
            }
        }),
        LEFT_CODE => Some(refresh_page(state, previous_page(state))),
        RIGHT_CODE => Some(if state.gift_row_bytes == 0 || state.page_count == 0 {
            GiftViewAction::NoAction
        } else {
            refresh_page(state, next_page(state))
        }),
        _ => None,
    }
}

/// Derive the page count the exe recomputes from the gift row bytes.
#[must_use]
pub const fn gift_page_count(gift_row_bytes: u32) -> u32 {
    if gift_row_bytes == 0 {
        0
    } else {
        gift_row_bytes / GIFT_ROW_STRIDE
    }
}

/// Step one page back. The exe writes the wrapped value only when the
/// cursor at `+0x184` is not already zero, so the first page never
/// wraps to the last one.
fn previous_page(state: GiftPageState) -> u32 {
    if state.current_page == 0 || state.page_count == 0 {
        state.current_page
    } else {
        (state.current_page - 1 + state.page_count) % state.page_count
    }
}

/// Step one page forward with the exe's unsigned wrap.
fn next_page(state: GiftPageState) -> u32 {
    state.current_page.wrapping_add(1) % state.page_count
}

/// Build the row-refresh outcome after a page step.
fn refresh_page(state: GiftPageState, current_page: u32) -> GiftViewAction {
    GiftViewAction::PageChanged {
        current_page,
        digits: page_digits(state, current_page),
        refresh: ControlMessage::new(PAGE_EVENT, LEFT_CODE, 0),
    }
}

/// Read the plate frames the refresh writes from `FUN_0045ad30`.
#[must_use]
pub fn page_digits(state: GiftPageState, current_page: u32) -> PageDigits {
    let next = current_page + 1;
    PageDigits {
        page_tens: if state.page_count < PAGER_RADIX {
            FIRST_DIGIT_FRAME
        } else {
            state.page_count / PAGER_RADIX + FIRST_DIGIT_FRAME
        },
        page_ones: if state.page_count < PAGER_RADIX {
            state.page_count + FIRST_DIGIT_FRAME
        } else {
            state.page_count % PAGER_RADIX + FIRST_DIGIT_FRAME
        },
        current_tens: if current_page < PAGER_RADIX - 1 {
            FIRST_DIGIT_FRAME
        } else {
            next / PAGER_RADIX + FIRST_DIGIT_FRAME
        },
        current_ones: if current_page < PAGER_RADIX - 1 && state.gift_row_bytes == 0 {
            FIRST_DIGIT_FRAME
        } else {
            next % PAGER_RADIX + FIRST_DIGIT_FRAME
        },
    }
}

/// One mounted `DIALOG_GIFTVIEW`: the row run the 5018 answer staged, the
/// page cursor at `+0x184`, and the message ids the player has seen — the
/// exe keeps those in the int vector at `+0xa0` of the game object.
///
/// The row writer queues one `(0x12, 0xc, 0x2c200004, id)` control message
/// after every refresh (file `0x5a620`); the handler appends that id to the
/// vector when it is absent (`FUN_004951e0`, file `0x4951e0` →
/// `FUN_0047d8b0`, file `0x47d8b0`). OK and GO_TO_GIFTBOX then hand the
/// vector to `FUN_004953f0` (file `0x4953f0`): one 5019 per id, that record
/// erased from the run, and the remaining count returned (the exe stores it
/// in `DAT_00768b74`; our client's reader of that word stays OPEN).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GiftViewSheet {
    rows: Vec<GiftMessage>,
    current_page: u32,
    viewed: Vec<i32>,
}

/// What one chrome press did to the live sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GiftViewPress {
    /// OK ended the sheet; `read` names the ids for `ReadGiftMessage`
    /// (empty when the gift box was already open).
    Closed {
        /// Message ids the read-out hands to 5019.
        read: Vec<i32>,
    },
    /// GO_TO_GIFTBOX ended the sheet and re-enters MyRoom.
    ReenteredMyRoom {
        /// Message ids the read-out hands to 5019.
        read: Vec<i32>,
    },
    /// The cursor moved, or the same page refreshed.
    Paged,
    /// The arm found no work.
    Kept,
}

impl GiftViewSheet {
    /// Mount on the rows a 5018 answer left in the run. The constructor
    /// (`FUN_0045a0d0`, file `0x5a0d0`) stores the row count and a zero
    /// cursor; the show (`FUN_0045a210`) then refreshes rows and plates.
    #[must_use]
    pub fn mount(rows: Vec<GiftMessage>) -> Self {
        let mut sheet = Self {
            rows,
            current_page: 0,
            viewed: Vec::new(),
        };
        sheet.refresh();
        sheet
    }

    /// The staged row run (`DAT_0076fc7c..DAT_0076fc80`).
    #[must_use]
    pub fn rows(&self) -> &[GiftMessage] {
        &self.rows
    }

    /// Zero-based page the cursor sits on (`+0x184`).
    #[must_use]
    pub const fn current_page(&self) -> u32 {
        self.current_page
    }

    /// The row the cursor shows, when the run carries it.
    #[must_use]
    pub fn shown(&self) -> Option<&GiftMessage> {
        usize::try_from(self.current_page)
            .ok()
            .and_then(|page| self.rows.get(page))
    }

    /// Message ids the player has seen, in first-seen order (`+0xa0`).
    #[must_use]
    pub fn viewed(&self) -> &[i32] {
        &self.viewed
    }

    /// The page state the arm decision reads.
    #[must_use]
    pub fn page_state(&self) -> GiftPageState {
        let row_bytes = u32::try_from(self.rows().len())
            .unwrap_or(u32::MAX)
            .saturating_mul(GIFT_ROW_STRIDE);
        GiftPageState {
            current_page: self.current_page,
            page_count: gift_page_count(row_bytes),
            gift_row_bytes: row_bytes,
            // No client path opens a gift-box sheet, so the exe's
            // already-open gate (FUN_00556680, file `0x556680`) never
            // holds here. Which word makes that check true is OPEN.
            gift_box_open: false,
        }
    }

    /// Frame words the pager plates show for the current page.
    #[must_use]
    pub fn digits(&self) -> PageDigits {
        page_digits(self.page_state(), self.current_page())
    }

    /// Apply one chrome press. `gift_box_open` is the exe's
    /// already-open gate for the read-out and the navigate arm.
    pub fn press(&mut self, code: u32, gift_box_open: bool) -> GiftViewPress {
        let state = GiftPageState {
            gift_box_open,
            ..self.page_state()
        };
        match action_for(code, state) {
            Some(GiftViewAction::Close { .. }) => GiftViewPress::Closed {
                read: self.read_out(gift_box_open),
            },
            Some(GiftViewAction::OpenGiftBox { .. }) => GiftViewPress::ReenteredMyRoom {
                read: self.read_out(gift_box_open),
            },
            Some(GiftViewAction::PageChanged { current_page, .. }) => {
                self.current_page = current_page;
                self.refresh();
                GiftViewPress::Paged
            }
            Some(GiftViewAction::NoAction) | None => GiftViewPress::Kept,
        }
    }

    /// Ids the read-out sends, empty while the gift box is already open.
    fn read_out(&self, gift_box_open: bool) -> Vec<i32> {
        if gift_box_open {
            Vec::new()
        } else {
            self.viewed().to_vec()
        }
    }

    /// Row writer `FUN_0045a620` over the mounted run: remember the shown
    /// message id (the step that fills the `+0xa0` vector). Its first
    /// step, clamping a cursor equal to the row count back by one, has no
    /// reachable state here: the constructor always opens at cursor `0`
    /// and a page step never lands on the count, so the client does not
    /// carry a clamp nothing can trip (`docs/parity/myroom-live-input-statics.md`).
    fn refresh(&mut self) {
        let Some(id) = self.shown().map(|row| row.message_id) else {
            return;
        };
        if !self.viewed.contains(&id) {
            self.viewed.push(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use o2jam_net::gift::GiftType;

    /// One staged row; only the id and the shown text differ per page.
    fn row(id: i32) -> GiftMessage {
        GiftMessage {
            message_id: id,
            gift_type: GiftType::Item,
            write_date: format!("2026-12-0{id}"),
            sender: format!("Sender{id}"),
            title: format!("Title{id}"),
            content: format!("Body{id}"),
        }
    }

    /// A mounted sheet over three rows: the state every arm starts from.
    fn mounted() -> GiftViewSheet {
        GiftViewSheet::mount(vec![row(1), row(2), row(3)])
    }

    /// CONFIRMED seam guard: `FUN_0045a430` posts close (100, 0) and
    /// queues the (0x12, 0xc) message on the same arm
    /// (`ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b`).
    // Tier 0 seam guard. Exe: chrome arm `FUN_0045a430` (VA 0x45a430,
    // file 0x5a430) posts close event (100, 0) through `FUN_00478c90`
    // and queues the (0x12, 0xc, code, 0) control message through
    // `FUN_00478d50` in the same case body.
    // ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b
    #[test]
    fn gift_view_ok_chrome_closes_and_queues_the_0x12_0xc_message() {
        assert_eq!(
            action_for(0x2c20_0002, GiftPageState::default()),
            Some(GiftViewAction::Close {
                event: SheetEvent::new(100, 0),
                message: ControlMessage::new(SheetEvent::new(0x12, 0xc), 0x2c20_0002, 0),
            })
        );
    }

    /// CONFIRMED seam guard: GO checks `FUN_00556680` and navigates only
    /// when the gift box is closed
    /// (`ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b`).
    // Tier 0 seam guard. Exe: `FUN_0045a430` asks `FUN_00556680` (VA
    // 0x556680, file 0x556680) whether the gift box is already open and
    // queues the navigate message only on a negative answer.
    // ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b
    #[test]
    fn gift_view_go_to_box_chrome_navigates_only_while_the_box_is_closed() {
        assert_eq!(
            action_for(0x2c20_0003, GiftPageState::default()),
            Some(GiftViewAction::OpenGiftBox {
                message: ControlMessage::new(SheetEvent::new(0x12, 0xc), 0x2c20_0003, 0),
            })
        );
        let open = GiftPageState {
            gift_box_open: true,
            ..GiftPageState::default()
        };
        assert_eq!(
            action_for(0x2c20_0003, open),
            Some(GiftViewAction::NoAction)
        );
    }

    /// CONFIRMED seam guard: LEFT decrements cursor only when nonzero,
    /// then writes rows and pager
    /// (`ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b`).
    // Tier 0 seam guard. Exe: LEFT decrements the cursor at +0x184 only
    // when it is not already zero, then calls the row writer 0x5a620 and
    // the pager writer 0x5ad30 (VA 0x45a430, file 0x5a430).
    // ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b
    #[test]
    fn gift_view_left_chrome_steps_back_and_refreshes_the_plates() {
        assert_eq!(PAGER_RADIX, 10);
        let state = GiftPageState {
            current_page: 2,
            page_count: 5,
            gift_row_bytes: 5 * 0x168,
            gift_box_open: false,
        };
        assert_eq!(
            action_for(0x2c20_0004, state),
            Some(GiftViewAction::PageChanged {
                current_page: 1,
                digits: PageDigits {
                    page_tens: 1,
                    page_ones: 6,
                    current_tens: 1,
                    current_ones: 3,
                },
                refresh: ControlMessage::new(SheetEvent::new(0x12, 0xc), 0x2c200004, 0),
            })
        );
    }

    /// CONFIRMED seam guard: LEFT at cursor 0 keeps page 0 and still
    /// refreshes the pager plates
    /// (`ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b`).
    // Tier 0 seam guard. Exe: the same case body writes the wrapped
    // cursor only inside `if (+0x184 != 0)`, so the first page keeps its
    // cursor and never wraps to the last one (VA 0x45a430).
    // ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b
    #[test]
    fn gift_view_left_chrome_on_the_first_page_keeps_the_cursor() {
        let state = GiftPageState {
            current_page: 0,
            page_count: 5,
            gift_row_bytes: 5 * 0x168,
            gift_box_open: false,
        };
        assert_eq!(
            action_for(0x2c20_0004, state),
            Some(GiftViewAction::PageChanged {
                current_page: 0,
                digits: PageDigits {
                    page_tens: 1,
                    page_ones: 6,
                    current_tens: 1,
                    // The cursor plate prints page + 1, so page 1 is
                    // frame 2 even when the step changed nothing.
                    current_ones: 2,
                },
                refresh: ControlMessage::new(SheetEvent::new(0x12, 0xc), 0x2c200004, 0),
            })
        );
    }

    /// CONFIRMED seam guard: RIGHT computes `(cursor + 1) % count` when
    /// the gift run is non-empty
    /// (`ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b`).
    // Tier 0 seam guard. Exe: RIGHT advances only while the gift run is
    // non-empty, then writes `(cursor + 1) % count` and refreshes both
    // writers (VA 0x45a430, file 0x5a430).
    // ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b
    #[test]
    fn gift_view_right_chrome_advances_the_page_and_refreshes_the_plates() {
        let state = GiftPageState {
            current_page: 1,
            page_count: 5,
            gift_row_bytes: 5 * 0x168,
            gift_box_open: false,
        };
        assert_eq!(
            action_for(0x2c20_0005, state),
            Some(GiftViewAction::PageChanged {
                current_page: 2,
                digits: PageDigits {
                    page_tens: 1,
                    page_ones: 6,
                    current_tens: 1,
                    current_ones: 4,
                },
                refresh: ControlMessage::new(SheetEvent::new(0x12, 0xc), 0x2c200004, 0),
            })
        );
    }

    /// CONFIRMED seam guard: RIGHT reads the run before the modulo, so
    /// an empty run takes no step
    /// (`ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b`).
    // Tier 0 seam guard. Exe: RIGHT reads the gift run before the modulo,
    // so an empty run takes no step and never divides by a zero count
    // (VA 0x45a430, file 0x5a430).
    // ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b
    #[test]
    fn gift_view_right_chrome_does_not_step_an_empty_gift_list() {
        assert_eq!(
            action_for(0x2c20_0005, GiftPageState::default()),
            Some(GiftViewAction::NoAction)
        );
    }

    /// CONFIRMED seam guard: constructor stores the 0x168-stride count at
    /// +0x180 and zero cursor at +0x184; row writer divides by stride
    /// (`ev_5e92f4ad6c4af8458f746116ad25584d5599ff9c4c150dc998e52b41ba2840d4`).
    // Tier 0 seam guard. Exe: the constructor `FUN_0045a0d0` (VA
    // 0x45a0d0, file 0x5a0d0) stores the 0x168-stride run count at
    // +0x180 and a zero cursor at +0x184; the row writer divides the run
    // by the same stride (VA 0x45a620, file 0x5a620).
    // ev_5e92f4ad6c4af8458f746116ad25584d5599ff9c4c150dc998e52b41ba2840d4
    #[test]
    fn gift_page_count_divides_the_row_run_by_0x168() {
        assert_eq!(GIFT_ROW_STRIDE, 0x168);
        assert_eq!(gift_page_count(0), 0);
        assert_eq!(gift_page_count(5 * 0x168), 5);
    }

    /// CONFIRMED seam guard: `FUN_0045ad30` splits count and cursor into
    /// two sprite frames at 10 and 9
    /// (`ev_2706b79fc8917d60e01c95e9c769f6597a3ddc451ff25765799ce4aa73cb1d0f`).
    // Tier 0 seam guard. Exe: `FUN_0045ad30` writes the page count and
    // the current page as two sprite frames each, plus one for an empty
    // digit (`FUN_0042f870`), branching at 10 for the count and 9 for the
    // cursor (VA 0x45ad30, file 0x5ad30).
    // ev_2706b79fc8917d60e01c95e9c769f6597a3ddc451ff25765799ce4aa73cb1d0f
    #[test]
    fn gift_page_digits_split_the_count_and_the_cursor_at_ten() {
        let five = GiftPageState {
            current_page: 9,
            page_count: 5,
            gift_row_bytes: 5 * 0x168,
            gift_box_open: false,
        };
        assert_eq!(
            page_digits(five, 9),
            PageDigits {
                page_tens: 1,
                page_ones: 6,
                current_tens: 2,
                current_ones: 1,
            },
            "count 5 prints 1/6; page 9 prints 1/0 and moves the tens plate"
        );
        let twelve = GiftPageState {
            current_page: 0,
            page_count: 12,
            gift_row_bytes: 12 * 0x168,
            gift_box_open: false,
        };
        assert_eq!(
            page_digits(twelve, 0),
            PageDigits {
                page_tens: 2,
                page_ones: 3,
                current_tens: 1,
                current_ones: 2,
            },
            "count 12 prints 2/3 and page 0 prints blank/1"
        );
    }

    /// CONFIRMED seam guard: shown-row id appends once to +0xa0
    /// (`ev_97cf9f79bb526c400061e97f305d73c572a2c54b4fdfe7e5d8243a81131cf2fd`).
    // Tier 0 seam guard. Exe: row writer `FUN_0045a620` queues the shown
    // row's message id as the payload of a (0x12, 0xc, 0x2c200004)
    // control message; the handler appends it to the +0xa0 vector when
    // absent (`FUN_004951e0`, `FUN_0047d8b0`). VA 0x4951e0, file 0x951e0.
    // ev_97cf9f79bb526c400061e97f305d73c572a2c54b4fdfe7e5d8243a81131cf2fd
    #[test]
    fn mounted_sheet_remembers_the_shown_message_once() {
        let mut sheet = mounted();
        assert_eq!(sheet.viewed(), &[1], "the mount refresh shows row 1");
        assert_eq!(sheet.press(RIGHT_CODE, false), GiftViewPress::Paged);
        assert_eq!(sheet.shown().map(|row| row.message_id), Some(2));
        assert_eq!(sheet.viewed(), &[1, 2]);
        assert_eq!(sheet.press(LEFT_CODE, false), GiftViewPress::Paged);
        assert_eq!(sheet.viewed(), &[1, 2], "a revisited row is not read twice");
    }

    /// CONFIRMED seam guard: `FUN_004953f0` sends 5019 per viewed id
    /// only while no gift box is open
    /// (`ev_97cf9f79bb526c400061e97f305d73c572a2c54b4fdfe7e5d8243a81131cf2fd`).
    // Tier 0 seam guard. Exe: `FUN_004953f0` sends 5019 (0x139b) per id
    // in the +0xa0 vector through the send slot +0x5c and erases that
    // record from the run, and the OK arm reaches it only while
    // `FUN_00556680` reports no open gift box (VA 0x4953f0, file 0x953f0).
    // ev_97cf9f79bb526c400061e97f305d73c572a2c54b4fdfe7e5d8243a81131cf2fd
    #[test]
    fn ok_reads_out_every_viewed_message_only_while_the_box_is_closed() {
        let mut sheet = mounted();
        assert_eq!(sheet.press(RIGHT_CODE, false), GiftViewPress::Paged);
        assert_eq!(
            sheet.press(OK_CODE, false),
            GiftViewPress::Closed { read: vec![1, 2] }
        );

        let mut open_box = mounted();
        assert_eq!(
            open_box.press(OK_CODE, true),
            GiftViewPress::Closed { read: Vec::new() },
            "an already-open gift box skips the read-out"
        );
    }

    /// CONFIRMED seam guard: GO_TO_BOX reads out, posts pending state 4,
    /// then sends 0x138e
    /// (`ev_5794f2e44f2959c2e1d28f884a3c4bd40aba2397f6a48be64c5c95777288492f`).
    // Tier 0 seam guard. Exe: the GO arm's handler case calls
    // `FUN_004953f0` (the same read-out) before the pending-state
    // request `FUN_00478c50(4)` (VA 0x478c50, file 0x78c50) and the
    // 0x138e send (VA 0x490950, file 0x90950).
    // ev_5794f2e44f2959c2e1d28f884a3c4bd40aba2397f6a48be64c5c95777288492f
    #[test]
    fn go_to_box_press_reads_out_then_leaves_for_myroom() {
        let mut sheet = mounted();
        assert_eq!(
            sheet.press(GO_TO_GIFT_BOX_CODE, false),
            GiftViewPress::ReenteredMyRoom { read: vec![1] }
        );
        let mut open_box = mounted();
        assert_eq!(
            open_box.press(GO_TO_GIFT_BOX_CODE, true),
            GiftViewPress::Kept,
            "an already-open gift box keeps the sheet"
        );
    }

    /// CONFIRMED seam guard: pump compares the scene word and rebuilds
    /// the sheet only on change; constructor resets cursor 0
    /// (`ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b`).
    // Tier 0 seam guard. Exe: the pump builds `CDGiftView` only for a
    // changed scene word (`FUN_00476330` compares it with `+0x178`) and
    // the constructor always stores cursor `0` at `+0x184`, so a repeat
    // answer can never re-open on a stale page (VA 0x476330, file
    // 0x76330). ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b
    #[test]
    fn a_fresh_mount_opens_on_the_first_row_and_forgets_earlier_reads() {
        let mut sheet = mounted();
        assert_eq!(sheet.press(RIGHT_CODE, false), GiftViewPress::Paged);
        assert_eq!(sheet.current_page(), 1);

        let remounted = GiftViewSheet::mount(vec![row(4), row(5)]);

        assert_eq!(remounted.current_page(), 0, "the constructor opens at 0");
        assert_eq!(remounted.viewed(), &[4], "the seen list starts over");
    }
}
