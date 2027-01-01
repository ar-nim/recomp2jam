//! Question2 YES/NO dispatch, ported from `FUN_00434bd0` in 7.55.
//!
//! YES plays cue 1 and NO plays cue 2; both notify the parent through the
//! sheet's virtual method with event `0xf` and the object word at `+0x10`,
//! then post the sheet-close event. Batch evidence:
//! `ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86`.

use super::SheetEvent;

/// `IDC_BUTTON_DQUESTION2_YES`. File `0x34bd0`, `FUN_00434bd0`.
pub const YES_CODE: u32 = 0x2320_0002;
/// `IDC_BUTTON_DQUESTION2_NO`. File `0x34bd0`, `FUN_00434bd0`.
pub const NO_CODE: u32 = 0x2320_0003;
/// Cue YES plays before notifying the parent. File `0x34bd0`.
pub const YES_CUE: u32 = 1;
/// Cue NO plays before notifying the parent. File `0x34bd0`.
pub const NO_CUE: u32 = 2;
/// Parent event passed to the virtual method. File `0x34bd0`.
pub const PARENT_EVENT: u32 = 0xf;
/// Answer word for YES. File `0x34bd0`.
pub const YES_ANSWER: u32 = 1;
/// Answer word for NO. File `0x34bd0`.
pub const NO_ANSWER: u32 = 0;
/// Close event posted through `FUN_00478c90`. File `0x34bd0`.
pub const CLOSE_EVENT: SheetEvent = SheetEvent::new(100, 0);

/// Parent notification the exe emits before closing the sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParentNotification {
    /// First argument of the virtual call.
    pub event: u32,
    /// Object word at `+0x10`, passed as the second argument.
    pub parent: u32,
    /// Third argument: 1 for YES, 0 for NO.
    pub answer: u32,
}

/// What a Question2 chrome does to the sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Question2Action {
    /// YES accepts and closes.
    Accept {
        /// Cue index passed to `FUN_00551870`.
        cue: u32,
        /// Parent notification emitted through the virtual method.
        notification: ParentNotification,
        /// Close event posted to the parent.
        event: SheetEvent,
    },
    /// NO refuses and closes.
    Refuse {
        /// Cue index passed to `FUN_00551870`.
        cue: u32,
        /// Parent notification emitted through the virtual method.
        notification: ParentNotification,
        /// Close event posted to the parent.
        event: SheetEvent,
    },
}

/// Resolve one Question2 control. Unknown codes have no arm.
#[must_use]
pub const fn action_for(code: u32, parent: u32) -> Option<Question2Action> {
    match code {
        YES_CODE => Some(Question2Action::Accept {
            cue: YES_CUE,
            notification: notify_parent(parent, YES_ANSWER),
            event: CLOSE_EVENT,
        }),
        NO_CODE => Some(Question2Action::Refuse {
            cue: NO_CUE,
            notification: notify_parent(parent, NO_ANSWER),
            event: CLOSE_EVENT,
        }),
        _ => None,
    }
}

const fn notify_parent(parent: u32, answer: u32) -> ParentNotification {
    ParentNotification {
        event: PARENT_EVENT,
        parent,
        answer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CONFIRMED seam guard: YES arm plays cue 1, notifies parent
    /// (0xf, parent, 1), closes with (100, 0) (`FUN_00434bd0`)
    /// (`ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86`).
    // Tier 0 seam guard (ADR-0012): Question2 is a parked sheet with no live
    // mount pinning its answer arm, so the static arm is the whole behaviour.
    // File 0x34bd0,
    // ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86.
    #[test]
    fn question2_yes_chrome_accepts_with_answer_one_then_closes() {
        assert_eq!(
            action_for(0x2320_0002, 47),
            Some(Question2Action::Accept {
                cue: 1,
                notification: ParentNotification {
                    event: 0xf,
                    parent: 47,
                    answer: 1,
                },
                event: SheetEvent::new(100, 0),
            })
        );
    }

    /// CONFIRMED seam guard: NO arm plays cue 2, notifies answer 0, and
    /// closes (`FUN_00434bd0`)
    /// (`ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86`).
    // Tier 0 seam guard (ADR-0012): Question2 is a parked sheet with no live
    // mount reaching NO; NO differs from YES only in the answer word.
    // File 0x34bd0,
    // ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86.
    #[test]
    fn question2_no_chrome_plays_cue_two_refuses_with_answer_zero_then_closes() {
        assert_eq!(
            action_for(0x2320_0003, 47),
            Some(Question2Action::Refuse {
                cue: 2,
                notification: ParentNotification {
                    event: 0xf,
                    parent: 47,
                    answer: 0,
                },
                event: SheetEvent::new(100, 0),
            })
        );
    }
}
