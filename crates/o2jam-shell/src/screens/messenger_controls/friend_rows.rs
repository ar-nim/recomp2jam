//! Friend-row dispatch, ported from files `0x60730`, `0x60f50` and
//! `0x62670` in 7.55.
//!
//! All eleven `BUTTON2_FRIEND_EXTEND` codes are one contiguous range. The
//! face rect walks eleven rows at a 16-byte stride (`+0xec`/`+0x118` on the
//! friend tab, `+0x300`/`+0x460` on the chat strip), matches the row's
//! nickname against a `0x3c`-stride roster and selects a chat tab. The
//! action rect emits event 25 with the row's formatted text and clears the
//! check byte at `+0x104` on every other row. Batch evidence: `ev_fc93d592…`.

use super::SheetEvent;

/// First friend row. File `0x60730`, ev `ev_fc93d592…`.
pub const FIRST_CODE: u32 = 0x8604_1003;
/// Last friend row. File `0x60730`, ev `ev_fc93d592…`.
pub const LAST_CODE: u32 = 0x8604_100D;
/// The exe loops eleven rows (`0xb`). File `0x60730`, ev `ev_fc93d592…`.
pub const ROW_COUNT: u32 = 0xb;
/// Rect arrays advance one `tagRECT` per row. File `0x60730`, ev `ev_fc93d592…`.
pub const RECT_STRIDE: u32 = 0x10;
/// Face rect array on the friend tab. File `0x60730`, ev `ev_fc93d592…`.
pub const FACE_RECT_BASE: u32 = 0xec;
/// Name rect array on the friend tab. File `0x60730`, ev `ev_fc93d592…`.
pub const NAME_RECT_BASE: u32 = 0x118;
/// Face rect array on the chat strip. File `0x60f50`, ev `ev_fc93d592…`.
pub const CHAT_FACE_RECT_BASE: u32 = 0x300;
/// Action rect array on both strips. File `0x62670`, ev `ev_fc93d592…`.
pub const ACTION_RECT_BASE: u32 = 0x460;
/// Roster nickname records are 60 bytes. File `0x60730`, ev `ev_fc93d592…`.
pub const NICKNAME_STRIDE: u32 = 0x3c;
/// Friend records are `0x6a88` bytes. File `0x60730`, ev `ev_fc93d592…`.
pub const FRIEND_RECORD_STRIDE: u32 = 0x6a88;
/// Check flag byte inside one row control. File `0x60f50`, ev `ev_fc93d592…`.
pub const CHECK_FLAG_OFFSET: u32 = 0x104;
/// Text/event pair emitted by the action rect. File `0x62670`, ev `ev_fc93d592…`.
pub const ROW_TEXT_EVENT: u32 = 0x19;
/// Invite event for a friend with no refusal word. File `0x60730`, ev `ev_fc93d592…`.
pub const INVITE_EVENT: u32 = 0x43;
/// Notice shown when the friend has a refusal word. File `0x60730`, ev `ev_fc93d592…`.
pub const INVITE_BLOCKED_EVENT: u32 = 0x1a;
/// Four visible chat tabs. File `0x60730`, ev `ev_fc93d592…`.
pub const CHAT_TAB_COUNT: u32 = 4;

/// Which of the row's three hit rectangles received the press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FriendHit {
    /// The face/button rect: select the matching chat tab.
    Face,
    /// The name rect: toggle that row's check byte.
    Name,
    /// The action rect: emit the row's text event and mark one row.
    RowAction,
}

/// Inputs the exe reads while walking the roster and row flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FriendRowState {
    /// Roster index whose nickname matches the pressed row's name.
    pub matching_friend_index: Option<u32>,
    /// Row's `+0x4b` word: non-zero means the invite is refused.
    pub invite_blocked: bool,
}

/// One friend-row arm's outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FriendRowAction {
    /// Select the chat tab/page for the matched friend.
    SelectChat {
        /// Row index in `0..11`.
        row: u32,
        /// Friend page written to dword `+0x146`.
        friend_page: u32,
        /// Chat tab written to dword `+0x147`.
        tab: u32,
    },
    /// Toggle the check byte at `+0x104`.
    ToggleCheck {
        /// Row index in `0..11`.
        row: u32,
    },
    /// Mark one row and clear the check byte on the other ten.
    MarkOnlyThisRow {
        /// Row index in `0..11`.
        row: u32,
        /// Event word emitted with the row's formatted text.
        event: SheetEvent,
    },
    /// Ask the parent to invite this friend.
    Invite {
        /// Row index in `0..11`.
        row: u32,
        /// File `0x60730` event 67 with the pressed control code.
        event: SheetEvent,
    },
    /// Show the refusal text instead of inviting.
    InviteBlockedNotice {
        /// Row index in `0..11`.
        row: u32,
        /// File `0x60730` notice event 26.
        event: SheetEvent,
    },
}

/// Resolve one friend-row control. Unknown codes have no arm.
#[must_use]
pub fn action_for(code: u32, hit: FriendHit, state: FriendRowState) -> Option<FriendRowAction> {
    let row = row_for_code(code)?;
    match hit {
        FriendHit::Face => {
            if let Some(friend_index) = state.matching_friend_index {
                let (friend_page, tab) = chat_position(friend_index);
                Some(FriendRowAction::SelectChat {
                    row,
                    friend_page,
                    tab,
                })
            } else if state.invite_blocked {
                Some(FriendRowAction::InviteBlockedNotice {
                    row,
                    event: SheetEvent::new(INVITE_BLOCKED_EVENT, 0),
                })
            } else {
                Some(FriendRowAction::Invite {
                    row,
                    event: SheetEvent::new(INVITE_EVENT, code),
                })
            }
        }
        FriendHit::Name => Some(FriendRowAction::ToggleCheck { row }),
        FriendHit::RowAction => Some(FriendRowAction::MarkOnlyThisRow {
            row,
            event: SheetEvent::new(ROW_TEXT_EVENT, 0),
        }),
    }
}

/// Translate one control code to its zero-based row.
#[must_use]
pub const fn row_for_code(code: u32) -> Option<u32> {
    if code >= FIRST_CODE && code <= LAST_CODE {
        Some(code - FIRST_CODE)
    } else {
        None
    }
}

/// The first four roster friends are the four chat tabs; later friends page the strip.
#[must_use]
pub const fn chat_position(row: u32) -> (u32, u32) {
    if row < CHAT_TAB_COUNT {
        (0, row)
    } else {
        (row - CHAT_TAB_COUNT + 1, CHAT_TAB_COUNT - 1)
    }
}

/// Byte offset of one row's hit rectangle inside the named array.
#[must_use]
pub const fn rect_offset(base: u32, row: u32) -> u32 {
    base + row * RECT_STRIDE
}

#[cfg(test)]
mod tests {
    use super::*;

    // tier 0 seam: no live Messenger sheet mount (ADR-0012); the eleven
    // rows are pinned at file 0x60730, ev_fc93d592ae4f862d79378a5ccdff078174760706f7f6da43692ea71c09fb9409.
    #[test]
    fn all_eleven_friend_rows_share_one_contiguous_dispatch_range() {
        for row in 0..ROW_COUNT {
            assert_eq!(row_for_code(FIRST_CODE + row), Some(row));
        }
        assert_eq!(row_for_code(FIRST_CODE - 1), None);
        assert_eq!(row_for_code(LAST_CODE + 1), None);
    }

    // tier 0 seam: no live sheet mount; the friend tab rects advance by
    // one tagRECT. Exe file 0x60730, ev_fc93d592… .
    #[test]
    fn friend_face_and_name_rect_arrays_have_sixteen_byte_rows() {
        assert_eq!(rect_offset(FACE_RECT_BASE, 3), 0xec + 0x30);
        assert_eq!(rect_offset(NAME_RECT_BASE, 3), 0x118 + 0x30);
        assert_eq!(rect_offset(CHAT_FACE_RECT_BASE, 3), 0x300 + 0x30);
        assert_eq!(rect_offset(ACTION_RECT_BASE, 3), 0x460 + 0x30);
    }

    // tier 0 seam: no live sheet mount; face hits on the first four rows
    // select their chat tab at page zero. File 0x60730, ev_fc93d592… .
    #[test]
    fn face_hit_on_an_early_row_selects_its_chat_tab() {
        let state = FriendRowState {
            matching_friend_index: Some(2),
            ..FriendRowState::default()
        };
        assert_eq!(
            action_for(FIRST_CODE + 2, FriendHit::Face, state),
            Some(FriendRowAction::SelectChat {
                row: 2,
                friend_page: 0,
                tab: 2,
            })
        );
        assert_eq!(NICKNAME_STRIDE, 0x3c);
        assert_eq!(FRIEND_RECORD_STRIDE, 0x6a88);
    }

    // tier 0 seam: no live sheet mount; later roster friends set page=index-3
    // and tab=3. Exe file 0x60730, ev_fc93d592… .
    #[test]
    fn face_hit_on_a_late_row_pages_the_chat_strip_and_keeps_the_last_tab() {
        let state = FriendRowState {
            matching_friend_index: Some(8),
            ..FriendRowState::default()
        };
        assert_eq!(
            action_for(FIRST_CODE + 8, FriendHit::Face, state),
            Some(FriendRowAction::SelectChat {
                row: 8,
                friend_page: 5,
                tab: 3,
            })
        );
        assert_eq!(chat_position(ROW_COUNT - 1), (7, 3));
    }

    // tier 0 seam: no live sheet mount; name/action hits toggle the
    // check byte at +0x104. File 0x60f50 and 0x62670, ev_fc93d592… .
    #[test]
    fn name_hit_toggles_that_rows_check_byte() {
        assert_eq!(
            action_for(FIRST_CODE + 4, FriendHit::Name, FriendRowState::default()),
            Some(FriendRowAction::ToggleCheck { row: 4 })
        );
        assert_eq!(CHECK_FLAG_OFFSET, 0x104);
    }

    // tier 0 seam: no live sheet mount; the action rect emits event 25
    // and clears the other rows. File 0x62670, ev_fc93d592… .
    #[test]
    fn row_action_emits_text_event_25_and_marks_only_the_pressed_row() {
        assert_eq!(
            action_for(LAST_CODE, FriendHit::RowAction, FriendRowState::default()),
            Some(FriendRowAction::MarkOnlyThisRow {
                row: 10,
                event: SheetEvent::new(0x19, 0),
            })
        );
    }

    // tier 0 seam: no live sheet mount; a refused friend shows event 26
    // instead of the invite event. File 0x60730, ev_fc93d592… .
    #[test]
    fn face_hit_sends_invite_event_67_or_shows_the_refusal_notice() {
        assert_eq!(
            action_for(FIRST_CODE, FriendHit::Face, FriendRowState::default()),
            Some(FriendRowAction::Invite {
                row: 0,
                event: SheetEvent::new(0x43, FIRST_CODE),
            })
        );
        let blocked = FriendRowState {
            invite_blocked: true,
            ..FriendRowState::default()
        };
        assert_eq!(
            action_for(FIRST_CODE, FriendHit::Face, blocked),
            Some(FriendRowAction::InviteBlockedNotice {
                row: 0,
                event: SheetEvent::new(0x1a, 0),
            })
        );
    }
}
