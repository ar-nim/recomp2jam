//! Note-dialog dispatch, ported from file `0x71430` in 7.55.
//!
//! CLOSE posts event 100; SEARCH asks the parent for focus event 9; REPLY
//! copies a 0x34-byte note body into the draft, sets the reply flag at
//! `+0x370` and refreshes the caption. SAVE posts parent event 57 and
//! then close event 100 unless byte `+0x352` is non-zero (stored note),
//! in which case the exe shows its already-saved notice for 3000 ms and
//! posts no parent event. `FUN_00471430`, VA `0x471430`,
//! `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee`;
//! fresh batch `ev_aea8ab83b0b637315ff21c6db24eb9b153f8f8fe74c75f7ec92cd15bccaa68d1`.

use super::SheetEvent;

/// Close button. File `0x71430`, ev `ev_53972dba…`.
pub const CLOSE_CODE: u32 = 0x8920_0002;
/// Search button. File `0x71430`, ev `ev_53972dba…`.
pub const SEARCH_CODE: u32 = 0x8920_0003;
/// Reply button. File `0x71430`, ev `ev_53972dba…`.
pub const REPLY_CODE: u32 = 0x8920_0009;
/// Save button. File `0x71430`, ev `ev_53972dba…`.
pub const SAVE_CODE: u32 = 0x8920_000A;
/// Cancel uses the close arm too. File `0x71430`, ev `ev_53972dba…`.
pub const CANCEL_CODE: u32 = 0x8920_0008;
/// Event 100 with subtype 0. File `0x478c90`, ev `ev_53972dba…`.
pub const CLOSE_EVENT: SheetEvent = SheetEvent::new(100, 0);
/// Parent focus request. File `0x71430`, ev `ev_53972dba…`.
pub const SEARCH_EVENT: SheetEvent = SheetEvent::new(9, 0);
/// Save's parent event. File `0x71430`, ev `ev_53972dba…`.
pub const SAVE_EVENT: SheetEvent = SheetEvent::new(0x39, 0);
/// Reply copies 52 bytes from `+0x209` to `+0x191`. File `0x71430`, ev `ev_53972dba…`.
pub const REPLY_BODY_BYTES: u32 = 0x34;
/// Reply source offset. File `0x71430`, ev `ev_53972dba…`.
pub const REPLY_SOURCE_OFFSET: u32 = 0x209;
/// Reply destination offset. File `0x71430`, ev `ev_53972dba…`.
pub const REPLY_DESTINATION_OFFSET: u32 = 0x191;
/// Notice lifetime when the note cannot be saved again. File `0x71430`, ev `ev_53972dba…`.
pub const SAVE_NOTICE_MS: u32 = 3000;

/// Two bytes the save and reply arms test before writing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoteDialogState {
    /// Dword `+0x370`: true while the dialog is in reply mode.
    pub reply_mode: bool,
    /// Byte `+0x352`: true when the note is already stored.
    pub already_stored: bool,
}

/// One note-dialog arm's outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteDialogAction {
    /// Close the sheet through event 100.
    Close,
    /// Ask the parent to focus the search edit.
    FocusSearch {
        /// Parent focus event.
        event: SheetEvent,
    },
    /// Copy the stored note into the reply draft and refresh.
    Reply {
        /// Byte count copied by the exe.
        body_bytes: u32,
        /// Reply flag set after the copy.
        reply_mode: bool,
        /// Source byte offset in the stored note.
        source_offset: u32,
        /// Destination byte offset in the reply draft.
        destination_offset: u32,
    },
    /// Post the save event, then close or show the storage notice.
    Save {
        /// Parent event 57, `None` on the already-stored branch.
        event: Option<SheetEvent>,
        /// Close event 100 posted after parent event 57 on the new-note
        /// branch; `None` on the already-stored notice branch.
        close_event: Option<SheetEvent>,
        /// Whether the exe takes the already-stored branch.
        already_stored: bool,
        /// Notice lifetime in milliseconds.
        notice_ms: u32,
    },
}

/// Resolve one note-dialog control. Unknown codes have no arm.
#[must_use]
pub fn action_for(code: u32, state: NoteDialogState) -> Option<NoteDialogAction> {
    match code {
        CLOSE_CODE | CANCEL_CODE => Some(NoteDialogAction::Close),
        SEARCH_CODE => Some(NoteDialogAction::FocusSearch {
            event: SEARCH_EVENT,
        }),
        REPLY_CODE => Some(NoteDialogAction::Reply {
            body_bytes: REPLY_BODY_BYTES,
            reply_mode: true,
            source_offset: REPLY_SOURCE_OFFSET,
            destination_offset: REPLY_DESTINATION_OFFSET,
        }),
        SAVE_CODE => Some(NoteDialogAction::Save {
            event: (!state.already_stored).then_some(SAVE_EVENT),
            close_event: (!state.already_stored).then_some(CLOSE_EVENT),
            already_stored: state.already_stored,
            notice_ms: SAVE_NOTICE_MS,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // tier 0 seam: no live Note dialog mount (ADR-0012); close and search
    // are pinned at `FUN_00471430`, VA `0x471430`,
    // `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee`.
    #[test]
    fn note_close_and_search_post_events_100_and_9() {
        assert_eq!(
            action_for(CLOSE_CODE, NoteDialogState::default()),
            Some(NoteDialogAction::Close)
        );
        assert_eq!(
            action_for(CANCEL_CODE, NoteDialogState::default()),
            Some(NoteDialogAction::Close)
        );
        assert_eq!(CLOSE_EVENT, SheetEvent::new(100, 0));
        assert_eq!(
            action_for(SEARCH_CODE, NoteDialogState::default()),
            Some(NoteDialogAction::FocusSearch {
                event: SheetEvent::new(9, 0),
            })
        );
        assert_eq!(SEARCH_EVENT, SheetEvent::new(9, 0));
    }

    // tier 0 seam: no live sheet mount; reply copies 0x34 bytes from
    // `+0x209` to `+0x191` and sets its flag. `FUN_00471430`, VA
    // `0x471430`,
    // `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee`.
    #[test]
    fn note_reply_copies_the_stored_body_into_the_reply_draft() {
        assert_eq!(
            action_for(REPLY_CODE, NoteDialogState::default()),
            Some(NoteDialogAction::Reply {
                body_bytes: 0x34,
                reply_mode: true,
                source_offset: 0x209,
                destination_offset: 0x191,
            })
        );
    }

    // tier 0 seam: no live sheet mount; a new note posts parent event
    // 0x39 through the parent sink and then `FUN_00478c90(100, 0, 0, 0)`
    // (UI event 100 closes the sheet). Fresh read `FUN_00471430`, VA
    // `0x471430`, file `0x71430`, batch
    // `ev_aea8ab83b0b637315ff21c6db24eb9b153f8f8fe74c75f7ec92cd15bccaa68d1`.
    #[test]
    fn note_save_posts_event_57_and_closes_a_new_note() {
        assert_eq!(
            action_for(SAVE_CODE, NoteDialogState::default()),
            Some(NoteDialogAction::Save {
                event: Some(SheetEvent::new(0x39, 0)),
                close_event: Some(SheetEvent::new(100, 0)),
                already_stored: false,
                notice_ms: 3000,
            })
        );
    }

    // tier 0 seam: no live sheet mount; byte `+0x352` selects the
    // already-saved branch, which posts no parent event and shows the
    // notice for 3000 ms. `FUN_00471430`, VA `0x471430`,
    // `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee`.
    #[test]
    fn note_save_of_a_stored_note_shows_the_three_second_notice() {
        let state = NoteDialogState {
            already_stored: true,
            ..NoteDialogState::default()
        };
        assert_eq!(
            action_for(SAVE_CODE, state),
            Some(NoteDialogAction::Save {
                event: None,
                close_event: None,
                already_stored: true,
                notice_ms: 3000,
            })
        );
    }
}
