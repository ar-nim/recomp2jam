//! Main-sheet chrome dispatch, ported from file `0x61500` in 7.55.
//!
//! The exe reads object bytes: note page `+0x534` (dword `+0x14d`) and
//! note count `+0x538` (dword `+0x14e`), friend page `+0x518` (dword
//! `+0x146`), chat tab `+0x51c` (dword `+0x147`) and panel `+0x53c`
//! (dword `+0x14f`). Evidence
//! `ev_17ec889c1cc868834315c0aa956ff6cb352ae32df075297f6d8b10d97a497f32`,
//! `ev_759285e67bdcf19805919d5d9855e1fc7e3c6775ecba75fc6e45562bea612160`.
//! Its friend rows live in a vector with `0x6a88`-byte records; the close
//! arm copies two words from `+0xb8`/`+0xbc` of the selected record before
//! posting UI event 100.

use super::SheetEvent;

/// Close button. Exe file `0x61500`, ev `ev_77ce5ea5…`.
pub const CLOSE_CODE: u32 = 0x8620_0002;
/// Note page left. Exe file `0x61500`, ev `ev_77ce5ea5…`.
pub const NOTE_PAGE_LEFT_CODE: u32 = 0x8620_0021;
/// Note page right. Exe file `0x61500`, ev `ev_77ce5ea5…`.
pub const NOTE_PAGE_RIGHT_CODE: u32 = 0x8620_0022;
/// Note send. Exe file `0x61500`, ev `ev_77ce5ea5…`.
pub const NOTE_SEND_CODE: u32 = 0x8620_0024;
/// Chat strip up. Exe file `0x61500`, ev `ev_77ce5ea5…`.
pub const CHAT_TAP_UP_CODE: u32 = 0x8620_0034;
/// Chat strip down. Exe file `0x61500`, ev `ev_77ce5ea5…`.
pub const CHAT_TAP_DOWN_CODE: u32 = 0x8620_0035;
/// Friend-add button. Exe file `0x61500`, ev `ev_77ce5ea5…`.
pub const FRIEND_ADD_CODE: u32 = 0x8620_0038;
/// Chat close on a selected friend. Exe file `0x61500`, ev `ev_77ce5ea5…`.
pub const CHAT_CLOSE_CODE: u32 = 0x8620_004D;
/// Friend-list tab. Exe file `0x61500`, ev `ev_77ce5ea5…`.
pub const FRIEND_LIST_TAB_CODE: u32 = 0x8620_1025;
/// Note tab. Exe file `0x61500`, ev `ev_77ce5ea5…`.
pub const NOTE_TAB_CODE: u32 = 0x8620_1026;
/// First of the four chat-room tabs. Exe file `0x61500`, ev `ev_77ce5ea5…`.
pub const CHAT_TAB_FIRST_CODE: u32 = 0x8620_B027;
/// Last of the four chat-room tabs. Exe file `0x61500`, ev `ev_77ce5ea5…`.
pub const CHAT_TAB_LAST_CODE: u32 = 0x8620_B02A;

/// Event 100 with subtype 0, used by the close arm. Exe file `0x478c90`,
/// ev `ev_77ce5ea5…`.
pub const CLOSE_EVENT: SheetEvent = SheetEvent::new(100, 0);
/// Note-send event 24/subtype 4. Exe file `0x61500`, ev `ev_77ce5ea5…`.
pub const NOTE_SEND_EVENT: SheetEvent = SheetEvent::new(0x18, 4);
/// Friend-add event 22/subtype 0. Exe file `0x61500`, ev `ev_77ce5ea5…`.
pub const FRIEND_ADD_EVENT: SheetEvent = SheetEvent::new(0x16, 0);
/// Chat strip shows four tabs. Exe file `0x61500`, ev `ev_77ce5ea5…`.
pub const CHAT_TAB_COUNT: u32 = 4;

/// Page and tab indices read by the chrome arms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChromeState {
    /// Object dword at byte `+0x518` (dword `+0x146`): first visible
    /// friend row.
    pub friend_page: u32,
    /// Count derived from the friend vector stride.
    pub friend_pages: u32,
    /// Object dword at byte `+0x534` (dword `+0x14d`): note page.
    pub note_page: u32,
    /// Object dword at byte `+0x538` (dword `+0x14e`): note page count.
    pub note_pages: u32,
    /// Object dword at byte `+0x51c` (dword `+0x147`): active chat tab.
    pub chat_tab: u32,
}

/// One chrome arm's outcome, named after the exe call it replaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainChromeAction {
    /// Close: copy the selected friend's words, then post event 100.
    Close {
        /// Record index whose `+0xb8`/`+0xbc` words the exe copies.
        friend_index: Option<u32>,
        /// Sheet event posted at the end of the arm.
        event: SheetEvent,
    },
    /// Move the note page by one; caller reloads its eight rows.
    TurnNotePage(i32),
    /// Step the friend page by one and refresh the chat strip.
    StepChatPage(i32),
    /// Post one UI event without changing a page.
    Post(SheetEvent),
    /// Open a chat tab for the selected friend record.
    OpenChat {
        /// Friend record index at `page + tab`.
        friend_index: u32,
    },
    /// Show the friend list.
    SelectFriendList,
    /// Show the note list.
    SelectNoteList,
    /// Show one of the four chat-room tabs.
    SelectChatTab(u32),
}

/// Resolve one main-chrome control. Unknown codes have no arm.
#[must_use]
pub fn action_for(code: u32, state: ChromeState) -> Option<MainChromeAction> {
    match code {
        CLOSE_CODE => Some(MainChromeAction::Close {
            friend_index: selected_friend(state),
            event: CLOSE_EVENT,
        }),
        NOTE_PAGE_LEFT_CODE => (state.note_page > 0).then_some(MainChromeAction::TurnNotePage(-1)),
        NOTE_PAGE_RIGHT_CODE => (state.note_page.checked_add(1)? < state.note_pages)
            .then_some(MainChromeAction::TurnNotePage(1)),
        NOTE_SEND_CODE => Some(MainChromeAction::Post(NOTE_SEND_EVENT)),
        CHAT_TAP_UP_CODE => (state.friend_page > 0).then_some(MainChromeAction::StepChatPage(-1)),
        CHAT_TAP_DOWN_CODE => (state.friend_page.checked_add(CHAT_TAB_COUNT)? < state.friend_pages)
            .then_some(MainChromeAction::StepChatPage(1)),
        FRIEND_ADD_CODE => Some(MainChromeAction::Post(FRIEND_ADD_EVENT)),
        CHAT_CLOSE_CODE => {
            selected_friend(state).map(|friend_index| MainChromeAction::OpenChat { friend_index })
        }
        FRIEND_LIST_TAB_CODE => Some(MainChromeAction::SelectFriendList),
        NOTE_TAB_CODE => Some(MainChromeAction::SelectNoteList),
        CHAT_TAB_FIRST_CODE..=CHAT_TAB_LAST_CODE => {
            Some(MainChromeAction::SelectChatTab(code - CHAT_TAB_FIRST_CODE))
        }
        _ => None,
    }
}

/// The close and chat-close arms both use `page + tab` as their record index.
fn selected_friend(state: ChromeState) -> Option<u32> {
    let index = state.friend_page.checked_add(state.chat_tab)?;
    (index < state.friend_pages).then_some(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    // tier 0 seam: no live Messenger sheet mount exists (ADR-0012,
    // docs/dialog-frame-states.md); `FUN_00461500`, VA `0x461500`,
    // `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee`.
    // OPEN DEVIATION: the exe also copies two words (`+0xb8`/`+0xbc`)
    // from the `in_ECX[0x14b]` record into the `FUN_00511c70()` result;
    // the seam records only the matched friend index. Next evidence
    // step: pin the 0x511c70 target and model the copy.
    #[test]
    fn main_close_copies_the_selected_friend_words_and_posts_event_100() {
        let state = ChromeState {
            friend_page: 1,
            friend_pages: 4,
            chat_tab: 2,
            ..ChromeState::default()
        };
        assert_eq!(
            action_for(CLOSE_CODE, state),
            Some(MainChromeAction::Close {
                friend_index: Some(3),
                event: SheetEvent::new(100, 0),
            })
        );
    }

    // tier 0 seam: no live sheet mount; when no row matches
    // `tab + page` the close arm skips the word copy and still posts
    // event 100 (`FUN_00461500`, VA `0x461500`,
    // `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee`).
    #[test]
    fn main_close_posts_event_100_without_a_friend_when_no_row_is_selected() {
        let state = ChromeState {
            friend_pages: 2,
            friend_page: 2,
            ..ChromeState::default()
        };
        assert_eq!(
            action_for(CLOSE_CODE, state),
            Some(MainChromeAction::Close {
                friend_index: None,
                event: CLOSE_EVENT,
            })
        );
    }

    // tier 0 seam: no live sheet mount; note page arms read byte `+0x534`
    // (dword `+0x14d`) and count byte `+0x538` (`+0x14e`)
    // (`FUN_00461500`, VA `0x461500`,
    // `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee`).
    #[test]
    fn note_page_left_steps_back_but_stops_on_the_first_page() {
        let middle = ChromeState {
            note_page: 2,
            note_pages: 4,
            ..ChromeState::default()
        };
        assert_eq!(
            action_for(NOTE_PAGE_LEFT_CODE, middle),
            Some(MainChromeAction::TurnNotePage(-1))
        );
        let first = ChromeState {
            note_pages: 4,
            ..ChromeState::default()
        };
        assert_eq!(action_for(NOTE_PAGE_LEFT_CODE, first), None);
    }

    // tier 0 seam: no live sheet mount; right arm checks page+1 < count
    // (`FUN_00461500`, VA `0x461500`,
    // `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee`).
    #[test]
    fn note_page_right_steps_forward_but_stops_on_the_last_page() {
        let middle = ChromeState {
            note_page: 0,
            note_pages: 2,
            ..ChromeState::default()
        };
        assert_eq!(
            action_for(NOTE_PAGE_RIGHT_CODE, middle),
            Some(MainChromeAction::TurnNotePage(1))
        );
        let last = ChromeState {
            note_page: 1,
            note_pages: 2,
            ..ChromeState::default()
        };
        assert_eq!(action_for(NOTE_PAGE_RIGHT_CODE, last), None);
    }

    // tier 0 seam: no live sheet mount; send posts `0x18/4`, friend-add
    // posts `0x16/0` through the event builder (`FUN_00461500`,
    // `FUN_00478c90`, VA `0x461500`,
    // `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee`).
    #[test]
    fn note_send_and_friend_add_post_their_exe_event_pairs() {
        assert_eq!(
            action_for(NOTE_SEND_CODE, ChromeState::default()),
            Some(MainChromeAction::Post(SheetEvent::new(0x18, 4)))
        );
        assert_eq!(
            action_for(FRIEND_ADD_CODE, ChromeState::default()),
            Some(MainChromeAction::Post(SheetEvent::new(0x16, 0)))
        );
    }

    // tier 0 seam: no live sheet mount; up requires `page > 0`, down
    // requires `page + 4 <` the 0x6a88 vector record count
    // (`FUN_00461500`, VA `0x461500`,
    // `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee`).
    #[test]
    fn chat_tap_up_and_down_step_one_friend_page_within_the_vector() {
        let state = ChromeState {
            friend_page: 1,
            friend_pages: 8,
            ..ChromeState::default()
        };
        assert_eq!(
            action_for(CHAT_TAP_UP_CODE, state),
            Some(MainChromeAction::StepChatPage(-1))
        );
        assert_eq!(
            action_for(CHAT_TAP_DOWN_CODE, state),
            Some(MainChromeAction::StepChatPage(1))
        );
        let top = ChromeState {
            friend_pages: 8,
            ..ChromeState::default()
        };
        assert_eq!(action_for(CHAT_TAP_UP_CODE, top), None);
        let bottom = ChromeState {
            friend_page: 4,
            friend_pages: 8,
            ..ChromeState::default()
        };
        assert_eq!(action_for(CHAT_TAP_DOWN_CODE, bottom), None);
    }

    // tier 0 seam: no live sheet mount; chat close indexes the vector at
    // `page + tab` and dispatches event 0x4f (`FUN_00461500`,
    // `FUN_00468650`, VA `0x461500`,
    // `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee`).
    #[test]
    fn chat_close_opens_the_friend_at_page_plus_tab() {
        let state = ChromeState {
            friend_page: 2,
            friend_pages: 6,
            chat_tab: 1,
            ..ChromeState::default()
        };
        assert_eq!(
            action_for(CHAT_CLOSE_CODE, state),
            Some(MainChromeAction::OpenChat { friend_index: 3 })
        );
    }

    // tier 0 seam: no live sheet mount; tab arms clear the panel word at
    // byte `+0x53c` (dword `+0x14f`) (`FUN_00461500`, VA `0x461500`,
    // `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee`).
    #[test]
    fn friend_and_note_tabs_select_their_main_panels() {
        assert_eq!(
            action_for(FRIEND_LIST_TAB_CODE, ChromeState::default()),
            Some(MainChromeAction::SelectFriendList)
        );
        assert_eq!(
            action_for(NOTE_TAB_CODE, ChromeState::default()),
            Some(MainChromeAction::SelectNoteList)
        );
    }

    // tier 0 seam: no live sheet mount; the four chat tab codes
    // `0x8620b027..2a` map to indices 0..3 (`FUN_00461500`, VA `0x461500`,
    // `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee`).
    #[test]
    fn four_chat_tabs_map_to_indices_zero_through_three() {
        for index in 0..CHAT_TAB_COUNT {
            assert_eq!(
                action_for(CHAT_TAB_FIRST_CODE + index, ChromeState::default()),
                Some(MainChromeAction::SelectChatTab(index))
            );
        }
        assert_eq!(
            action_for(CHAT_TAB_LAST_CODE + 1, ChromeState::default()),
            None
        );
    }
}
