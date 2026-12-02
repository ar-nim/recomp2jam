//! Emotion-sheet pager, ported from files `0x59e60` and `0x59fb0` in 7.55.
//!
//! CLOSE posts event 100 and asks the parent to hide the sheet. LEFT sets
//! dword `+0x184` to `(index - 1 + page_count) % page_count`; RIGHT sets it
//! to `(index + 1) % page_count`. Both then refresh the five page labels.
//! Batch evidence: `ev_2f5cc7b2…`.

use super::SheetEvent;

/// Close button. File `0x59e60`, ev `ev_2f5cc7b2…`.
pub const CLOSE_CODE: u32 = 0x2b20_0002;
/// Previous page button. File `0x59e60`, ev `ev_2f5cc7b2…`.
pub const LEFT_CODE: u32 = 0x2b20_0003;
/// Next page button. File `0x59e60`, ev `ev_2f5cc7b2…`.
pub const RIGHT_CODE: u32 = 0x2b20_0004;
/// Close event. File `0x478c90`, ev `ev_2f5cc7b2…`.
pub const CLOSE_EVENT: SheetEvent = SheetEvent::new(100, 0);
/// Parent hide request from the close arm. File `0x59e60`, ev `ev_2f5cc7b2…`.
pub const HIDE_SUBEVENT: u32 = 0xf;
/// Number of refreshed page labels. File `0x59fb0`, ev `ev_2f5cc7b2…`.
pub const REFRESHED_LABELS: u32 = 5;

/// Page index and count read at object dwords `+0x184` and `+0x180`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EmotionPager {
    /// Current zero-based sheet page.
    pub page: u32,
    /// Number of pages; zero has no pager arm.
    pub page_count: u32,
}

/// One emotion-sheet arm's outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmotionAction {
    /// Close the sheet.
    Close {
        /// Close event.
        event: SheetEvent,
        /// Subtype passed to the parent.
        subtype: u32,
    },
    /// Move to another page and refresh its labels.
    TurnPage {
        /// New zero-based page.
        page: u32,
        /// Page count used by the modulo.
        page_count: u32,
        /// Number of labels the exe refreshes.
        labels: u32,
    },
}

/// Resolve one emotion button. A zero page count has no pager arm.
#[must_use]
pub fn action_for(code: u32, pager: EmotionPager) -> Option<EmotionAction> {
    match code {
        CLOSE_CODE => Some(EmotionAction::Close {
            event: CLOSE_EVENT,
            subtype: HIDE_SUBEVENT,
        }),
        LEFT_CODE if pager.page_count > 0 => Some(EmotionAction::TurnPage {
            page: pager.page.checked_add(pager.page_count)?.checked_sub(1)? % pager.page_count,
            page_count: pager.page_count,
            labels: REFRESHED_LABELS,
        }),
        RIGHT_CODE if pager.page_count > 0 => Some(EmotionAction::TurnPage {
            page: pager.page.checked_add(1)? % pager.page_count,
            page_count: pager.page_count,
            labels: REFRESHED_LABELS,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // tier 0 seam: no live Emotion sheet mount (ADR-0012); the close arm
    // is pinned at file 0x59e60,
    // ev_2f5cc7b2749ef7e58db2681e14be11481b23ad9575a4bc30d859452ceefb5cd7.
    #[test]
    fn emotion_close_posts_event_100_and_hides_the_sheet() {
        assert_eq!(
            action_for(CLOSE_CODE, EmotionPager::default()),
            Some(EmotionAction::Close {
                event: SheetEvent::new(100, 0),
                subtype: 0xf,
            })
        );
    }

    // tier 0 seam: no live sheet mount; LEFT wraps from page zero to the
    // last page. File 0x59e60, ev_2f5cc7b2… .
    #[test]
    fn emotion_left_wraps_from_the_first_page_to_the_last() {
        let pager = EmotionPager {
            page: 0,
            page_count: 10,
        };
        assert_eq!(
            action_for(LEFT_CODE, pager),
            Some(EmotionAction::TurnPage {
                page: 9,
                page_count: 10,
                labels: 5,
            })
        );
    }

    // tier 0 seam: no live sheet mount; RIGHT wraps from the last page.
    // File 0x59e60, ev_2f5cc7b2… .
    #[test]
    fn emotion_right_wraps_from_the_last_page_to_the_first() {
        let pager = EmotionPager {
            page: 9,
            page_count: 10,
        };
        assert_eq!(
            action_for(RIGHT_CODE, pager),
            Some(EmotionAction::TurnPage {
                page: 0,
                page_count: 10,
                labels: 5,
            })
        );
    }

    // tier 0 seam: no live sheet mount; the page refresh writes five
    // labels at file 0x59fb0, ev_2f5cc7b2… .
    #[test]
    fn emotion_pager_requires_at_least_one_page() {
        assert_eq!(action_for(LEFT_CODE, EmotionPager::default()), None);
        assert_eq!(action_for(RIGHT_CODE, EmotionPager::default()), None);
        assert_eq!(REFRESHED_LABELS, 5);
    }
}
