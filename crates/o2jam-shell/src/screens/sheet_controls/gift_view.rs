//! GiftView sheet dispatch, ported from `FUN_0045a430` in 7.55.
//!
//! OK closes the sheet and queues its control message. GO_TO_GIFTBOX
//! navigates to the gift box only while that box is not already open.
//! LEFT and RIGHT step the gift page and refresh its rows and pager plates.
//! Batch evidence:
//! `ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86`.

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

/// Step one page back with the exe's unsigned wrap.
fn previous_page(state: GiftPageState) -> u32 {
    if state.page_count == 0 {
        state.current_page
    } else {
        state
            .current_page
            .wrapping_sub(1)
            .wrapping_add(state.page_count)
            % state.page_count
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

#[cfg(test)]
mod tests {
    use super::*;

    // Tier 0 seam guard (ADR-0012): no live 7.55 GiftView mount pins this
    // parked-sheet arm; the OK arm
    // is static behaviour. File 0x5a430,
    // ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86.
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

    // Tier 0 seam guard (ADR-0012): GiftView is a parked sheet and no live
    // mount reaches its navigate arm; FUN_00556680(0) is
    // the already-open gate before the navigate message. File 0x5a430,
    // ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86.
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

    // Tier 0 seam guard (ADR-0012): GiftView is a parked sheet; no live mount
    // reaches LEFT, which wraps by modulo
    // the page count and refreshes the pager plates. File 0x5a430 and
    // 0x5ad30,
    // ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86.
    #[test]
    fn gift_view_left_chrome_wraps_the_page_back_and_refreshes_the_plates() {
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
                refresh: ControlMessage::new(SheetEvent::new(0x12, 0xc), 0x2c20_0004, 0),
            })
        );
    }

    // Tier 0 seam guard (ADR-0012): GiftView is a parked sheet; no live mount
    // reaches RIGHT, which advances by one
    // page and refreshes the same plates as LEFT. File 0x5a430 and 0x5ad30,
    // ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86.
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
                refresh: ControlMessage::new(SheetEvent::new(0x12, 0xc), 0x2c20_0004, 0),
            })
        );
    }

    // Tier 0 seam guard (ADR-0012): GiftView is a parked sheet; no live mount
    // reaches RIGHT's gift-row gate,
    // row run before it can divide by the page count. File 0x5a430,
    // ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86.
    #[test]
    fn gift_view_right_chrome_does_not_step_an_empty_gift_list() {
        assert_eq!(
            action_for(0x2c20_0005, GiftPageState::default()),
            Some(GiftViewAction::NoAction)
        );
    }

    // Tier 0 seam guard (ADR-0012): GiftView is parked with no live caller;
    // the page count is pure arithmetic over the pinned record stride.
    // File 0x5a620,
    // ev_7df04a785eb29cf3d7c3b37d6c95b3d3c1a620c80afa879969bde05b3f85d53f.
    #[test]
    fn gift_page_count_divides_the_row_run_by_0x168() {
        assert_eq!(GIFT_ROW_STRIDE, 0x168);
        assert_eq!(gift_page_count(0), 0);
        assert_eq!(gift_page_count(5 * 0x168), 5);
    }
}
