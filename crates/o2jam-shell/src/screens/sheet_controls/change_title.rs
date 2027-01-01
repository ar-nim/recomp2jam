//! Change-title sheet dispatch, ported from `FUN_00459750` (file `0x59750`).
//!
//! The sheet's control dispatcher compares the pressed code and runs one of
//! two arms. OK reads the title edit, refuses a draft that is empty or longer
//! than the edit's own character cap, refuses the unchanged title, refuses a
//! draft that contains a banned word, and refuses an all-space draft; the
//! accepted draft posts request `3000`, clears the edit, closes the sheet and
//! notifies the parent. CANCEL posts the same close event and the same parent
//! notification without reading the draft.
//!
//! Evidence: assembly `ev_6994228c4b7ee0e0c51b113e6caf52202b77f538b70a8c1cea828339fbf10e0a`,
//! notice and table reads inside it; batch
//! `ev_cb3d20402f34bb31cb416c3ed6d6ce1ebaaff6ddfb42056609ed51643433606e`.

use super::SheetEvent;

/// `IDC_BUTTON_CHANGETITLE_OK`. Compare at file `0x597cf`.
pub const OK_CODE: u32 = 0x2a20_0004;
/// `IDC_BUTTON_CHANGETITLE_CANCEL`. Compare at file `0x597db`.
pub const CANCEL_CODE: u32 = 0x2a20_0005;
/// Wire request the accepted arm queues. Stored at file `0x59972`.
pub const REQUEST_ID: u16 = 3_000;
/// Parent notification first argument. Pushed at files `0x599f3`/`0x59a47`.
pub const PARENT_EVENT: u32 = 0xf;
/// Close event both arms post through `FUN_00478c90`. File `0x599e6`.
pub const CLOSE_EVENT: SheetEvent = SheetEvent::new(100, 0);
/// Notice for an empty, over-cap or all-space draft. File `0x5983d`.
pub const NOTICE_EMPTY_OR_TOO_LONG: u32 = 0x0064_4f04;
/// Notice for a draft equal to the staged title. File `0x59883`.
pub const NOTICE_UNCHANGED: u32 = 0x0064_5ea8;
/// Notice for a draft that contains a banned word. File `0x598bf`.
pub const NOTICE_BANNED_WORD: u32 = 0x0064_4f1c;

/// Notice one refused OK arm shows. Each value is the text the exe pushes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeTitleNotice {
    /// Empty draft, draft over the edit cap, or an all-space draft.
    EmptyOrTooLong,
    /// Draft equals the title already staged at `+0x18c`.
    Unchanged,
    /// The banned-word scan matched a table entry.
    BannedWord,
}

/// Text address the arm pushes for one notice.
const fn notice_text(notice: ChangeTitleNotice) -> u32 {
    match notice {
        ChangeTitleNotice::EmptyOrTooLong => NOTICE_EMPTY_OR_TOO_LONG,
        ChangeTitleNotice::Unchanged => NOTICE_UNCHANGED,
        ChangeTitleNotice::BannedWord => NOTICE_BANNED_WORD,
    }
}

/// Parent notification the accepted and the cancel arms both emit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParentNotification {
    /// First argument of the parent virtual, always `0xf`.
    pub event: u32,
    /// The dialog's own word at `+0x10`, passed as the second argument.
    pub dialog_word: u32,
}

/// One change-title press outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeTitleAction {
    /// Queue request `3000`, clear the edit, close, then notify the parent.
    Accept {
        /// Wire request id.
        request: u16,
        /// Close event the arm posts after the request.
        event: SheetEvent,
        /// Notification the arm emits last.
        notification: ParentNotification,
    },
    /// Show one notice and leave the sheet open.
    Refuse {
        /// Rejection branch the arm took.
        reason: ChangeTitleNotice,
        /// Text address the arm pushes before it returns.
        text: u32,
    },
    /// Close and notify the parent, posting no request.
    Cancel {
        /// Close event the arm posts.
        event: SheetEvent,
        /// Notification the arm emits.
        notification: ParentNotification,
    },
}

/// Inputs the OK arm reads. `cap` is the edit control's own character
/// cap at `+0xc8`, which the writer recomputes from the control's
/// rectangle and character advance (`FUN_00517f00`, file `0x117f00`):
/// its numeric value depends on the staged `.bnd` rect and is supplied,
/// never invented here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TitleDraft<'a> {
    /// Title typed into the edit control.
    pub draft: &'a str,
    /// Title already staged at `+0x18c` in the dialog.
    pub current: &'a str,
    /// The edit control's character cap.
    pub cap: usize,
    /// Whether the banned-word table scan matched this draft.
    pub banned_word: bool,
}

/// Resolve one change-title press. Unknown codes have no arm.
#[must_use]
pub fn action_for(
    code: u32,
    draft: &TitleDraft<'_>,
    dialog_word: u32,
) -> Option<ChangeTitleAction> {
    match code {
        OK_CODE => Some(match verdict(draft) {
            Ok(()) => ChangeTitleAction::Accept {
                request: REQUEST_ID,
                event: CLOSE_EVENT,
                notification: notify(dialog_word),
            },
            Err(reason) => ChangeTitleAction::Refuse {
                reason,
                text: notice_text(reason),
            },
        }),
        CANCEL_CODE => Some(ChangeTitleAction::Cancel {
            event: CLOSE_EVENT,
            notification: notify(dialog_word),
        }),
        _ => None,
    }
}

/// The OK arm's gate order. Empty and over-cap share one notice, so an
/// empty draft reports the same branch as an over-long one.
fn verdict(draft: &TitleDraft<'_>) -> Result<(), ChangeTitleNotice> {
    let length = draft.draft.len();
    if length == 0 || length > draft.cap {
        return Err(ChangeTitleNotice::EmptyOrTooLong);
    }
    if draft.draft == draft.current {
        return Err(ChangeTitleNotice::Unchanged);
    }
    if draft.banned_word {
        return Err(ChangeTitleNotice::BannedWord);
    }
    if draft.draft.bytes().all(|byte| byte == b' ') {
        return Err(ChangeTitleNotice::EmptyOrTooLong);
    }
    Ok(())
}

const fn notify(dialog_word: u32) -> ParentNotification {
    ParentNotification {
        event: PARENT_EVENT,
        dialog_word,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft<'a>(draft: &'a str, current: &'a str, cap: usize) -> TitleDraft<'a> {
        TitleDraft {
            draft,
            current,
            cap,
            banned_word: false,
        }
    }

    /// CONFIRMED seam guard: `FUN_00459750` OK posts request 3000,
    /// close event, parent notification 0xf
    /// (`ev_6994228c4b7ee0e0c51b113e6caf52202b77f538b70a8c1cea828339fbf10e0a`).
    // Guard: OK accepts a new draft and posts request 3000, the close event
    // and the parent notification, in that order (FUN_00459750, file 0x59750,
    // ev_6994228c4b7ee0e0c51b113e6caf52202b77f538b70a8c1cea828339fbf10e0a).
    // Seam suffices for now: no emitter posts pump type 0xa (see
    // `docs/parity/coverage/dialogs.md`), so no live leg can reach this arm.
    #[test]
    fn change_title_ok_posts_request_3000_then_closes_and_notifies_the_parent() {
        assert_eq!(
            action_for(OK_CODE, &draft("new title", "old", 20), 47),
            Some(ChangeTitleAction::Accept {
                request: 3_000,
                event: SheetEvent::new(100, 0),
                notification: ParentNotification {
                    event: 0xf,
                    dialog_word: 47,
                },
            })
        );
        assert_eq!(REQUEST_ID, 3000);
        assert_eq!(PARENT_EVENT, 0xf);
    }

    /// CONFIRMED seam guard: empty and over-cap drafts share the first
    /// notice branch at file `0x5983d`
    /// (`ev_6994228c4b7ee0e0c51b113e6caf52202b77f538b70a8c1cea828339fbf10e0a`).
    // Guard: an empty draft and an over-cap draft share the first notice
    // branch at file 0x5983d, so both report `EmptyOrTooLong`
    // (FUN_00459750, file 0x59750, ev_6994228c4b7ee0e0c51b113e6caf52202b77
    // f538b70a8c1cea828339fbf10e0a).
    #[test]
    fn change_title_refuses_an_empty_or_over_cap_draft_with_one_notice() {
        assert_eq!(
            action_for(OK_CODE, &draft("", "old", 20), 0),
            Some(ChangeTitleAction::Refuse {
                reason: ChangeTitleNotice::EmptyOrTooLong,
                text: 0x0064_4f04,
            })
        );
        assert_eq!(
            action_for(OK_CODE, &draft("123456", "old", 5), 0),
            Some(ChangeTitleAction::Refuse {
                reason: ChangeTitleNotice::EmptyOrTooLong,
                text: 0x0064_4f04,
            })
        );
        assert_eq!(
            action_for(OK_CODE, &draft("12345", "old", 5), 0),
            Some(ChangeTitleAction::Accept {
                request: 3_000,
                event: CLOSE_EVENT,
                notification: ParentNotification {
                    event: 0xf,
                    dialog_word: 0,
                },
            })
        );
    }

    /// CONFIRMED seam guard: unchanged check at `0x59883`, banned word
    /// before space scan (`ev_6994228c4b7ee0e0c51b113e6caf52202b77f538b70a8c1cea828339fbf10e0a`).
    // Guard: the unchanged title is refused before the banned-word scan
    // (files 0x59883 and 0x598bf), and a banned word before the space scan
    // (FUN_00459750, file 0x59750, ev_6994228c4b7ee0e0c51b113e6caf52202b
    // 77f538b70a8c1cea828339fbf10e0a).
    #[test]
    fn change_title_gate_order_is_unchanged_then_banned_word_then_spaces() {
        let mut banned_and_equal = draft("old", "old", 20);
        banned_and_equal.banned_word = true;
        assert_eq!(
            action_for(OK_CODE, &banned_and_equal, 0),
            Some(ChangeTitleAction::Refuse {
                reason: ChangeTitleNotice::Unchanged,
                text: 0x0064_5ea8,
            })
        );
        let mut banned_spaces = draft("   ", "old", 20);
        banned_spaces.banned_word = true;
        assert_eq!(
            action_for(OK_CODE, &banned_spaces, 0),
            Some(ChangeTitleAction::Refuse {
                reason: ChangeTitleNotice::BannedWord,
                text: 0x0064_4f1c,
            })
        );
    }

    /// CONFIRMED seam guard: all-space draft reuses the empty notice at
    /// file `0x59958` (`ev_6994228c4b7ee0e0c51b113e6caf52202b77f538b70a8c1cea828339fbf10e0a`).
    // Guard: an all-space draft is an OK-only refusal that reuses the
    // empty/over-cap notice (file 0x59958), not the unchanged notice
    // (FUN_00459750, file 0x59750, ev_6994228c4b7ee0e0c51b113e6caf52202b7
    // 7f538b70a8c1cea828339fbf10e0a).
    #[test]
    fn change_title_refuses_an_all_space_draft_with_the_empty_notice() {
        assert_eq!(
            action_for(OK_CODE, &draft("   ", "old", 20), 0),
            Some(ChangeTitleAction::Refuse {
                reason: ChangeTitleNotice::EmptyOrTooLong,
                text: 0x0064_4f04,
            })
        );
        // A title that merely contains a space is accepted, so the branch
        // counts every byte rather than finding one.
        assert_eq!(
            action_for(OK_CODE, &draft("new title", "old", 20), 0),
            Some(ChangeTitleAction::Accept {
                request: 3_000,
                event: CLOSE_EVENT,
                notification: ParentNotification {
                    event: 0xf,
                    dialog_word: 0,
                },
            })
        );
    }

    /// CONFIRMED seam guard: CANCEL arm at file `0x59a26` posts no
    /// request and emits close plus parent notification
    /// (`ev_6994228c4b7ee0e0c51b113e6caf52202b77f538b70a8c1cea828339fbf10e0a`).
    // Guard: CANCEL reads no draft, posts no request, and emits the same
    // close event and parent notification as the accepted arm
    // (FUN_00459750, file 0x59750, arm at file 0x59a26,
    // ev_6994228c4b7ee0e0c51b113e6caf52202b77f538b70a8c1cea828339fbf10e0a).
    #[test]
    fn change_title_cancel_closes_and_notifies_without_a_request() {
        assert_eq!(
            action_for(CANCEL_CODE, &draft("new", "old", 20), 47),
            Some(ChangeTitleAction::Cancel {
                event: SheetEvent::new(100, 0),
                notification: ParentNotification {
                    event: 0xf,
                    dialog_word: 47,
                },
            })
        );
        assert_eq!(action_for(0x2a20_0006, &draft("new", "old", 20), 47), None);
    }
}
