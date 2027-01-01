//! Skill-info OK dispatch, ported from `FUN_0045b280` in 7.55.
//!
//! The arm plays cue 1 and posts the sheet-close event. Batch evidence:
//! `ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86`.

use super::SheetEvent;

/// `IDC_BUTTON_SKILLINFO_OK`. File `0x5b280`, `FUN_0045b280`.
pub const OK_CODE: u32 = 0x2d20_0002;
/// Cue played before the close event. File `0x5b280`, `FUN_0045b280`.
pub const CLOSE_CUE: u32 = 1;
/// Close event posted through `FUN_00478c90`. File `0x5b280`.
pub const CLOSE_EVENT: SheetEvent = SheetEvent::new(100, 0);

/// What the OK chrome does to the skill-info sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillInfoAction {
    /// Play the OK cue, then close the sheet.
    Close {
        /// Cue index passed to `FUN_00551870`.
        cue: u32,
        /// Close event posted to the parent.
        event: SheetEvent,
    },
}

/// Resolve one skill-info control. Unknown codes have no arm.
#[must_use]
pub const fn action_for(code: u32) -> Option<SkillInfoAction> {
    match code {
        OK_CODE => Some(SkillInfoAction::Close {
            cue: CLOSE_CUE,
            event: CLOSE_EVENT,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CONFIRMED seam guard: OK plays cue 1 and posts close (100, 0)
    /// (`FUN_0045b280`, `ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86`).
    // Tier 0 seam guard (ADR-0012): SkillInfo is a parked sheet with no live
    // 7.55 mount reaching this chrome; the dispatch arm is the whole static
    // behaviour. File 0x5b280,
    // ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86.
    #[test]
    fn skill_info_ok_chrome_plays_cue_one_then_closes_with_event_100() {
        assert_eq!(
            action_for(0x2d20_0002),
            Some(SkillInfoAction::Close {
                cue: 1,
                event: SheetEvent::new(100, 0),
            })
        );
    }
}
