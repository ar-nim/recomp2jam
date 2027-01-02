//! Production dispatch for the seven Messenger control families.
//!
//! The 7.55 main-sheet mount has no qualified capture (ADR-0012), so this
//! module is a client-side sheet stand-in: it routes staged `.bnd` control
//! codes through the same arm functions the static pins guard. It claims
//! no exe mount frame. These sheets emit no wire frame: the whisper
//! picker only selects the peer and switches Room to whisper mode; the
//! Room chat edit's Enter arm later builds the 2017 body.

// The audit resolves a path call by its crate name; alias our own
// crate so the production callers name the same key as the port.
use crate as o2jam_shell;

use super::super::messenger_controls::SheetEvent;
use super::super::messenger_controls::{
    emotion, friend_rows, main_chrome, nickname, note_dialog, note_rows, whisper,
};
use crate::avatar::ScenePlacement;
use crate::staging::MessengerSheet;

/// First UI-event word of our six client-side sheet openers. The exe's
/// `WM_APP+0x32` table pins `0x12`–`0x14` only; these words are ours and
/// stay OPEN until a mount capture names the exe's own openers.
pub const SHEET_UI_EVENT_FIRST: u16 = 0x16;
/// Number of client-side sheet openers in that table.
pub const SHEET_UI_EVENT_COUNT: u16 = 6;

/// One client-side Messenger sheet that can own a staged control press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessengerControlSheet {
    /// Main sheet: chrome, friend rows and note rows.
    Main,
    /// Friend-add sheet: nickname lookup.
    FriendAdd,
    /// Note dialog: close/search/reply/save.
    Note,
    /// Whisper sheet stand-in (exe sheet is not staged).
    Whisper,
    /// Emotion pager stand-in (exe sheet is not staged).
    Emotion,
    /// Nickname lookup stand-in over the friend-add geometry.
    Nickname,
}

impl MessengerControlSheet {
    /// UI event that opens this sheet in our window hub.
    #[must_use]
    pub const fn ui_event(self) -> u16 {
        SHEET_UI_EVENT_FIRST + self.ordinal() as u16
    }

    /// Sheet whose parsed rects supply this stand-in's geometry.
    #[must_use]
    pub const fn staged_geometry(self) -> MessengerSheet {
        match self {
            Self::Main | Self::FriendAdd | Self::Note => match self.ordinal() {
                0 => MessengerSheet::Main,
                1 => MessengerSheet::FriendAdd,
                _ => MessengerSheet::Note,
            },
            Self::Whisper => MessengerSheet::Question,
            Self::Emotion => MessengerSheet::PopUpMenu,
            Self::Nickname => MessengerSheet::FriendAdd,
        }
    }

    /// Position in the client-side opener table.
    #[must_use]
    const fn ordinal(self) -> u8 {
        match self {
            Self::Main => 0,
            Self::FriendAdd => 1,
            Self::Note => 2,
            Self::Whisper => 3,
            Self::Emotion => 4,
            Self::Nickname => 5,
        }
    }
}

/// Which rectangle of a row panel received the press. The exe's three
/// arrays are internal to one staged `SET` parent, so the client-side
/// stand-in names the sub-hit from the staged control id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MessengerControlHit {
    /// A control with one hit rectangle (the common case).
    #[default]
    Basic,
    /// Friend face/button rectangle.
    FriendFace,
    /// Friend name rectangle.
    FriendName,
    /// Friend action rectangle.
    FriendAction,
    /// Note body rectangle.
    NoteBody,
    /// Note sender rectangle.
    NoteName,
    /// Note date rectangle.
    NoteDate,
}

/// Resolve the sub-hit from a staged row placement's id and code.
#[must_use]
pub fn hit_for_placement(placement: &ScenePlacement) -> MessengerControlHit {
    if o2jam_shell::screens::messenger_controls::friend_rows::row_for_code(placement.code).is_some()
    {
        if placement.id.contains("ACTION") {
            MessengerControlHit::FriendAction
        } else if placement.id.contains("NAME") {
            MessengerControlHit::FriendName
        } else {
            MessengerControlHit::FriendFace
        }
    } else if o2jam_shell::screens::messenger_controls::note_rows::row_for_code(placement.code)
        .is_some()
    {
        if placement.id.contains("DATE") {
            MessengerControlHit::NoteDate
        } else if placement.id.contains("NAME") {
            MessengerControlHit::NoteName
        } else {
            MessengerControlHit::NoteBody
        }
    } else {
        MessengerControlHit::Basic
    }
}

/// Mutable state the exe keeps in the main-sheet object's dwords.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessengerControlState {
    chrome: main_chrome::ChromeState,
    friend: friend_rows::FriendRowState,
    note: note_rows::NoteRowState,
    pager: emotion::EmotionPager,
    whisper: whisper::WhisperForm,
    nickname: nickname::NicknameRequest,
    last_event: Option<SheetEvent>,
    last_close_event: Option<SheetEvent>,
    last_event_code: Option<u32>,
    last_note_argument: Option<u32>,
    nickname_post: Option<u32>,
    selected_row_offset: Option<u32>,
    friend_copy: Option<main_chrome::FriendWordCopy>,
}

impl Default for MessengerControlState {
    fn default() -> Self {
        Self {
            chrome: main_chrome::ChromeState {
                friend_pages: friend_rows::ROW_COUNT,
                note_pages: 1,
                ..main_chrome::ChromeState::default()
            },
            friend: friend_rows::FriendRowState::default(),
            note: note_rows::NoteRowState {
                tab_word: note_rows::NOTE_TAB_WORD,
                note_page: 0,
            },
            pager: emotion::EmotionPager {
                page_count: 10,
                ..emotion::EmotionPager::default()
            },
            whisper: whisper::WhisperForm::default(),
            nickname: nickname::NicknameRequest::default(),
            last_event: None,
            last_close_event: None,
            last_event_code: None,
            last_note_argument: None,
            nickname_post: None,
            selected_row_offset: None,
            friend_copy: None,
        }
    }
}

impl MessengerControlState {
    /// Active chat tab, painted by the main sheet.
    #[must_use]
    pub const fn chat_tab(&self) -> u32 {
        self.chrome.chat_tab
    }

    /// Active note page, painted by the main sheet.
    #[must_use]
    pub const fn note_page(&self) -> u32 {
        self.chrome.note_page
    }

    /// Active emotion page, painted by the pager stand-in.
    #[must_use]
    pub const fn emotion_page(&self) -> u32 {
        self.pager.page
    }

    /// Last parent event code posted by any family.
    #[must_use]
    pub const fn last_event(&self) -> Option<SheetEvent> {
        self.last_event
    }

    /// Last close event posted by an arm (new-note save posts 100 after 57).
    #[must_use]
    pub const fn last_close_event(&self) -> Option<SheetEvent> {
        self.last_close_event
    }

    /// Last bare event code (note rows post `0x35`).
    #[must_use]
    pub const fn last_event_code(&self) -> Option<u32> {
        self.last_event_code
    }

    /// Second argument of the last note-row parent call
    /// (`row + note_page * 8`).
    #[must_use]
    pub const fn last_note_argument(&self) -> Option<u32> {
        self.last_note_argument
    }

    /// Nickname lookup event staged by a valid search press.
    #[must_use]
    pub const fn nickname_post(&self) -> Option<u32> {
        self.nickname_post
    }

    /// Byte offset of the row rectangle that answered the last press.
    #[must_use]
    pub const fn selected_row_offset(&self) -> Option<u32> {
        self.selected_row_offset
    }

    /// Two-word copy the last close arm staged into the active record.
    #[must_use]
    pub const fn last_friend_copy(&self) -> Option<main_chrome::FriendWordCopy> {
        self.friend_copy
    }

    /// Fold one set of staged inputs into the exe's dwords and forms.
    pub fn apply_inputs(&mut self, inputs: MessengerControlInputs) {
        self.friend.matching_friend_index = inputs.matching_friend;
        self.chrome.selected_friend_words = inputs.selected_friend_words;
        self.chrome.active_record_index = inputs.active_record_index;
        self.note.tab_word = if inputs.note_tab {
            note_rows::NOTE_TAB_WORD
        } else {
            0
        };
        self.whisper = whisper::WhisperForm {
            recipient: inputs.recipient,
        };
        self.nickname = inputs.nickname;
    }

    /// Apply one family's resolved outcome to the staged state.
    fn apply(&mut self, sheet: MessengerControlSheet, effect: MessengerControlEffect) {
        match effect {
            MessengerControlEffect::Main(action) => self.apply_main(action),
            MessengerControlEffect::Friend(action) => self.apply_friend(action),
            MessengerControlEffect::NoteRow(action) => self.apply_note_row(action),
            MessengerControlEffect::NoteDialog(action) => self.apply_note_dialog(action),
            MessengerControlEffect::Whisper(action) => self.apply_whisper(action),
            MessengerControlEffect::Emotion(action) => self.apply_emotion(action),
            MessengerControlEffect::Nickname(action) => self.apply_nickname(action),
        }
        let _ = sheet;
    }

    fn apply_main(&mut self, action: main_chrome::MainChromeAction) {
        use main_chrome::MainChromeAction as Action;
        match action {
            Action::Close { event, copy, .. } => {
                self.last_event = Some(event);
                self.friend_copy = copy;
            }
            Action::TurnNotePage(delta) => {
                self.chrome.note_page = add_page(self.chrome.note_page, delta);
                self.note.note_page = self.chrome.note_page;
            }
            Action::StepChatPage(delta) => {
                self.chrome.friend_page = add_page(self.chrome.friend_page, delta);
            }
            Action::Post(event) => self.last_event = Some(event),
            Action::OpenChat { friend_index } => {
                self.chrome.chat_tab = friend_index % main_chrome::CHAT_TAB_COUNT;
            }
            Action::SelectFriendList => self.note.tab_word = 0,
            Action::SelectNoteList => {
                self.note.tab_word = note_rows::NOTE_TAB_WORD;
                self.note.note_page = self.chrome.note_page;
            }
            Action::SelectChatTab(tab) => self.chrome.chat_tab = tab,
        }
    }

    fn apply_friend(&mut self, action: friend_rows::FriendRowAction) {
        use friend_rows::FriendRowAction as Action;
        match action {
            Action::SelectChat {
                friend_page, tab, ..
            } => {
                self.chrome.friend_page = friend_page;
                self.chrome.chat_tab = tab;
            }
            Action::ToggleCheck { row, flag_offset } => {
                self.selected_row_offset = Some(
                    o2jam_shell::screens::messenger_controls::friend_rows::rect_offset(
                        flag_offset,
                        row,
                    ),
                );
            }
            Action::MarkOnlyThisRow { row, event } => {
                self.selected_row_offset = Some(
                    o2jam_shell::screens::messenger_controls::friend_rows::rect_offset(
                        friend_rows::ACTION_RECT_BASE,
                        row,
                    ),
                );
                self.last_event = Some(event);
            }
            Action::Invite { event, .. } | Action::InviteBlockedNotice { event, .. } => {
                self.last_event = Some(event);
            }
        }
    }

    fn apply_note_row(&mut self, action: note_rows::NoteRowAction) {
        match action {
            note_rows::NoteRowAction::Select {
                row,
                event,
                argument,
            } => {
                self.last_event_code = Some(event);
                self.last_note_argument = Some(argument);
                self.selected_row_offset = Some(
                    o2jam_shell::screens::messenger_controls::note_rows::rect_offset(
                        note_rows::BODY_RECT_BASE,
                        row,
                    ),
                );
            }
            note_rows::NoteRowAction::ShowText {
                row,
                subtype,
                event,
            } => {
                self.last_event = Some(event);
                self.selected_row_offset = Some(
                    o2jam_shell::screens::messenger_controls::note_rows::rect_offset(
                        if subtype == note_rows::NAME_SUBTYPE {
                            note_rows::NAME_RECT_BASE
                        } else {
                            note_rows::DATE_RECT_BASE
                        },
                        row,
                    ),
                );
            }
        }
    }

    fn apply_note_dialog(&mut self, action: note_dialog::NoteDialogAction) {
        use note_dialog::NoteDialogAction as Action;
        match action {
            Action::Close => self.last_event = Some(note_dialog::CLOSE_EVENT),
            Action::FocusSearch { event } => self.last_event = Some(event),
            Action::Reply { .. } => {}
            Action::Save {
                event, close_event, ..
            } => {
                if let Some(event) = event {
                    self.last_event = Some(event);
                }
                self.last_close_event = close_event;
            }
        }
    }

    fn apply_whisper(&mut self, action: whisper::WhisperAction) {
        match action {
            whisper::WhisperAction::SelectPeer {
                close_event,
                parent_event,
                ..
            } => {
                self.last_event = Some(parent_event);
                self.last_close_event = Some(close_event);
            }
            whisper::WhisperAction::Cancel {
                event,
                parent_event,
                ..
            } => {
                self.last_event = Some(parent_event);
                self.last_close_event = Some(event);
            }
        }
    }

    fn apply_emotion(&mut self, action: emotion::EmotionAction) {
        match action {
            emotion::EmotionAction::Close { event, .. } => self.last_event = Some(event),
            emotion::EmotionAction::TurnPage { page, .. } => self.pager.page = page,
        }
    }

    fn apply_nickname(&mut self, action: nickname::NicknameLookupOutcome) {
        if let nickname::NicknameLookupOutcome::PostAndClose { event_code, close } = action {
            self.nickname_post = Some(event_code);
            self.last_event = Some(close);
        }
    }
}

/// Inputs a live caller stages before a control press. The default
/// stands for a bare sheet with no matched roster row or typed text.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MessengerControlInputs {
    /// Roster index matched by the pressed friend row.
    pub matching_friend: Option<u32>,
    /// Whether the note list is the active panel.
    pub note_tab: bool,
    /// Recipient typed into the whisper stand-in.
    pub recipient: String,
    /// Two dwords at `+0xb8`/`+0xbc` of the object pointed by main byte
    /// `+0x52c` (the close arm's source).
    pub selected_friend_words: Option<[u32; 2]>,
    /// Dword `+0x1ac` of the object pointed by main byte `+0x528`.
    pub active_record_index: u32,
    /// Candidate and word-list flags for nickname lookup.
    pub nickname: nickname::NicknameRequest,
}

/// One family's resolved outcome, kept whole so a guard can name the arm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessengerControlEffect {
    /// Main-sheet chrome arm.
    Main(main_chrome::MainChromeAction),
    /// Friend-row arm.
    Friend(friend_rows::FriendRowAction),
    /// Note-row arm.
    NoteRow(note_rows::NoteRowAction),
    /// Note-dialog arm.
    NoteDialog(note_dialog::NoteDialogAction),
    /// Whisper-sheet arm.
    Whisper(whisper::WhisperAction),
    /// Emotion-pager arm.
    Emotion(emotion::EmotionAction),
    /// Nickname-lookup arm.
    Nickname(nickname::NicknameLookupOutcome),
}

/// Signed page step to an unsigned page, without wrapping past zero.
fn add_page(page: u32, delta: i32) -> u32 {
    if delta < 0 {
        page.saturating_sub(delta.unsigned_abs())
    } else {
        page.saturating_add(u32::try_from(delta).unwrap_or(0))
    }
}

/// Resolve one staged control on one open stand-in sheet.
#[must_use]
pub fn dispatch(
    sheet: MessengerControlSheet,
    code: u32,
    hit: MessengerControlHit,
    state: &MessengerControlState,
) -> Option<MessengerControlEffect> {
    match sheet {
        MessengerControlSheet::Main => {
            let chrome = o2jam_shell::screens::messenger_controls::main_chrome::action_for(
                code,
                state.chrome,
            );
            if chrome.is_some() {
                return chrome.map(MessengerControlEffect::Main);
            }
            o2jam_shell::screens::messenger_controls::friend_rows::action_for(
                code,
                friend_hit(hit),
                state.friend,
            )
            .map(MessengerControlEffect::Friend)
            .or_else(|| {
                o2jam_shell::screens::messenger_controls::note_rows::action_for(
                    code,
                    note_hit(hit),
                    state.note,
                )
                .map(MessengerControlEffect::NoteRow)
            })
        }
        MessengerControlSheet::FriendAdd | MessengerControlSheet::Nickname => {
            o2jam_shell::screens::messenger_controls::nickname::action_for(code, &state.nickname)
                .map(MessengerControlEffect::Nickname)
        }
        MessengerControlSheet::Note => {
            o2jam_shell::screens::messenger_controls::note_dialog::action_for(
                code,
                Default::default(),
            )
            .map(MessengerControlEffect::NoteDialog)
        }
        MessengerControlSheet::Whisper => {
            o2jam_shell::screens::messenger_controls::whisper::action_for(code, &state.whisper)
                .map(MessengerControlEffect::Whisper)
        }
        MessengerControlSheet::Emotion => {
            o2jam_shell::screens::messenger_controls::emotion::action_for(code, state.pager)
                .map(MessengerControlEffect::Emotion)
        }
    }
}

/// Apply one resolved control and answer with the effect that ran.
pub fn dispatch_and_apply(
    sheet: MessengerControlSheet,
    code: u32,
    hit: MessengerControlHit,
    state: &mut MessengerControlState,
) -> Option<MessengerControlEffect> {
    let effect = dispatch(sheet, code, hit, state)?;
    state.apply(sheet, effect.clone());
    Some(effect)
}

fn friend_hit(hit: MessengerControlHit) -> friend_rows::FriendHit {
    match hit {
        MessengerControlHit::FriendName => friend_rows::FriendHit::Name,
        MessengerControlHit::FriendAction => friend_rows::FriendHit::RowAction,
        _ => friend_rows::FriendHit::Face,
    }
}

fn note_hit(hit: MessengerControlHit) -> note_rows::NoteRowHit {
    match hit {
        MessengerControlHit::NoteName => note_rows::NoteRowHit::Name,
        MessengerControlHit::NoteDate => note_rows::NoteRowHit::Date,
        _ => note_rows::NoteRowHit::Body,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screens::messenger_controls::main_chrome::{
        CLOSE_CODE, FRIEND_COPY_SOURCE_OFFSETS, FRIEND_COPY_TARGET_OFFSETS,
        FRIEND_SELECTED_POINTER_OFFSET, STATE_INDEX_OFFSET, STATE_OBJECT_POINTER_OFFSET,
        STATE_RECORD_STRIDE, STATE_VECTOR_OFFSET,
    };

    /// Fresh `FUN_00461500` assembly
    /// `ev_e89a9df5ef486291d2b3d2cedca727d58d10577cce76c99b5cdcee868e9cdd96`
    /// (batch `ev_aea8ab83b0b637315ff21c6db24eb9b153f8f8fe74c75f7ec92cd15bccaa68d1`):
    /// close reads the pointer at main byte `+0x52c`, copies its dwords
    /// `+0xb8`/`+0xbc` into the active record returned for the pointer at
    /// `+0x528` (`+0x19c` vector, `+0x1ac` index, `0x6a5c` stride) at
    /// `+0x6a50`/`+0x6a54`, then posts UI event 100. This test wires the
    /// staged inputs through dispatch and asserts the copy lands.
    #[test]
    fn main_close_copy_is_wired_through_dispatch_inputs() {
        let mut state = MessengerControlState::default();
        state.apply_inputs(MessengerControlInputs {
            selected_friend_words: Some([0x1122_3344, 0x5566_7788]),
            active_record_index: 2,
            ..MessengerControlInputs::default()
        });
        let effect = dispatch_and_apply(
            MessengerControlSheet::Main,
            CLOSE_CODE,
            MessengerControlHit::Basic,
            &mut state,
        );
        assert!(matches!(
            effect,
            Some(MessengerControlEffect::Main(main_chrome::MainChromeAction::Close {
                friend_index: Some(0),
                copy: Some(_),
                event,
            })) if event == SheetEvent::new(100, 0)
        ));
        let copy = state.last_friend_copy().expect("close copies staged words");
        assert_eq!(copy.source_index, 0);
        assert_eq!(copy.source_pointer_offset, FRIEND_SELECTED_POINTER_OFFSET);
        assert_eq!(copy.source_pointer_offset, 0x52c);
        assert_eq!(
            copy.state_object_pointer_offset,
            STATE_OBJECT_POINTER_OFFSET
        );
        assert_eq!(copy.state_object_pointer_offset, 0x528);
        assert_eq!(copy.source_offsets, FRIEND_COPY_SOURCE_OFFSETS);
        assert_eq!(copy.source_offsets, [0xb8, 0xbc]);
        assert_eq!(copy.words, [0x1122_3344, 0x5566_7788]);
        assert_eq!(copy.target_record_index, 2);
        assert_eq!(copy.state_vector_offset, 0x19c);
        assert_eq!(copy.state_vector_offset, STATE_VECTOR_OFFSET);
        assert_eq!(copy.state_index_offset, 0x1ac);
        assert_eq!(copy.state_index_offset, STATE_INDEX_OFFSET);
        assert_eq!(copy.record_stride, 0x6a5c);
        assert_eq!(copy.record_stride, STATE_RECORD_STRIDE);
        assert_eq!(copy.target_offsets, FRIEND_COPY_TARGET_OFFSETS);
        assert_eq!(copy.target_offsets, [0x6a50, 0x6a54]);
        assert_eq!(state.last_event(), Some(SheetEvent::new(100, 0)));
    }
}
