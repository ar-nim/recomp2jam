//! Main-sheet chrome dispatch, ported from file `0x61500` in 7.55.
//!
//! The exe reads object bytes: note page `+0x534` (dword `+0x14d`) and
//! note count `+0x538` (dword `+0x14e`), friend page `+0x518` (dword
//! `+0x146`), chat tab `+0x51c` (dword `+0x147`) and panel `+0x53c`
//! (dword `+0x14f`). Evidence
//! `ev_17ec889c1cc868834315c0aa956ff6cb352ae32df075297f6d8b10d97a497f32`,
//! `ev_759285e67bdcf19805919d5d9855e1fc7e3c6775ecba75fc6e45562bea612160`.
//! Its friend rows live in a vector with `0x6a88`-byte records. The
//! close arm reads the pointer at object byte `+0x52c`, copies its
//! dwords `+0xb8`/`+0xbc` through `FUN_00511c70()` into `+0x6a50`/`+0x6a54`
//! of the active record before posting UI event 100. The assembly shows
//! `FUN_00511c70` is called with `ECX = *(parent + 0x528)`; it returns
//! that object's record at `begin(+0x19c) + index(+0x1ac) * 0x6a5c`.
//! Evidence: batch
//! `ev_aea8ab83b0b637315ff21c6db24eb9b153f8f8fe74c75f7ec92cd15bccaa68d1`,
//! assembly
//! `ev_e89a9df5ef486291d2b3d2cedca727d58d10577cce76c99b5cdcee868e9cdd96`.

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
/// Byte offset of the main object's pointer to the selected friend data;
/// its dwords `+0xb8`/`+0xbc` are copied on close. Assembly
/// `ev_e89a9df5ef486291d2b3d2cedca727d58d10577cce76c99b5cdcee868e9cdd96`.
pub const FRIEND_SELECTED_POINTER_OFFSET: u32 = 0x52c;
/// Byte offset of the main object's pointer passed as `ECX` to
/// `FUN_00511c70`, whose record at `+0x6a50`/`+0x6a54` receives the copy.
/// Assembly `ev_e89a9df5...`.
pub const STATE_OBJECT_POINTER_OFFSET: u32 = 0x528;
/// Source byte offsets of the two words copied from the selected friend
/// data on close. `FUN_00461500`, assembly `ev_e89a9df5...`.
pub const FRIEND_COPY_SOURCE_OFFSETS: [u32; 2] = [0xb8, 0xbc];
/// Target byte offsets in the active state record that receive those two
/// words. `FUN_00461500`, assembly `ev_e89a9df5...`.
pub const FRIEND_COPY_TARGET_OFFSETS: [u32; 2] = [0x6a50, 0x6a54];
/// Stride of the state-record vector returned by `FUN_00511c70`.
pub const STATE_RECORD_STRIDE: u32 = 0x6a5c;
/// Byte offset of the state-record vector begin pointer.
pub const STATE_VECTOR_OFFSET: u32 = 0x19c;
/// Byte offset of the active state-record index.
pub const STATE_INDEX_OFFSET: u32 = 0x1ac;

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
    /// Dword `+0x1ac` of the object pointed by byte `+0x528`: index of
    /// the active state record in the vector at `+0x19c`, `0x6a5c` stride.
    pub active_record_index: u32,
    /// Two dwords at `+0xb8`/`+0xbc` of the object pointed by byte `+0x52c`.
    pub selected_friend_words: Option<[u32; 2]>,
}

/// The close arm's two-word copy from the selected friend record into the
/// active state record returned by `FUN_00511c70`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FriendWordCopy {
    /// Index of the selected `0x6a88`-stride friend row.
    pub source_index: u32,
    /// Main object byte offset of the source pointer; `+0x52c`.
    pub source_pointer_offset: u32,
    /// Main object byte offset of the target object pointer; `+0x528`.
    pub state_object_pointer_offset: u32,
    /// Source byte offsets in the pointed data; `[0xb8, 0xbc]`.
    pub source_offsets: [u32; 2],
    /// Two copied dwords in source offset order.
    pub words: [u32; 2],
    /// Dword `+0x1ac` selecting the target record.
    pub target_record_index: u32,
    /// Byte offset of the state-record vector begin pointer.
    pub state_vector_offset: u32,
    /// Byte offset of the state-record index.
    pub state_index_offset: u32,
    /// Stride of the state-record vector.
    pub record_stride: u32,
    /// Target byte offsets in the active record; `[0x6a50, 0x6a54]`.
    pub target_offsets: [u32; 2],
}

/// One chrome arm's outcome, named after the exe call it replaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainChromeAction {
    /// Close: copy the selected friend's words, then post event 100.
    Close {
        /// Record index whose `+0xb8`/`+0xbc` words the exe copies.
        friend_index: Option<u32>,
        /// Two-word copy into the active state record, `None` when no
        /// friend row matched or no words are staged.
        copy: Option<FriendWordCopy>,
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
        CLOSE_CODE => {
            let friend_index = selected_friend(state);
            let copy = friend_index.and_then(|index| {
                state.selected_friend_words.map(|words| FriendWordCopy {
                    source_index: index,
                    source_pointer_offset: FRIEND_SELECTED_POINTER_OFFSET,
                    state_object_pointer_offset: STATE_OBJECT_POINTER_OFFSET,
                    source_offsets: FRIEND_COPY_SOURCE_OFFSETS,
                    words,
                    target_record_index: state.active_record_index,
                    state_vector_offset: STATE_VECTOR_OFFSET,
                    state_index_offset: STATE_INDEX_OFFSET,
                    record_stride: STATE_RECORD_STRIDE,
                    target_offsets: FRIEND_COPY_TARGET_OFFSETS,
                })
            });
            Some(MainChromeAction::Close {
                friend_index,
                copy,
                event: CLOSE_EVENT,
            })
        }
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
    // docs/dialog-frame-states.md). Fresh read of `FUN_00461500` (VA
    // `0x461500`, file `0x61500`) and `FUN_00511c70` (VA `0x511c70`,
    // file `0x111c70`), batch
    // `ev_aea8ab83b0b637315ff21c6db24eb9b153f8f8fe74c75f7ec92cd15bccaa68d1`,
    // assembly
    // `ev_e89a9df5ef486291d2b3d2cedca727d58d10577cce76c99b5cdcee868e9cdd96`:
    // when `chat_tab + friend_page` matches a `0x6a88`-stride row, close
    // reads the pointer at main byte `+0x52c`, copies its dwords `+0xb8`
    // and `+0xbc` through `FUN_00511c70`, and stores them at `+0x6a50`
    // and `+0x6a54` of the record returned for `ECX = *(main + 0x528)`.
    // That helper returns `begin(+0x19c) + index(+0x1ac) * 0x6a5c`; the
    // matched arm then posts UI event 100.
    #[test]
    fn main_close_copies_the_selected_friend_words_and_posts_event_100() {
        let state = ChromeState {
            friend_page: 1,
            friend_pages: 4,
            chat_tab: 2,
            active_record_index: 1,
            selected_friend_words: Some([0x1122_3344, 0x5566_7788]),
            ..ChromeState::default()
        };
        assert_eq!(
            action_for(CLOSE_CODE, state),
            Some(MainChromeAction::Close {
                friend_index: Some(3),
                copy: Some(FriendWordCopy {
                    source_index: 3,
                    source_pointer_offset: FRIEND_SELECTED_POINTER_OFFSET,
                    state_object_pointer_offset: STATE_OBJECT_POINTER_OFFSET,
                    source_offsets: FRIEND_COPY_SOURCE_OFFSETS,
                    words: [0x1122_3344, 0x5566_7788],
                    target_record_index: 1,
                    state_vector_offset: STATE_VECTOR_OFFSET,
                    state_index_offset: STATE_INDEX_OFFSET,
                    record_stride: STATE_RECORD_STRIDE,
                    target_offsets: FRIEND_COPY_TARGET_OFFSETS,
                }),
                event: SheetEvent::new(100, 0),
            })
        );
        assert_eq!(FRIEND_SELECTED_POINTER_OFFSET, 0x52c);
        assert_eq!(STATE_OBJECT_POINTER_OFFSET, 0x528);
        assert_eq!(FRIEND_COPY_SOURCE_OFFSETS, [0xb8, 0xbc]);
        assert_eq!(FRIEND_COPY_TARGET_OFFSETS, [0x6a50, 0x6a54]);
        assert_eq!(STATE_RECORD_STRIDE, 0x6a5c);
        assert_eq!(STATE_VECTOR_OFFSET, 0x19c);
        assert_eq!(STATE_INDEX_OFFSET, 0x1ac);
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
                copy: None,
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
