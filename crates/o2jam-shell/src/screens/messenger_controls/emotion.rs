//! Emotion-sheet pager, ported from files `0x59e60` and `0x59fb0` in 7.55.
//!
//! CLOSE posts event 100 and asks the parent to hide the sheet. LEFT sets
//! dword `+0x184` to `(index - 1 + page_count) % page_count`; RIGHT sets it
//! to `(index + 1) % page_count`. Both then refresh the five page labels.
//! `FUN_00459e60`/`FUN_00459fb0`, VA `0x459e60`/`0x459fb0`,
//! `ev_18d80274ae6f051ac3bc73b570646ce1e6f133a3abe7f977137f8f40e4dbe7e5`.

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
    // is `FUN_00459e60`, VA `0x459e60`,
    // `ev_18d80274ae6f051ac3bc73b570646ce1e6f133a3abe7f977137f8f40e4dbe7e5`.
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

    // tier 0 seam: no live sheet mount; LEFT formula at `FUN_00459e60`,
    // VA `0x459e60`,
    // `ev_18d80274ae6f051ac3bc73b570646ce1e6f133a3abe7f977137f8f40e4dbe7e5`.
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

    // tier 0 seam: no live sheet mount; RIGHT formula at `FUN_00459e60`,
    // VA `0x459e60`,
    // `ev_18d80274ae6f051ac3bc73b570646ce1e6f133a3abe7f977137f8f40e4dbe7e5`.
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

    // tier 0 seam: no live sheet mount; the refresh loop in
    // `FUN_00459fb0` writes five page labels
    // (`ev_18d80274ae6f051ac3bc73b570646ce1e6f133a3abe7f977137f8f40e4dbe7e5`).
    // OPEN DEVIATION: the exe has no zero-count guard and divides by
    // `+0x180`; the shell's `None` is a defensive rule. Next evidence
    // step: confirm a zero-page sheet cannot exist (or stage one).
    #[test]
    fn emotion_pager_requires_at_least_one_page() {
        assert_eq!(action_for(LEFT_CODE, EmotionPager::default()), None);
        assert_eq!(action_for(RIGHT_CODE, EmotionPager::default()), None);
        assert_eq!(REFRESHED_LABELS, 5);
    }
}
