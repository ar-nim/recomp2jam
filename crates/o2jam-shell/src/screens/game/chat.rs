//! Chat drafts, lobby panels, and the slash grammar behind one seam
//! (#139). The game seam keeps flow, dialog focus, and song-caption
//! lookup; this module owns chat words and their pure decisions.

pub use super::super::paint::ChatSendMode;
use super::super::paint::{ChannelChatMessage, WaitingChatMessage};
use super::{MAX_CHAT_INPUT_CHARS, MAX_MAIN_ROOM_CHAT_ROWS, MAX_WAITING_CHAT_ROWS};
use crate::screen::Screen;
use crate::screens::messenger::NativeRoomFriendHost;
use o2jam_net::message::{GameMode, KeyMode, RoomUserListEntry};
use o2jam_net::rooms::{
    Announcement, MainRoomAdminMessage, MainRoomUserMessage, RankNotification, ReceiveWhisper,
    RoomListEntry, SendMainRoomMessage, SendWaitingMessage, SendWhisper, SendWhisperResponse,
    WaitingAdminMessage, WaitingUserMessage,
};

/// Hint lines the exe posts into the room chat list on room
/// entry, in posting order. Room entry `FUN_0048e990` (VA
/// `0x48e990`, file `0x8e990`, REA
/// `ev_1f0f19b79c0efb1fd51ce28601f5d4b8bb980ef02732b8b7ba175ed33b83b704`)
/// clears the `IDC_LIST_SROOM_CHAT` list, then — while the worker
/// poll `FUN_00505130` (file `0x105130`, REA
/// `ev_2d16606cfe51e1082e094d272e3f2269814d8b85043c6a43527dd9b0ca321d0d`)
/// reads zero — posts these four CP949 literals through
/// `FUN_00479010(line, 0, 2)` (push sites files
/// `0x8eda8`/`0x8edbc`/`0x8edd0`/`0x8ede4`, VAs `0x647ca4`/
/// `0x647c78`/`0x647c54`/`0x647c24`; 7.55 sha256
/// `83a04541…72c823b`). The poller's nonzero arm posts a loaded
/// entry list instead (`FUN_005051a0(1, …)`, stride `0x1c`) — that
/// list's producer is OPEN (next step: trace the worker behind
/// `FUN_005051a0`); the pinned room frame shows this default arm.
pub(super) const ROOM_ENTRY_HINT_LINES: [&str; 4] = [
    "/w 받는사람 내용 : 귓말 보내기",
    "F7               : 이펙트 2D/3D 모드 설정",
    "F8               : 커서 모드 설정",
    "F9               : 이퀄라이져 ON/OFF 로 전환",
];

/// Parsed chat draft behind the lobby/waiting slash grammar: the exe
/// lobbies its 2017 whisper send behind `/w`, `/r`, `/h`, `/help`
/// literals (VAs `0x647d60`+, send at file `0x8fa02`), and the waiting
/// room sends 2017 the same way (files `0xb8ffc`/`0xb9369`). Unknown
/// commands fall back to plain chat, so only these four tokens divert.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlashCommand {
    /// The draft is empty: nothing to send, so the scene may advance.
    Empty,
    /// Plain chat: the 2012 (Channel) or 3011 (waiting) body.
    Chat(String),
    /// Whisper: the 2017 recipient plus text.
    Whisper {
        /// Named addressee (`/w` name, or the last peer for `/r`).
        recipient: String,
        /// Whisper text (the words after the name).
        content: String,
    },
    /// Help (`/h`, `/help`): local only, no packet.
    Help,
}

/// Split a `/`-draft into its command token plus the rest
/// (`/w bob hi` to `("w", " bob hi")`). `None` while the draft
/// names no command at all.
fn split_command_token(draft: &str) -> Option<(&str, &str)> {
    let body = draft.strip_prefix('/')?;
    let end = body.find(char::is_whitespace).unwrap_or(body.len());
    Some((body.get(..end)?, body.get(end..).unwrap_or("")))
}

/// Split a `/w` tail into name plus text (`"  bob   hi there "` to
/// `("bob", "hi there")`; extra gaps collapse, ends trim).
/// `None` while the name or the text is missing — the draft then
/// falls back to plain chat.
fn parse_whisper_rest(rest: &str) -> Option<(String, String)> {
    let name_start = rest.find(|c: char| !c.is_whitespace())?;
    let unprefixed = rest.get(name_start..)?;
    let name_end = unprefixed
        .find(char::is_whitespace)
        .unwrap_or(unprefixed.len());
    let recipient = unprefixed.get(..name_end)?;
    if recipient.is_empty() {
        return None;
    }
    let content = unprefixed.get(name_end..)?.trim();
    if content.is_empty() {
        return None;
    }
    Some((recipient.to_owned(), content.to_owned()))
}

/// Split a `/r` tail against the last whisper peer (the tail is the
/// whole text). `None` with no peer or no text — the draft then
/// falls back to plain chat.
fn parse_reply_text(rest: &str, reply_to: Option<&str>) -> Option<(String, String)> {
    let peer = reply_to.filter(|peer| !peer.is_empty())?;
    let content = rest.trim();
    if content.is_empty() {
        return None;
    }
    Some((peer.to_owned(), content.to_owned()))
}

/// Parse one draft through the slash grammar. The draft stays whole
/// for `Chat` (unknown or incomplete commands send as-is); `Help`
/// carries no packet; `Empty` names the empty draft.
fn parse_slash_draft(draft: &str, reply_to: Option<&str>) -> SlashCommand {
    if draft.is_empty() {
        return SlashCommand::Empty;
    }
    if !draft.starts_with('/') {
        return SlashCommand::Chat(draft.to_owned());
    }
    let Some((command, rest)) = split_command_token(draft) else {
        return SlashCommand::Chat(draft.to_owned());
    };
    match command {
        "w" => parse_whisper_rest(rest).map_or_else(
            || SlashCommand::Chat(draft.to_owned()),
            |(recipient, content)| SlashCommand::Whisper { recipient, content },
        ),
        "r" => parse_reply_text(rest, reply_to).map_or_else(
            || SlashCommand::Chat(draft.to_owned()),
            |(recipient, content)| SlashCommand::Whisper { recipient, content },
        ),
        "h" | "help" => SlashCommand::Help,
        _ => SlashCommand::Chat(draft.to_owned()),
    }
}

/// The two waiting messenger lamps (`0x1650006B/6C`) share one alert
/// pulse: `FUN_004c0690` starts an 800 ms animation when its argument
/// is non-zero and the lamp is idle, and resets both lamps to their
/// rest frame when it is zero (files `0xc06a0`-`0xc071a`). The pulse
/// source is a messenger notification; the shell has no backend for it,
/// so the on-edge is a named seam and only the off-edge is wired to the
/// staged MESSENGER press (dispatcher file `0xb81e0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct MessengerLamp {
    alert_until_ms: Option<u64>,
}

impl MessengerLamp {
    /// Start (or restart) the 800 ms alert pulse.
    fn pulse(&mut self, now_ms: u64) {
        self.alert_until_ms = Some(now_ms.saturating_add(800));
    }

    /// Reset to the rest frame.
    fn clear(&mut self) {
        self.alert_until_ms = None;
    }

    /// True while the alert animation stands at `now_ms`.
    #[must_use]
    fn lit_at(self, now_ms: u64) -> bool {
        self.alert_until_ms.is_some_and(|end| now_ms < end)
    }
}

/// Result of an IME composition cancel (`FUN_00519fe0`, VA `0x519fe0`
/// / file `0x119fe0`): no context means no notification is sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ImeCancelOutcome {
    #[default]
    NoContext,
    Cancelled,
}

/// Exe single-line edit character gate: `FUN_00519a00`'s default arm
/// appends only when the WM_CHAR word is above `0x1f`; backspace `8` and
/// the ignored keys are handled in their own cases. This is a numeric
/// threshold, not Unicode `is_control`, so `0x7f` passes. Fresh evidence
/// `ev_3d47ff8fdcef8cca9afe12884badbc181503b010b69e783d890091330dd19711`.
fn edit_accepts_char(typed: char) -> bool {
    typed > '\u{1f}'
}

/// The caret/selection pair of one edit control. The exe stores these
/// as two words and clamps both against a maximum (`FUN_00519640`,
/// VA `0x519640` / file `0x119640`); typed text extends the end word
/// by its byte count (`FUN_0051a080`, VA `0x51a080` / file `0x11a080`).
#[derive(Debug, Clone, Default)]
struct EditCursor {
    selection_start: i32,
    selection_end: i32,
    composition_pending: bool,
}

impl EditCursor {
    /// Move the caret to the end when this control is active; a
    /// different active control leaves an empty selection
    /// (`FUN_00518fa0`, VA `0x518fa0` / file `0x118fa0`).
    fn activate(&mut self, active: bool, text_len: usize, maximum: usize) {
        let end = if active { text_len } else { 0 };
        self.set_range(0, end, maximum);
    }

    /// Clamp both words into `0..=maximum` (`FUN_00519640`).
    fn set_range(&mut self, start: usize, end: usize, maximum: usize) {
        let maximum = i32::try_from(maximum).unwrap_or(i32::MAX);
        let start = i32::try_from(start).unwrap_or(i32::MAX).min(maximum);
        let end = i32::try_from(end).unwrap_or(i32::MAX).min(maximum);
        self.selection_start = start.max(0);
        self.selection_end = end.max(0);
    }

    /// Append typed bytes and advance the end word by that count
    /// (`FUN_0051a080`).
    fn append_typed(&mut self, typed: &str) -> usize {
        let appended = typed.len();
        let byte_count = i32::try_from(appended).unwrap_or(i32::MAX);
        self.selection_end = self.selection_end.saturating_add(byte_count);
        self.selection_start = self.selection_end;
        appended
    }

    /// Pull the end word back over one erased character.
    fn erase_last(&mut self, byte_count: usize) {
        let removed = i32::try_from(byte_count).unwrap_or(i32::MAX);
        self.selection_end = self.selection_end.saturating_sub(removed).max(0);
        self.selection_start = self.selection_end;
    }

    /// Cancel a pending composition only when a context exists
    /// (`FUN_00519fe0`).
    fn cancel_composition(&mut self, has_context: bool) -> ImeCancelOutcome {
        if !has_context {
            return ImeCancelOutcome::NoContext;
        }
        let was_pending = self.composition_pending;
        self.composition_pending = false;
        if was_pending {
            ImeCancelOutcome::Cancelled
        } else {
            ImeCancelOutcome::NoContext
        }
    }

    /// Reset the draft with a composition flag of zero.
    fn reset_to_end(&mut self, byte_len: usize) {
        self.selection_start = 0;
        self.selection_end = i32::try_from(byte_len).unwrap_or(i32::MAX);
        self.composition_pending = false;
    }
}

/// One lobby chat panel that carries the main-room feed: the unsent
/// draft line plus the live history, oldest first. The Channel scene
/// and the Room lobby each own one (the room's chat IS the main-room
/// chat, ticket #37: `SendMainRoomMessage` 2012 out, 2013/2014 in), so
/// the row folding, the draft cap, and the history bound live here
/// once.
#[derive(Debug, Clone, Default)]
pub struct LobbyChatPanel {
    draft: String,
    history: Vec<ChannelChatMessage>,
    edit: EditCursor,
}

impl LobbyChatPanel {
    /// Unsent draft line (the 2012 content source).
    #[must_use]
    pub fn draft(&self) -> &str {
        &self.draft
    }

    /// Live history rows, oldest first (empty until a packet arrives).
    #[must_use]
    pub fn history(&self) -> &[ChannelChatMessage] {
        &self.history
    }

    /// Type one character into the draft: words at or below `0x1f`
    /// never enter the line and the draft stops at
    /// [`MAX_CHAT_INPUT_CHARS`] characters (`FUN_00519a00`,
    /// `ev_3d47ff8fdcef8cca9afe12884badbc181503b010b69e783d890091330dd19711`).
    fn type_char(&mut self, typed: char) {
        if !edit_accepts_char(typed) || self.draft.chars().count() >= MAX_CHAT_INPUT_CHARS {
            return;
        }
        self.edit.activate(true, self.draft.len(), self.draft.len());
        let mut encoded = [0u8; 4];
        self.edit.append_typed(typed.encode_utf8(&mut encoded));
        self.draft.push(typed);
    }

    /// Erase the last draft character (Backspace; one whole character,
    /// never half of a multibyte one).
    fn erase_char(&mut self) {
        if let Some(removed) = self.draft.pop() {
            self.edit.erase_last(removed.len_utf8());
        }
    }

    /// Stage the draft line, truncated to [`MAX_CHAT_INPUT_CHARS`].
    fn set_draft(&mut self, line: &str) {
        self.draft = line.chars().take(MAX_CHAT_INPUT_CHARS).collect();
        self.edit.reset_to_end(self.draft.len());
    }

    /// Forget the unsent draft, including an unfinished composition.
    fn clear_draft(&mut self) {
        let _ = self.edit.cancel_composition(false);
        self.draft.clear();
        self.edit = EditCursor::default();
    }

    /// Append one row and bound the history to
    /// [`MAX_MAIN_ROOM_CHAT_ROWS`] (oldest rows drop first).
    fn push_row(&mut self, row: ChannelChatMessage) {
        self.history.push(row);
        let overflow = self.history.len().saturating_sub(MAX_MAIN_ROOM_CHAT_ROWS);
        self.history.drain(..overflow);
    }

    /// Drop every history row (the exe clears the room chat list
    /// with `FUN_00511ce0(0)` before the entry hints post).
    fn clear_history(&mut self) {
        self.history.clear();
    }

    /// Outgoing 2012 body for the draft (`None` while the draft is
    /// empty, so no empty send is invented).
    #[must_use]
    fn send_message(&self) -> Option<SendMainRoomMessage> {
        if self.draft.is_empty() {
            return None;
        }
        Some(SendMainRoomMessage {
            content: self.draft.as_bytes().to_vec(),
        })
    }

    /// Outgoing 2017 whisper body for the draft (`None` while the draft
    /// or the recipient is empty, so no empty send is invented).
    #[must_use]
    fn whisper_message(&self, recipient: &str) -> Option<SendWhisper> {
        if self.draft.is_empty() || recipient.is_empty() {
            return None;
        }
        Some(SendWhisper {
            recipient: recipient.to_owned(),
            content: self.draft.clone(),
        })
    }
}

/// Notify type used by both page-to-game EventBridge arms (`0x12`).
pub const WEB_NOTIFY_TYPE: u16 = 0x12;
/// Notify id the billing host sends on document complete (`0x1bbd`).
pub const WEB_NOTIFY_DOCUMENT_COMPLETE: u16 = 0x1bbd;
/// Page suffix the billing host compares before forwarding the cached
/// URL (`0x57f510`, file `0x24ded4`).
pub const BILLING_BUTTONS_URL_SUFFIX: &str = "billing/imsi/buttons.asp";

/// The cached URL the native billing flow forwards as one `0x12` /
/// `0x1bbd` report-back. No custom URL protocol is invented here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebDocumentNotify {
    url: String,
}

impl WebDocumentNotify {
    /// Exe `FUN_0057f510`/`FUN_0057f6c0` compare the completed address
    /// at `this+0x1c` with the requested address at `this+0x81c`
    /// case-insensitively over the completed length; on equality they
    /// post `(0x12, 0x1bbd, requested)` (ev
    /// `ev_25965468194672efa326897e9918d363c4fd9374adc591d116ec84959eb236c5`).
    /// The `buttons.asp` literal only clears the two recognition flags;
    /// it is not a notify gate.
    #[must_use]
    pub fn from_completed_url(url: &str) -> Option<Self> {
        Self::from_navigation(url, url)
    }

    /// Navigation-complete test: `completed` equals the requested
    /// address over the completed prefix (case-insensitive); the
    /// notify carries the requested address.
    #[must_use]
    pub fn from_navigation(completed: &str, requested: &str) -> Option<Self> {
        let done = completed.as_bytes();
        requested
            .as_bytes()
            .get(..done.len())
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(done))
            .then(|| Self {
                url: requested.to_owned(),
            })
    }

    /// The cached location the exe forwards.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Notify body: the ANSI location bytes, with no order id appended.
    #[must_use]
    pub fn payload(&self) -> Vec<u8> {
        self.url.as_bytes().to_vec()
    }
}

/// Which lobby chat panel a call addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LobbyChat {
    /// Channel scene panel.
    Channel,
    /// Room lobby panel (staged `IDC_LIST_SROOM_CHAT`).
    Room,
}

impl LobbyChat {
    /// Panel the on-screen scene owns (`None`: the scene shows no lobby
    /// chat panel).
    #[must_use]
    pub fn of_screen(screen: Screen) -> Option<Self> {
        match screen {
            Screen::Channel => Some(Self::Channel),
            Screen::Room => Some(Self::Room),
            _ => None,
        }
    }
}

/// One 2018 delivery report the shell can show without guessing a
/// caption: the server's invalid word, recipient, and echoed text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhisperDelivery {
    /// Server's `invalid` word (`true` = nobody heard the whisper).
    pub delivered: bool,
    /// Recipient the 2017 request named.
    pub recipient: String,
    /// Echoed text, absent for an undelivered whisper.
    pub content: Option<String>,
}

/// Negative 3003 JoinWaiting result words and their one-OK captions.
/// The handler is `0x55cad0` (file `0x15cad0`), REA analysis
/// `ev_62dc049e5d6545ca23f881a2f39729001d500bb97b815b823c30ce813bcfb8fb`
/// and addendum `ev_5336dbe5254d48f17d33ad7ed0b4fa0789916c58000848416bc3de2d0fc881f3`;
/// per-caption offsets and IDs are in `docs/pins/input-msg.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinAnswerRefusal {
    /// No such room number (file `0x24d928`).
    InvalidRoomNumber,
    /// Free users cannot enter the all-song room (`0x24d958`).
    AllSongFreeUser,
    /// Game already in progress (`0x24d988`).
    GameInProgress,
    /// Room full (`0x24d9a0`), shared by two result codes.
    RoomFull,
    /// Wrong password (`0x24d9b8`).
    WrongPassword,
    /// Single room cannot be entered (`0x24d9d0`).
    SingleRoom,
    /// Failure asks the player to contact an administrator (`0x24d9f4`).
    AdministratorContact,
}

impl JoinAnswerRefusal {
    /// Interpret one raw 3003 result word. Codes outside the pinned
    /// set have no caption here, so they stay unmapped.
    #[must_use]
    pub fn for_result_code(code: u32) -> Option<Self> {
        match code {
            INVALID_ROOM_NUMBER_CODE => Some(Self::InvalidRoomNumber),
            ALL_SONG_FREE_USER_CODE => Some(Self::AllSongFreeUser),
            GAME_IN_PROGRESS_CODE => Some(Self::GameInProgress),
            FULL_MINUS_SIX_CODE | FULL_MINUS_FOUR_CODE => Some(Self::RoomFull),
            WRONG_PASSWORD_CODE => Some(Self::WrongPassword),
            SINGLE_ROOM_CODE => Some(Self::SingleRoom),
            ADMINISTRATOR_CONTACT_CODE => Some(Self::AdministratorContact),
            _ => None,
        }
    }

    /// Exact CP949 caption bytes for the one-OK sheet. No caption is
    /// invented for an unmapped result.
    #[must_use]
    pub fn message(self) -> &'static [u8] {
        match self {
            Self::InvalidRoomNumber => INVALID_ROOM_NUMBER,
            Self::AllSongFreeUser => ALL_SONG_FREE_USER,
            Self::GameInProgress => GAME_IN_PROGRESS,
            Self::RoomFull => ROOM_FULL_3003,
            Self::WrongPassword => WRONG_PASSWORD_3003,
            Self::SingleRoom => SINGLE_ROOM,
            Self::AdministratorContact => ADMINISTRATOR_CONTACT,
        }
    }
}

/// Result words are two's-complement negatives on the wire: -8 .. -1.
const INVALID_ROOM_NUMBER_CODE: u32 = 0xFFFF_FFF8;
const ALL_SONG_FREE_USER_CODE: u32 = 0xFFFF_FFF9;
const FULL_MINUS_SIX_CODE: u32 = 0xFFFF_FFFA;
const GAME_IN_PROGRESS_CODE: u32 = 0xFFFF_FFFB;
const FULL_MINUS_FOUR_CODE: u32 = 0xFFFF_FFFC;
const WRONG_PASSWORD_CODE: u32 = 0xFFFF_FFFD;
const SINGLE_ROOM_CODE: u32 = 0xFFFF_FFFE;
const ADMINISTRATOR_CONTACT_CODE: u32 = 0xFFFF_FFFF;

const INVALID_ROOM_NUMBER: &[u8] = &[
    0xC0, 0xDF, 0xB8, 0xF8, 0xB5, 0xC8, 0x20, 0xB9, 0xE6, 0xB9, 0xF8, 0xC8, 0xA3, 0x20, 0xC0, 0xD4,
    0xB4, 0xCF, 0xB4, 0xD9, 0x2E, 0x20, 0xB4, 0xD9, 0xBD, 0xC3, 0x20, 0xC0, 0xD4, 0xC0, 0xE5, 0xC0,
    0xBB, 0x20, 0xBD, 0xC3, 0xB5, 0xB5, 0xC7, 0xD8, 0xC1, 0xD6, 0xBC, 0xBC, 0xBF, 0xE4,
];
const ALL_SONG_FREE_USER: &[u8] = &[
    0xB9, 0xAB, 0xB7, 0xE1, 0xC0, 0xCC, 0xBF, 0xEB, 0xC0, 0xDA, 0xB4, 0xC2, 0x20, 0xC0, 0xFC, 0xB0,
    0xEE, 0xC0, 0xCC, 0xBF, 0xEB, 0xB9, 0xE6, 0xBF, 0xA1, 0x20, 0xC0, 0xD4, 0xC0, 0xE5, 0xC7, 0xCF,
    0xBD, 0xC7, 0x20, 0xBC, 0xF6, 0x20, 0xBE, 0xF8, 0xBD, 0xC0, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E,
];
const GAME_IN_PROGRESS: &[u8] = &[
    0xB0, 0xD4, 0xC0, 0xD3, 0xC0, 0xCC, 0x20, 0xC1, 0xF8, 0xC7, 0xE0, 0x20, 0xC1, 0xDF, 0x20, 0xC0,
    0xD4, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E,
];
const ROOM_FULL_3003: &[u8] = &[
    0xB9, 0xE6, 0xC0, 0xCE, 0xBF, 0xF8, 0xC0, 0xCC, 0x20, 0xB8, 0xF0, 0xB5, 0xCE, 0x20, 0xC3, 0xA1,
    0xBD, 0xC0, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E,
];
const WRONG_PASSWORD_3003: &[u8] = &[
    0xC6, 0xD0, 0xBD, 0xBA, 0xBF, 0xF6, 0xB5, 0xE5, 0xB0, 0xA1, 0x20, 0xC6, 0xB2, 0xB8, 0xB3, 0xB4,
    0xCF, 0xB4, 0xD9, 0x2E,
];
const SINGLE_ROOM: &[u8] = &[
    0xBD, 0xCC, 0xB1, 0xDB, 0x20, 0xB7, 0xEB, 0xC0, 0xCC, 0xB6, 0xF3, 0xBC, 0xAD, 0x20, 0xB5, 0xE9,
    0xBE, 0xEE, 0xB0, 0xA5, 0x20, 0xBC, 0xF6, 0x20, 0xBE, 0xF8, 0xBD, 0xC0, 0xB4, 0xCF, 0xB4, 0xD9,
    0x2E,
];
const ADMINISTRATOR_CONTACT: &[u8] = &[
    0x5B, 0xBD, 0xC7, 0xC6, 0xD0, 0x5D, 0xC0, 0xCC, 0x20, 0xB8, 0xDE, 0xBD, 0xC3, 0xC1, 0xF6, 0xB8,
    0xA6, 0x20, 0xBA, 0xB8, 0xBD, 0xC3, 0xB8, 0xE9, 0x20, 0xB0, 0xFC, 0xB8, 0xAE, 0xC0, 0xDA, 0xBF,
    0xA1, 0xB0, 0xD4, 0x20, 0xB9, 0xAE, 0xC0, 0xC7,
];

/// Gate reasons the Room row press refuses locally, named by the exe's
/// pinned message bytes (`docs/pins/room-waiting.md`, `0x493a50`). A
/// started room is not one of them: the senior REA pass found no local
/// caption or refusal branch, so the 3003 answer owns that caption.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomJoinRefusal {
    /// Locked row (caption at file `0x248178`).
    Password,
    /// Level window excludes the player (file `0x248190`).
    Level { min: i32, max: i32 },
    /// No free seat (file `0x248250`).
    Full,
    /// Game-info still loading: row state byte `+0x04` reads 3
    /// (caption file `0x248208`).
    Loading,
    /// PT shortfall (notice file `0x6481e8`): row skill scan misses,
    /// song flags `& 7` clear, `0x77ee28 < 10` and `0x768b34 == 0`.
    Premium,
    /// 7Key room below the level in its caption (file `0x248280`).
    SevenKeys,
    /// Song the catalog does not name (file `0x248330`).
    UnregisteredSong,
    /// Live-mode row while the relay word stands (caption file
    /// `0x244d98`, the NORMAL-only notice).
    RelayDown,
}

/// The held room-list message bytes, read from the pinned 7.55 image
/// (sha256 `83a04541…72c823b`; REA `ev_92af29…`, file offsets
/// `0x248178`..`0x248330`). Own-words meanings are on the variants.
impl RoomJoinRefusal {
    fn template(self) -> &'static [u8] {
        match self {
            Self::Password => PASSWORD_REQUIRED,
            Self::Level { .. } => LEVEL_WINDOW,
            Self::Full => ROOM_FULL,
            Self::Loading => GAME_INFO_LOADING,
            Self::Premium => NEED_PT,
            Self::SevenKeys => SEVEN_KEY_LEVEL,
            Self::UnregisteredSong => UNREGISTERED_SONG,
            Self::RelayDown => RELAY_DOWN_NOTICE,
        }
    }

    /// CP949 bytes for the one-OK sheet of a local refusal.
    #[must_use]
    pub fn message(self) -> Vec<u8> {
        let template = self.template();
        let values: Vec<Vec<u8>> = match self {
            Self::Level { min, max } => {
                vec![min.to_string().into_bytes(), max.to_string().into_bytes()]
            }
            _ => Vec::new(),
        };
        let mut message = Vec::with_capacity(template.len());
        let mut index = 0;
        let mut value = 0;
        while index < template.len() {
            if template[index] == b'%'
                && index + 1 < template.len()
                && matches!(template[index + 1], b'd' | b's')
            {
                if let Some(part) = values.get(value) {
                    message.extend_from_slice(part);
                    value += 1;
                } else {
                    // The full-room caption's `%s` argument is not
                    // pinned; keep the literal rather than invent one.
                    message.extend_from_slice(&template[index..index + 2]);
                }
                index += 2;
                continue;
            }
            message.push(template[index]);
            index += 1;
        }
        message
    }
}

/// Row-state byte whose press arm posts the game-info-loading
/// caption (`FUN_00493a50`, record byte `+0x04` compared against 3;
/// `docs/room-enums.md` row layout, REA `ev_7cc11cab…`).
const ROOM_LOADING_STATE_BYTE: u8 = 3;

/// Which pinned gate refuses one wire row, if any, in the exe's
/// `FUN_00493a50` (VA `0x493a50` / file `0x93a50`, REA
/// `ev_7cc11cab3d51d841647c3bd32afd055715ae424dd1f7f4654ff112d0911e8b38`
/// and `ev_da620e3b75744c06f377a96ad9a9894cd80f8844421f746881d112330592351e`;
/// exe sha256 `83a04541…72c823b`) arm order: the relay-down arm
/// first (relay word `[0x768358] + 0x10410` reads 1 AND the record
/// game-mode byte `+0x8e` reads 1 = Live posts the NORMAL-only
/// notice at file `0x244d98`), then the unregistered-song search,
/// then — only while the key-mode byte `+0x8d` reads 0 (3Key) or 2
/// (7Key) — the 7Key level floor, full room (users byte `+0x91`
/// equals capacity byte `+0x90`), game-info loading (state byte
/// `+0x04` reads 3), the PT arm, the level window (both bound bytes
/// nonzero), and the password dialog last. A 5Key row skips every
/// in-gate arm (the relay arm sits outside it). The relay source
/// is the boot probe the fuse carries (`relay_down`). The PT arm
/// reads the exact exe conjunction (`FUN_00493a50`, VA `0x493a50`,
/// file `0x93a50`, REA
/// `ev_ca7447f0d3ddd4ecb19c1494d34e228758175269aa678288be995508beece152`):
/// first the row skill vector scan (row `+0x9c`..`+0xa0`, stride 4;
/// lower 28-bit id looked up through item catalog `FUN_0052dba0`
/// stride `0x184`, record byte `+10` (`ring_kind`) equal to `1` and
/// word high nibble zero); if that scan misses and the catalog song
/// record's flags `+0x15c & 7` are zero, the refusal needs
/// `DAT_0077ee28 < 10` **and** `DAT_00768b34 == 0` and posts
/// `0x6481e8`. It never reads the wire row's `premium` flag. A boot
/// without the 2001 identity has no local level (`None`): level arms
/// then cannot refuse, matching the previous shell source rule.
#[must_use]
pub(super) fn room_join_refusal_for(
    room: &RoomListEntry,
    player_level: Option<i32>,
    ctx: &RoomJoinGateContext,
) -> Option<RoomJoinRefusal> {
    if ctx.relay_down && room.game_mode == GameMode::Live as u8 {
        return Some(RoomJoinRefusal::RelayDown);
    }
    if !ctx.song_known {
        return Some(RoomJoinRefusal::UnregisteredSong);
    }
    if room.key_mode != KeyMode::ThreeKeys as u8 && room.key_mode != KeyMode::SevenKeys as u8 {
        return None;
    }
    const SEVEN_KEY_MIN_LEVEL: i32 = 4;
    if room.key_mode == KeyMode::SevenKeys as u8
        && player_level.is_some_and(|level| level < SEVEN_KEY_MIN_LEVEL)
    {
        return Some(RoomJoinRefusal::SevenKeys);
    }
    if room.user_count == room.capacity {
        return Some(RoomJoinRefusal::Full);
    }
    if room.state_code == ROOM_LOADING_STATE_BYTE {
        return Some(RoomJoinRefusal::Loading);
    }
    if let Some(charts) = ctx.song_charts {
        if !ctx.skill_grants_pt && charts & 0x7 == 0 && ctx.pt_level_word < 10 && ctx.pass_word == 0
        {
            return Some(RoomJoinRefusal::Premium);
        }
    }
    if room.min_level != 0 && room.max_level != 0 {
        let inside = player_level.is_none_or(|level| {
            i32::from(room.min_level) <= level && level <= i32::from(room.max_level)
        });
        if !inside {
            return Some(RoomJoinRefusal::Level {
                min: i32::from(room.min_level),
                max: i32::from(room.max_level),
            });
        }
    }
    if room.has_password {
        return Some(RoomJoinRefusal::Password);
    }
    None
}

/// Shell inputs to the `FUN_00493a50` PT arm, one word per exe read:
/// catalog song lookup, the row skill scan result, `0x77ee28`,
/// `0x768b34` and the relay word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RoomJoinGateContext {
    /// Whether the staged catalog holds the row's song id.
    pub(super) song_known: bool,
    /// Catalog record `+0x15c` low chart bits; `None` when no song
    /// record is staged (the shell's id-0 no-song fixture).
    pub(super) song_charts: Option<u8>,
    /// Row skill scan granted PT access (item kind 1, high nibble 0).
    pub(super) skill_grants_pt: bool,
    /// Exe `DAT_0077ee28` (writer OPEN, default 0).
    pub(super) pt_level_word: i32,
    /// Exe `DAT_00768b34` (staged pass word, default 0).
    pub(super) pass_word: u32,
    /// Exe relay-down word `[0x768358] + 0x10410`.
    pub(super) relay_down: bool,
}

/// Relay-down NORMAL-only notice (file `0x244d98`, 89 bytes; the
/// same literal the relay tick posts on scene 5/10 and the
/// LIVEBATTLE toggle refusal posts, REA
/// `ev_da123e0885662b381d092f1faaf34b19678738022028c1c718eec2de2faea585`).
const RELAY_DOWN_NOTICE: &[u8] = &[
    0xB3, 0xD7, 0xC6, 0xAE, 0xBF, 0xF6, 0xC5, 0xA9, 0x20, 0xB0, 0xFC, 0xB7, 0xC3, 0x20, 0xB9, 0xAE,
    0xC1, 0xA6, 0xB0, 0xA1, 0x20, 0xB9, 0xDF, 0xBB, 0xFD, 0xC7, 0xCF, 0xBF, 0xA9, 0x20, 0x0A, 0x20,
    0x4E, 0x4F, 0x52, 0x4D, 0x41, 0x4C, 0x20, 0xB8, 0xF0, 0xB5, 0xE5, 0xB8, 0xB8, 0x20, 0xC8, 0xB0,
    0xBC, 0xBA, 0xC8, 0xAD, 0x20, 0xB5, 0xCB, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E, 0x20, 0x0A, 0x20, 0x20,
    0x28, 0x20, 0x4C, 0x49, 0x56, 0x45, 0x20, 0x42, 0x41, 0x54, 0x54, 0x4C, 0x45, 0x20, 0xC0, 0xCC,
    0xBF, 0xEB, 0x20, 0xBA, 0xD2, 0xB0, 0xA1, 0x20, 0x29,
];
const PASSWORD_REQUIRED: &[u8] = &[
    0xC6, 0xD0, 0xBD, 0xBA, 0xBF, 0xF6, 0xB5, 0xE5, 0xB8, 0xA6, 0x20, 0xC0, 0xD4, 0xB7, 0xC2, 0xC7,
    0xCF, 0xBC, 0xBC, 0xBF, 0xE4,
];
const LEVEL_WINDOW: &[u8] = &[
    0x5B, 0xC1, 0xA4, 0xBA, 0xB8, 0x5D, 0xB7, 0xB9, 0xBA, 0xA7, 0xC0, 0xCC, 0x20, 0xB8, 0xC2, 0xC1,
    0xF6, 0x20, 0xBE, 0xCA, 0xBD, 0xC0, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E, 0x0A, 0x0A, 0xC0, 0xD4, 0xC0,
    0xE5, 0xC7, 0xCF, 0xBD, 0xC7, 0x20, 0xBC, 0xF6, 0x20, 0xC0, 0xD6, 0xB4, 0xC2, 0x20, 0xB7, 0xB9,
    0xBA, 0xA7, 0xC0, 0xBA, 0x20, 0x0A, 0x0A, 0x25, 0x64, 0xB7, 0xB9, 0xBA, 0xA7, 0xBF, 0xA1, 0xBC,
    0xAD, 0x20, 0x25, 0x64, 0xB7, 0xB9, 0xBA, 0xA7, 0xB1, 0xEE, 0xC1, 0xF6, 0x20, 0xC0, 0xD4, 0xB4,
    0xCF, 0xB4, 0xD9, 0x2E,
];
const ROOM_FULL: &[u8] = &[
    0xB9, 0xE6, 0xC0, 0xCE, 0xBF, 0xF8, 0xC0, 0xCC, 0x20, 0xB8, 0xF0, 0xB5, 0xCE, 0x20, 0xC3, 0xA1,
    0xBD, 0xC0, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20,
    0x20, 0x20, 0x0A, 0x0A, 0x28, 0x25, 0x73, 0x29,
];
const GAME_INFO_LOADING: &[u8] = &[
    0xB0, 0xD4, 0xC0, 0xD3, 0xC1, 0xA4, 0xBA, 0xB8, 0x20, 0xB7, 0xCE, 0xB5, 0xF9, 0xC1, 0xDF, 0x20,
    0xBB, 0xF3, 0xC5, 0xC2, 0xBF, 0xA9, 0xBC, 0xAD, 0x0A, 0xC0, 0xD4, 0xC0, 0xE5, 0xC7, 0xD2, 0x20,
    0xBC, 0xF6, 0x20, 0xBE, 0xF8, 0xBD, 0xC0, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E, 0x0A, 0xC0, 0xE1, 0xBD,
    0xC3, 0xC8, 0xC4, 0x20, 0xB4, 0xD9, 0xBD, 0xC3, 0x20, 0xBD, 0xC3, 0xB5, 0xB5, 0xC7, 0xD8, 0xC1,
    0xD6, 0xBC, 0xBC, 0xBF, 0xE4, 0x2E,
];
const NEED_PT: &[u8] = &[
    0x50, 0x54, 0x28, 0xC6, 0xF7, 0xC0, 0xCE, 0xC6, 0xAE, 0x29, 0xB0, 0xA1, 0x20, 0xBA, 0xCE, 0xC1,
    0xB7, 0xC7, 0xD5, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E,
];
const SEVEN_KEY_LEVEL: &[u8] = &[
    0xC0, 0xE1, 0xB1, 0xF1, 0x21, 0x20, 0xC0, 0xCC, 0x20, 0xB9, 0xE6, 0xC0, 0xBA, 0x20, 0x37, 0x4B,
    0x65, 0x79, 0xB8, 0xF0, 0xB5, 0xE5, 0x20, 0xC7, 0xC3, 0xB7, 0xB9, 0xC0, 0xCC, 0x20, 0xC1, 0xDF,
    0xC0, 0xD4, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E, 0x0A, 0x0A, 0xBF, 0xC0, 0xC5, 0xF5, 0xC0, 0xEB, 0xC0,
    0xC7, 0x20, 0xC2, 0xFC, 0xC0, 0xE7, 0xB9, 0xCC, 0x21, 0x20, 0x37, 0x4B, 0x65, 0x79, 0xB8, 0xF0,
    0xB5, 0xE5, 0xB8, 0xA6, 0x20, 0xC1, 0xF1, 0xB1, 0xE2, 0xB7, 0xC1, 0xB8, 0xE9, 0x0A, 0xB7, 0xB9,
    0xBA, 0xA7, 0xC0, 0x34, 0xB8, 0xA6, 0x20, 0xB4, 0xDE, 0xBC, 0xBA, 0xC7, 0xCF, 0xBC, 0xC5, 0xBE,
    0xDF, 0x20, 0xC7, 0xD5, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E, 0x0A, 0x0A, 0xBD, 0xC5, 0xB3, 0xAA, 0xB4,
    0xC2, 0x20, 0xB5, 0xE5, 0xB7, 0xB3, 0xB8, 0xF0, 0xB5, 0xE5, 0x28, 0x33, 0x4B, 0x65, 0x79, 0x29,
    0x20, 0xC7, 0xC3, 0xB7, 0xB9, 0xC0, 0xCC, 0xB8, 0xA6, 0x20, 0xC5, 0xEB, 0xC7, 0xD8, 0x0A, 0xB7,
    0xB9, 0xBA, 0xA7, 0xC0, 0x34, 0xBF, 0xCD, 0x20, 0x37, 0x4B, 0x65, 0x79, 0xB8, 0xF0, 0xB5, 0xE5,
    0xBF, 0xA1, 0x20, 0xB5, 0xB5, 0xC0, 0xFC, 0xC7, 0xD8, 0x20, 0xBA, 0xB8, 0xBC, 0xBC, 0xBF, 0xE4,
    0x21,
];
const UNREGISTERED_SONG: &[u8] = &[
    0xB5, 0xEE, 0xB7, 0xCF, 0xB5, 0xC7, 0xC1, 0xF6, 0x20, 0xBE, 0xCA, 0xC0, 0xBA, 0x20, 0xB0, 0xEE,
    0xC0, 0xBB, 0x0A, 0xBB, 0xE7, 0xBF, 0xEB, 0xC7, 0xCF, 0xB0, 0xED, 0x20, 0xC0, 0xD6, 0xB4, 0xC2,
    0x20, 0xB9, 0xE6, 0xC0, 0xD4, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E,
];

/// Every chat word the shell owns: two lobby panels, the waiting
/// room's draft and history, and the last whisper peer. The game seam
/// gates typing by screen and dialog focus and resolves rank-notice
/// song titles; this state owns the words, row bounds, send bodies,
/// and slash decisions (#139 chat cluster).
#[derive(Default)]
pub(super) struct ChatState {
    channel_panel: LobbyChatPanel,
    room_panel: LobbyChatPanel,
    room_join_refusal: Option<RoomJoinRefusal>,
    join_answer_refusal: Option<JoinAnswerRefusal>,
    whisper_delivery: Option<WhisperDelivery>,
    room_user_sheet_open: bool,
    /// Named rows of a decoded 2011 sheet. Web content stays outside
    /// this client; these are the wire names the local stand-in shows.
    room_user_sheet: Vec<RoomUserListEntry>,
    /// Master seat from the joined-room/slot broadcasts. The 2011 sheet
    /// carries no master column, so this word stays beside the rows.
    room_roster_master: Option<u8>,
    room_user_sheet_gift_on: bool,
    room_user_sheet_url_gift_on: bool,
    /// Friend-list host constructed when the Room user sheet mounts.
    /// `None` is the only unmounted state; the host owns no page or
    /// roster, both of which stay with the existing seam.
    room_friend_host: Option<NativeRoomFriendHost>,
    waiting_draft: String,
    waiting_history: Vec<WaitingChatMessage>,
    /// Whisper target staged by the page's `SelectedUserNickName`
    /// report-back (mode 3 of the room chat sheet).
    room_whisper_target: Option<String>,
    /// Last document-complete URL forwarded on the notify seam.
    last_web_document_url: Option<String>,
    waiting_send_mode: ChatSendMode,
    waiting_chat_tab: ChatSendMode,
    // `Some` is the local nickname prompt posted by the WHISPER tab;
    // its string is the typed target before the prompt's OK.
    whisper_prompt_target: Option<String>,
    whisper_recipient: Option<String>,
    messenger_lamp: MessengerLamp,
    last_whisper_peer: Option<String>,
}

impl ChatState {
    /// Immutable panel behind [`LobbyChat`].
    pub(super) fn panel(&self, chat: LobbyChat) -> &LobbyChatPanel {
        match chat {
            LobbyChat::Channel => &self.channel_panel,
            LobbyChat::Room => &self.room_panel,
        }
    }

    fn panel_mut(&mut self, chat: LobbyChat) -> &mut LobbyChatPanel {
        match chat {
            LobbyChat::Channel => &mut self.channel_panel,
            LobbyChat::Room => &mut self.room_panel,
        }
    }

    /// Live waiting-room rows, oldest first.
    pub(super) fn waiting_history(&self) -> &[WaitingChatMessage] {
        &self.waiting_history
    }

    /// Unsent waiting-room draft (the 3011 source).
    pub(super) fn waiting_draft(&self) -> &str {
        &self.waiting_draft
    }

    /// Last whisper peer behind `/r` (`None` until a whisper flows).
    pub(super) fn last_whisper_peer(&self) -> Option<&str> {
        self.last_whisper_peer.as_deref()
    }

    /// A fresh channel list resets its chat draft beside the rows.
    pub(super) fn clear_channel_panel(&mut self) {
        *self.panel_mut(LobbyChat::Channel) = LobbyChatPanel::default();
    }

    /// A new room gets its own 3012/3013 history and draft.
    pub(super) fn clear_waiting(&mut self) {
        self.waiting_history.clear();
        self.waiting_draft.clear();
        // The exe's Waiting setup resets `+0x298` to room mode and
        // resets the lamps (files `0xba929`-`0xba94b`, `0xc06a0`).
        self.waiting_send_mode = ChatSendMode::Room;
        self.waiting_chat_tab = ChatSendMode::Room;
        self.whisper_prompt_target = None;
        self.whisper_recipient = None;
        self.messenger_lamp.clear();
    }

    /// Outgoing chat mode selected by the staged tab group (exe `+0x298`).
    #[must_use]
    pub(super) const fn waiting_send_mode(&self) -> ChatSendMode {
        self.waiting_send_mode
    }

    /// Active face of the four Waiting chat tabs (ALL or WHISPER).
    #[must_use]
    pub(super) const fn waiting_chat_tab(&self) -> ChatSendMode {
        self.waiting_chat_tab
    }

    /// Recipient staged by the local whisper prompt's OK.
    pub(super) fn whisper_recipient(&self) -> Option<&str> {
        self.whisper_recipient.as_deref()
    }

    /// True while the WHISPER tab's local nickname prompt owns typing.
    #[must_use]
    pub(super) const fn whisper_prompt_open(&self) -> bool {
        self.whisper_prompt_target.is_some()
    }

    /// Text typed into the open nickname prompt.
    pub(super) fn whisper_prompt_target(&self) -> &str {
        self.whisper_prompt_target.as_deref().unwrap_or("")
    }

    /// Commit one staged tab press. Fresh `FUN_004b7c60` assembly
    /// (`ev_0dfaf95298e8984392a68c9ad466147cb442f5afab605e0bb90a2a28c3503313`)
    /// shows ALL/FRIEND/GUILD all light the ALL tab and write `+0x298 = 0`;
    /// WHISPER lights its own tab, clears the draft and opens the prompt
    /// without changing `+0x298`. The received history is untouched.
    /// `false` for codes outside the four tabs.
    pub(super) fn select_waiting_send_mode(&mut self, code: u32) -> bool {
        let Some(mode) = ChatSendMode::from_code(code) else {
            return false;
        };
        if mode == ChatSendMode::Whisper {
            self.waiting_chat_tab = ChatSendMode::Whisper;
            self.waiting_draft.clear();
            self.whisper_prompt_target = Some(String::new());
            self.whisper_recipient = None;
        } else {
            self.waiting_send_mode = ChatSendMode::Room;
            self.waiting_chat_tab = ChatSendMode::Room;
            self.whisper_prompt_target = None;
        }
        true
    }

    /// Type one character into the open local nickname prompt.
    pub(super) fn type_whisper_prompt_char(&mut self, typed: char) {
        let Some(target) = self.whisper_prompt_target.as_mut() else {
            return;
        };
        if edit_accepts_char(typed) && target.chars().count() < MAX_CHAT_INPUT_CHARS {
            target.push(typed);
        }
    }

    /// Erase one character from the open local nickname prompt.
    pub(super) fn erase_whisper_prompt_char(&mut self) {
        if let Some(target) = self.whisper_prompt_target.as_mut() {
            target.pop();
        }
    }

    /// Accept the local nickname prompt: prompt result case `0x11`
    /// param 1 of `FUN_004b07e0` (ev
    /// `ev_46daa9f3cec8f3392601e85ac2b194c39c610917758f48f6d0eea30528621e85`)
    /// lights WHISPER and writes `+0x298 = 3`; the target is staged for
    /// the next whisper send and remembered for `/r`. `false` when no
    /// prompt is open.
    pub(super) fn confirm_whisper_prompt(&mut self) -> bool {
        let Some(target) = self.whisper_prompt_target.take() else {
            return false;
        };
        self.waiting_send_mode = ChatSendMode::Whisper;
        self.waiting_chat_tab = ChatSendMode::Whisper;
        if !target.is_empty() {
            self.whisper_recipient = Some(target.clone());
            self.remember_whisper_peer(&target);
        }
        true
    }

    /// True while either messenger lamp shows its alert animation.
    #[must_use]
    pub(super) fn messenger_lamp_lit_at(&self, now_ms: u64) -> bool {
        self.messenger_lamp.lit_at(now_ms)
    }

    /// Start the 800 ms messenger lamp alert (named seam: no shell
    /// messenger notification backend feeds it yet).
    pub(super) fn pulse_messenger_lamp(&mut self, now_ms: u64) {
        self.messenger_lamp.pulse(now_ms);
    }

    /// Reset the messenger lamps (`FUN_004c0690(0)` on MESSENGER).
    pub(super) fn clear_messenger_lamp(&mut self) {
        self.messenger_lamp.clear();
    }

    /// Append one waiting 3012 row.
    pub(super) fn push_waiting_user(&mut self, message: &WaitingUserMessage) {
        self.push_waiting_row(&message.sender, &message.content_text(), false);
    }

    /// Append the local seat notice a 3004 broadcast writes into the
    /// waiting list. The exe formats `"[%s] %s님이 들어왔습니다."`
    /// (VA `0x649944`) from the joining seat record at `+ seat*0x2190`
    /// and hands it to `FUN_004bb6c0` (`LIST_SWAIT_CHAT 0x1680002b`)
    /// through `FUN_004af3f0`/`FUN_004b59f0` (file `0x4bb6c0` and
    /// `0x4af3f0`. The local text and the existing user-row ink are
    /// the parts this client can stage; GDI color `0x129fc9` is
    /// presentation under the modern-rasterizer decision.
    pub(super) fn push_waiting_join_notice(&mut self, nickname: &str) {
        self.push_waiting_row("정보", &format!("{nickname}님이 들어왔습니다."), false);
    }

    /// Append one pre-formatted system caption line verbatim (exe
    /// `0x64da3c` kick / `0x64da20` leave full string appended raw by
    /// `FUN_00479010`). Empty sender keeps `waiting_chat_row_text` from
    /// adding a second `[정보]` prefix.
    pub(super) fn push_waiting_system_line(&mut self, text: &str) {
        self.push_waiting_row("", text, false);
    }

    /// Append one waiting 3013 admin row.
    pub(super) fn push_waiting_admin(&mut self, message: &WaitingAdminMessage) {
        self.push_waiting_row(&message.sender, &message.content_text(), true);
    }

    fn push_waiting_row(&mut self, sender: &str, text: &str, admin: bool) {
        self.waiting_history.push(WaitingChatMessage {
            sender: sender.to_owned(),
            text: text.to_owned(),
            admin,
        });
        let overflow = self
            .waiting_history
            .len()
            .saturating_sub(MAX_WAITING_CHAT_ROWS);
        self.waiting_history.drain(..overflow);
    }

    /// Append one 2013 lobby row. `true` when the row reached the panel.
    pub(super) fn push_lobby_user(
        &mut self,
        chat: LobbyChat,
        message: &MainRoomUserMessage,
    ) -> bool {
        let row = ChannelChatMessage::user(&message.sender, &message.content_text());
        self.panel_mut(chat).push_row(row);
        true
    }

    /// Append one 2014 lobby admin row. `true` when the row reached the panel.
    pub(super) fn push_lobby_admin(
        &mut self,
        chat: LobbyChat,
        message: &MainRoomAdminMessage,
    ) -> bool {
        let row = ChannelChatMessage::admin(&message.sender, &message.content_text());
        self.panel_mut(chat).push_row(row);
        true
    }

    /// Append one 2019 whisper row formatted from the wire sender and
    /// content; the sender becomes the `/r` peer.
    pub(super) fn push_lobby_whisper(&mut self, chat: LobbyChat, message: &ReceiveWhisper) -> bool {
        let row = ChannelChatMessage::whisper(&message.sender, &message.content);
        self.panel_mut(chat).push_row(row);
        self.remember_whisper_peer(&message.sender);
        true
    }

    /// Append one 2016 announcement row unconditionally (exe FUN_0055c0a0 ->
    /// FUN_00479010; no empty-string branch, QA fresh REA ev_a49826d4).
    /// `true` when the row reached the panel.
    pub(super) fn push_lobby_announcement(
        &mut self,
        chat: LobbyChat,
        message: &Announcement,
    ) -> bool {
        // Exe FUN_0055c0a0 reads the string and calls FUN_00479010
        // unconditionally; FUN_00479010 has no empty-string branch.
        let row = ChannelChatMessage::announcement(&message.content);
        self.panel_mut(chat).push_row(row);
        true
    }

    /// Append one 2029 rank row, unless the packet carries no rank.
    /// `song_title` is the game seam's catalog lookup for the wire id.
    /// `true` when the row reached the panel.
    pub(super) fn push_lobby_rank(
        &mut self,
        chat: LobbyChat,
        message: &RankNotification,
        song_title: &str,
    ) -> bool {
        if message.invalid {
            return false;
        }
        let row = ChannelChatMessage::rank(&message.nickname, song_title, message.ranking);
        self.panel_mut(chat).push_row(row);
        true
    }

    /// Append one opcode-0 system row (sender-less local text, the
    /// `FUN_00479010(line, 0, 2)` arm). `true` when the row reached
    /// the panel.
    pub(super) fn push_lobby_system(&mut self, chat: LobbyChat, text: &str) -> bool {
        self.panel_mut(chat)
            .push_row(ChannelChatMessage::system(text));
        true
    }

    /// Reset the room lobby panel for a room entry, as
    /// `FUN_0048e990` does: clear the room chat list, then post the
    /// four entry hint lines ([`ROOM_ENTRY_HINT_LINES`]) as
    /// opcode-0 system rows. The channel panel keeps its history —
    /// the exe clears only the room list here.
    pub(super) fn enter_room_lobby(&mut self) {
        let panel = self.panel_mut(LobbyChat::Room);
        panel.clear_history();
        for line in ROOM_ENTRY_HINT_LINES {
            panel.push_row(ChannelChatMessage::system(line));
        }
    }

    /// Stage the waiting draft, truncated to the character cap.
    pub(super) fn set_waiting_draft(&mut self, line: &str) {
        self.waiting_draft = line.chars().take(MAX_CHAT_INPUT_CHARS).collect();
    }

    /// Type one waiting character (words at or below `0x1f` and
    /// overlong drafts drop; `FUN_00519a00`, fresh evidence
    /// `ev_3d47ff8fdcef8cca9afe12884badbc181503b010b69e783d890091330dd19711`).
    pub(super) fn type_waiting_char(&mut self, typed: char) {
        if !edit_accepts_char(typed) || self.waiting_draft.chars().count() >= MAX_CHAT_INPUT_CHARS {
            return;
        }
        self.waiting_draft.push(typed);
    }

    /// Erase one waiting draft character.
    pub(super) fn erase_waiting_char(&mut self) {
        self.waiting_draft.pop();
    }

    /// Forget the waiting draft.
    pub(super) fn clear_waiting_draft(&mut self) {
        self.waiting_draft.clear();
    }

    /// Outgoing 3011 body for the waiting draft.
    pub(super) fn waiting_send_message(&self) -> Option<SendWaitingMessage> {
        if self.waiting_draft.is_empty() {
            return None;
        }
        Some(SendWaitingMessage {
            content: self.waiting_draft.as_bytes().to_vec(),
        })
    }

    /// Take the 3011 body and clear the draft so one Enter sends once.
    pub(super) fn take_waiting_message(&mut self) -> Option<SendWaitingMessage> {
        let message = self.waiting_send_message()?;
        self.clear_waiting_draft();
        Some(message)
    }

    /// Outgoing 2017 whisper body for the waiting draft.
    pub(super) fn waiting_whisper_message(&self, recipient: &str) -> Option<SendWhisper> {
        if self.waiting_draft.is_empty() || recipient.is_empty() {
            return None;
        }
        Some(SendWhisper {
            recipient: recipient.to_owned(),
            content: self.waiting_draft.clone(),
        })
    }

    /// Take the 2017 body, clear the draft, and remember the peer.
    pub(super) fn take_waiting_whisper(&mut self, recipient: &str) -> Option<SendWhisper> {
        let message = self.waiting_whisper_message(recipient)?;
        self.clear_waiting_draft();
        self.remember_whisper_peer(recipient);
        Some(message)
    }

    /// Stage one lobby draft, truncated to the character cap.
    pub(super) fn set_lobby_draft(&mut self, chat: LobbyChat, line: &str) {
        self.panel_mut(chat).set_draft(line);
    }

    /// Type one character into one lobby draft.
    pub(super) fn type_lobby_char(&mut self, chat: LobbyChat, typed: char) {
        self.panel_mut(chat).type_char(typed);
    }

    /// Erase one character from one lobby draft.
    pub(super) fn erase_lobby_char(&mut self, chat: LobbyChat) {
        self.panel_mut(chat).erase_char();
    }

    /// Outgoing 2012 body for one lobby draft.
    pub(super) fn lobby_send_message(&self, chat: LobbyChat) -> Option<SendMainRoomMessage> {
        self.panel(chat).send_message()
    }

    /// Outgoing 2017 body for one lobby draft.
    pub(super) fn lobby_whisper_message(
        &self,
        chat: LobbyChat,
        recipient: &str,
    ) -> Option<SendWhisper> {
        self.panel(chat).whisper_message(recipient)
    }

    /// Forget one lobby draft.
    pub(super) fn clear_lobby_draft(&mut self, chat: LobbyChat) {
        self.panel_mut(chat).clear_draft();
    }

    /// Take the 2012 body and clear one lobby draft.
    pub(super) fn take_lobby_message(&mut self, chat: LobbyChat) -> Option<SendMainRoomMessage> {
        let message = self.lobby_send_message(chat)?;
        self.clear_lobby_draft(chat);
        Some(message)
    }

    /// Take the 2017 body, clear one lobby draft, and remember the peer.
    pub(super) fn take_lobby_whisper(
        &mut self,
        chat: LobbyChat,
        recipient: &str,
    ) -> Option<SendWhisper> {
        let message = self.lobby_whisper_message(chat, recipient)?;
        self.clear_lobby_draft(chat);
        self.remember_whisper_peer(recipient);
        Some(message)
    }

    /// Remember one whisper peer for `/r`: the newest name wins; an
    /// empty name never becomes the peer.
    pub(super) fn remember_whisper_peer(&mut self, peer: &str) {
        if !peer.is_empty() {
            self.last_whisper_peer = Some(peer.to_owned());
        }
    }

    /// Stage the page's selected nickname as the room whisper target.
    /// An empty name stages nothing; the page's own mode-3 selection
    /// is represented by the staged target, not by a new draft.
    pub(super) fn stage_web_whisper_target(&mut self, nickname: &str) -> bool {
        if nickname.is_empty() {
            return false;
        }
        self.room_whisper_target = Some(nickname.to_owned());
        self.remember_whisper_peer(nickname);
        true
    }

    /// Target staged by the page-to-game nickname report-back.
    pub(super) fn web_whisper_target(&self) -> Option<&str> {
        self.room_whisper_target.as_deref()
    }

    /// Drop the staged room whisper target: the exe's chat mode word
    /// `+0x78` falls back to `0` (`FUN_00492940`, VA `0x492940`, file
    /// `0x92940`), so the next plain line leaves through the public
    /// 2012 arm instead of the whisper 2017 arm. The remembered peer
    /// for `/r` is a different store (`0x7795f4`) and survives.
    pub(super) fn clear_room_whisper_target(&mut self) -> bool {
        self.room_whisper_target.take().is_some()
    }

    /// Record the requested URL forwarded by the document-complete
    /// notify. The exe Room consumer `FUN_00490950` only shows/focuses
    /// the browser host (`0x1bbd`), never appends a chat row.
    pub(super) fn record_web_document_url(&mut self, url: &str) {
        self.last_web_document_url = Some(url.to_owned());
    }

    /// Last URL forwarded on the document-complete notify seam.
    pub(super) fn last_web_document_url(&self) -> Option<&str> {
        self.last_web_document_url.as_deref()
    }

    /// Peek one lobby draft through the slash grammar.
    pub(super) fn lobby_slash_command(&self, chat: LobbyChat) -> SlashCommand {
        let command = parse_slash_draft(self.panel(chat).draft(), self.last_whisper_peer());
        match (chat, command, self.room_whisper_target.as_deref()) {
            (LobbyChat::Room, SlashCommand::Chat(content), Some(target)) => SlashCommand::Whisper {
                recipient: target.to_owned(),
                content,
            },
            (_, command, _) => command,
        }
    }

    /// Peek the waiting draft through the same slash grammar.
    pub(super) fn waiting_slash_command(&self) -> SlashCommand {
        parse_slash_draft(self.waiting_draft(), self.last_whisper_peer())
    }

    /// Take one lobby draft through the slash grammar, clearing a
    /// non-empty command and remembering a whisper recipient.
    pub(super) fn take_lobby_slash(&mut self, chat: LobbyChat) -> SlashCommand {
        let command = self.lobby_slash_command(chat);
        if command != SlashCommand::Empty {
            self.clear_lobby_draft(chat);
        }
        if let SlashCommand::Whisper { recipient, .. } = &command {
            self.remember_whisper_peer(recipient);
        }
        command
    }

    /// Take the waiting draft through the slash grammar.
    pub(super) fn take_waiting_slash(&mut self) -> SlashCommand {
        let command = self.waiting_slash_command();
        if command != SlashCommand::Empty {
            self.clear_waiting_draft();
        }
        if let SlashCommand::Whisper { recipient, .. } = &command {
            self.remember_whisper_peer(recipient);
        }
        command
    }

    /// Refusal the current row press staged (painted by the game seam).
    pub(super) fn room_join_refusal(&self) -> Option<RoomJoinRefusal> {
        self.room_join_refusal
    }

    /// Stage the gate verdict; a later row press replaces it.
    pub(super) fn stage_room_join_refusal(&mut self, refusal: RoomJoinRefusal) {
        self.room_join_refusal = Some(refusal);
    }

    /// Forget the verdict when the one-OK sheet is dismissed.
    pub(super) fn clear_room_join_refusal(&mut self) {
        self.room_join_refusal = None;
    }

    /// One-OK caption staged by a refused 3003 answer.
    pub(super) fn join_answer_refusal(&self) -> Option<JoinAnswerRefusal> {
        self.join_answer_refusal
    }

    /// Stage the caption verdict carried by a 3003 answer.
    pub(super) fn stage_join_answer_refusal(&mut self, refusal: JoinAnswerRefusal) {
        self.join_answer_refusal = Some(refusal);
    }

    /// Forget the 3003 caption when its one-OK sheet is dismissed.
    pub(super) fn clear_join_answer_refusal(&mut self) {
        self.join_answer_refusal = None;
    }

    /// Latest 2018 delivery verdict.
    pub(super) fn whisper_delivery(&self) -> Option<&WhisperDelivery> {
        self.whisper_delivery.as_ref()
    }

    /// Stage one decoded 2018 answer in both lobby panels: an echoed
    /// text paints one row, while a refusal only changes the verdict.
    /// `true` when a row reached the panels' histories.
    pub(super) fn push_whisper_response(&mut self, message: &SendWhisperResponse) -> bool {
        self.whisper_delivery = Some(WhisperDelivery {
            delivered: !message.invalid,
            recipient: message.recipient.clone(),
            content: message.content.clone(),
        });
        let Some(content) = message.content.as_deref().filter(|text| !text.is_empty()) else {
            return false;
        };
        let row = ChannelChatMessage::user(&message.recipient, content);
        self.panel_mut(LobbyChat::Channel).push_row(row.clone());
        self.panel_mut(LobbyChat::Room).push_row(row);
        true
    }

    /// Stage the named rows of one 2011 answer. A later answer
    /// replaces the sheet; an empty answer clears it (#970).
    pub(super) fn set_room_user_sheet(&mut self, users: &[RoomUserListEntry]) {
        self.room_user_sheet = users.to_vec();
    }

    /// Named rows currently staged for the Room user sheet.
    pub(super) fn room_user_sheet(&self) -> &[RoomUserListEntry] {
        &self.room_user_sheet
    }

    /// Replace the native roster from a joined-room snapshot and keep
    /// the master seat the snapshot named (#1134).
    pub(super) fn set_room_roster(&mut self, users: &[RoomUserListEntry], master: Option<u8>) {
        self.room_user_sheet = users.to_vec();
        self.room_roster_master = master;
    }

    /// Put one broadcast member in the seat-keyed roster. A repeated
    /// seat replaces its row, so a late join echo cannot duplicate it.
    pub(super) fn seat_room_roster_entry(&mut self, entry: RoomUserListEntry, master: Option<u8>) {
        if let Some(row) = self
            .room_user_sheet
            .iter_mut()
            .find(|row| row.id == entry.id)
        {
            *row = entry;
        } else {
            self.room_user_sheet.push(entry);
        }
        if master.is_some() {
            self.room_roster_master = master;
        }
    }

    /// Remove a departed seat and stage the master the leave event
    /// promoted (#1134).
    pub(super) fn clear_room_roster_entry(&mut self, seat: u8, promoted: u8) {
        let id = i32::from(seat);
        self.room_user_sheet.retain(|row| row.id != id);
        self.room_roster_master = Some(promoted);
    }

    /// Seat currently marked master by the joined-room/slot broadcasts.
    pub(super) const fn room_roster_master(&self) -> Option<u8> {
        self.room_roster_master
    }

    /// Stage one 2018 refusal: the exe posts the named failure with
    /// zero ink and no echoed text (`0x55c190`, REA `ev 4abe.96c9…`).
    pub(super) fn push_whisper_refusal(&mut self, chat: LobbyChat, name: &str) {
        let row = ChannelChatMessage::refusal(name);
        self.panel_mut(chat).push_row(row);
    }

    pub(super) fn push_whisper_delivery_row(&mut self, chat: LobbyChat, name: &str, content: &str) {
        self.panel_mut(chat)
            .push_row(ChannelChatMessage::delivery(name, content));
    }

    /// Mount the local stand-in for the exe's web user-list sheet.
    /// The host is constructed here, as the exe's Room-enter builder
    /// constructs `CWebFriendCtrl`; no page content is created.
    pub(super) fn open_room_user_sheet(&mut self, gift_on: bool) {
        self.room_user_sheet_open = true;
        self.room_user_sheet_gift_on = gift_on;
        self.room_friend_host = Some(NativeRoomFriendHost::mount());
    }

    /// Close the sheet and rebuild its URL word from the gift-on flag
    /// (exe `0x495a30`; the web view itself is outside this client).
    pub(super) fn close_room_user_sheet(&mut self) {
        self.room_user_sheet_open = false;
        self.room_user_sheet_url_gift_on = self.room_user_sheet_gift_on;
        self.room_friend_host = None;
    }

    pub(super) fn room_user_sheet_open(&self) -> bool {
        self.room_user_sheet_open
    }

    pub(super) fn room_user_sheet_gift_on(&self) -> bool {
        self.room_user_sheet_gift_on
    }

    pub(super) fn room_user_sheet_url_gift_on(&self) -> bool {
        self.room_user_sheet_url_gift_on
    }

    /// Friend host mounted with the user sheet; `None` before the
    /// first open or after teardown clears it.
    pub(super) const fn room_friend_host(&self) -> Option<&NativeRoomFriendHost> {
        self.room_friend_host.as_ref()
    }
}

#[cfg(test)]
mod edit_cursor_statics {
    use super::*;

    /// Tier 0 seam: the caret helper is pure selection arithmetic,
    /// independent of the real active-control global.
    /// Exe: FUN_00518fa0 at VA `0x518fa0` / file `0x118fa0`,
    /// ev_626f.7bca.33bd.0548.20a8.1b26.f8f9.af7c.f1fa.d2aa.a2a5.
    /// dcfc.94b3.6cab.0da3.8d87.
    #[test]
    fn tier0_edit_activation_moves_the_caret_to_the_end_only_when_active() {
        let mut cursor = EditCursor::default();
        cursor.activate(true, 5, 9);
        assert_eq!((cursor.selection_start, cursor.selection_end), (0, 5));

        cursor.activate(false, 5, 9);
        assert_eq!(
            (cursor.selection_start, cursor.selection_end),
            (0, 0),
            "another active control leaves an empty selection"
        );
    }

    /// Tier 0 seam: both clamps are pure word math against a supplied
    /// maximum.
    /// Exe: FUN_00519640 at VA `0x519640` / file `0x119640`,
    /// ev_237f.3704.0cca.1aa9.aeb6.810b.b0bb.8495.3aa0.c05b.1658.
    /// 387f.7a80.4303.4882.0e4c.
    #[test]
    fn tier0_edit_caret_and_selection_clamp_at_zero_and_the_maximum() {
        let mut cursor = EditCursor::default();
        cursor.set_range(0, usize::MAX, 12);
        assert_eq!((cursor.selection_start, cursor.selection_end), (0, 12));
        cursor.set_range(usize::MAX, 0, 12);
        assert_eq!((cursor.selection_start, cursor.selection_end), (12, 0));
    }

    /// OPEN DEVIATION: the cross-platform shell holds no IMM context, so
    /// the null-context arm is the live arm; the cancel notification arm
    /// is a shell seam. Exe `FUN_00519fe0` (fresh batch
    /// `ev_ff6d8b8b2e2db3f755cef6841b2b02f76cb00469718389bf4baff47124a43bc2`)
    /// calls `ImmNotifyIME(himc, 0x15, 4, 0)` whenever a context exists and
    /// has no pending-composition flag; the shell's outcome enum is its
    /// own. Next evidence step: an IME-backed host check.
    #[test]
    fn tier0_ime_composition_cancel_needs_a_context() {
        let mut cursor = EditCursor {
            composition_pending: true,
            ..EditCursor::default()
        };
        assert_eq!(
            cursor.cancel_composition(false),
            ImeCancelOutcome::NoContext
        );
        assert!(
            cursor.composition_pending,
            "no context leaves the draft alone"
        );
        assert_eq!(cursor.cancel_composition(true), ImeCancelOutcome::Cancelled);
        assert!(
            !cursor.composition_pending,
            "the notification clears the flag"
        );
        assert_eq!(cursor.cancel_composition(true), ImeCancelOutcome::NoContext);
    }

    /// Tier 0 seam: one typed string advances the end word by its byte
    /// count, including a multibyte character.
    /// Exe: FUN_0051a080 at VA `0x51a080` / file `0x11a080`,
    /// ev_6770.c7c4.b5a1.78a4.7bf8.dade.aa0e.2123.77cd.8ca1.5397.
    /// 4de8.d934.3ed7.664a.fb88.
    #[test]
    fn tier0_typed_bytes_extend_the_edit_end_pointer() {
        let mut cursor = EditCursor::default();
        assert_eq!(cursor.append_typed("가"), 3);
        assert_eq!((cursor.selection_start, cursor.selection_end), (3, 3));
        assert_eq!(cursor.append_typed("b"), 1);
        assert_eq!((cursor.selection_start, cursor.selection_end), (4, 4));
    }
}
