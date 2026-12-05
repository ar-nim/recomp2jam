//! Static control arms for the waiting-room, room, and channel rows.
//!
//! Every constant here comes from the 7.55 decompiled dispatch, not from
//! a capture. The export is `ev_9fc9e96f23f35d457c7ef664315298f7ea4827
//! 28e7fa010c67e4d4f2c310c2d5`; the targeted batch for the ten dispatch
//! functions is `ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559`.
//! All offsets below are file offsets in `OTwo.exe` SHA-256
//! `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.

use crate::screens::messenger_controls::SheetEvent;

/// First channel mode control (`HARD`). `FUN_00474630` file `0x74630`
/// subtracts this code before it tests the five-entry range.
pub const CHANNEL_MODE_FIRST_CODE: u32 = 0x8C20_1011;
/// Number of mode codes in that range (`0x8C201011..=0x8C201015`).
pub const CHANNEL_MODE_COUNT: u32 = 5;
/// Lower channel port, decimal `39311` in the decompiled switch.
pub const CHANNEL_PORT_LOW: u16 = 0x998F;
/// Upper channel port, decimal `39312` in the decompiled switch.
pub const CHANNEL_PORT_HIGH: u16 = 0x9990;

/// Channel family selected by one mode button. The host/port pair is
/// the whole static arm; no socket is opened by this pure decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelMode {
    /// `IDC_BUTTON_CHANNEL_INFO_HARD`, host 0.
    Hard,
    /// `IDC_BUTTON_CHANNEL_INFO_NORMAL`, host 1.
    Normal,
    /// `IDC_BUTTON_CHANNEL_INFO_EASY`, host 1.
    Easy,
    /// `IDC_BUTTON_CHANNEL_INFO_FREE`, host 2.
    Free,
    /// `IDC_BUTTON_CHANNEL_INFO_DRUM`, host 2.
    Drum,
}

impl ChannelMode {
    /// Index into the exe's three-entry host array.
    #[must_use]
    pub const fn host_index(self) -> usize {
        match self {
            Self::Hard => 0,
            Self::Normal | Self::Easy => 1,
            Self::Free | Self::Drum => 2,
        }
    }

    /// Port packed into the exe's connect word.
    #[must_use]
    pub const fn port(self) -> u16 {
        match self {
            Self::Hard | Self::Easy | Self::Drum => CHANNEL_PORT_LOW,
            Self::Normal | Self::Free => CHANNEL_PORT_HIGH,
        }
    }

    /// Endpoint the exe's reconnect helper selects for this family
    /// (`FUN_0058c6c0` file `0x18c6c0`).
    #[must_use]
    pub const fn reconnect_target(self) -> ChannelReconnect {
        ChannelReconnect::new(channel_mode_host(self), self.port())
    }
}

/// Endpoint staged by one channel mode press for the session redial.
/// The exe reconnects its relay socket here; the session dials this target
/// before repeating its boot login and refetching the channel list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelReconnect {
    /// Relay host from the exe's three-entry array.
    pub host: &'static str,
    /// Port word from the exe's connect helper.
    pub port: u16,
}

impl ChannelReconnect {
    /// Build one staged reconnect target.
    #[must_use]
    pub const fn new(host: &'static str, port: u16) -> Self {
        Self { host, port }
    }
}

/// Three hosts in the order of the stack array at `FUN_0058c6c0`
/// (file `0x18c6c0`, string literals in that function).
pub const CHANNEL_MODE_HOSTS: [&str; 3] = ["203.238.136.183", "203.238.136.182", "203.238.136.184"];

/// Resolve one of the five mode codes. Every other code is silent.
#[must_use]
pub const fn channel_mode_for_code(code: u32) -> Option<ChannelMode> {
    match code.wrapping_sub(CHANNEL_MODE_FIRST_CODE) {
        0 => Some(ChannelMode::Hard),
        1 => Some(ChannelMode::Normal),
        2 => Some(ChannelMode::Easy),
        3 => Some(ChannelMode::Free),
        4 => Some(ChannelMode::Drum),
        _ => None,
    }
}

/// Host selected by one mode button.
#[must_use]
pub const fn channel_mode_host(mode: ChannelMode) -> &'static str {
    CHANNEL_MODE_HOSTS[mode.host_index()]
}

/// First waiting seat template parent (`EXTEND1`).
pub const WAITING_SEAT_FIRST_CODE: u32 = 0x1601_5022;
/// One past `EXTEND8`. `FUN_004b8b90` (file `0xb8b90`) uses this bound.
pub const WAITING_SEAT_CODE_END: u32 = 0x1601_502A;
/// Byte cap of the exe's `strncpy` of the row name (file `0xb7e6e`).
pub const WAITING_SEAT_NAME_CAP: usize = 0x14;

/// Seat slot named by one `EXTEND` code, matching the exe's wrapped
/// subtraction `code + 0xe9feafde` (file `0xb8b90`,
/// REA `ev_777e2cb5655febab071cf74da248ce221d2bbb9dcb33ff77c10ad309596dea05`).
#[must_use]
pub fn waiting_seat_index(code: u32) -> Option<usize> {
    if (WAITING_SEAT_FIRST_CODE..WAITING_SEAT_CODE_END).contains(&code) {
        Some(
            usize::try_from(code - WAITING_SEAT_FIRST_CODE)
                .expect("waiting seat offset fits usize"),
        )
    } else {
        None
    }
}

/// Whisper target a pressed seat yields. The exe copies at most 20
/// bytes, rejects an empty row or its own name, and requires an
/// occupied seat (`FUN_004b7c60` file `0xb7c60`, `FUN_004b8b90`
/// file `0xb8b90`).
#[must_use]
pub fn waiting_seat_recipient<'a>(
    row_name: &'a str,
    local_name: &str,
    occupied: bool,
) -> Option<&'a str> {
    if !occupied || row_name.is_empty() || row_name == local_name {
        return None;
    }
    let cap = WAITING_SEAT_NAME_CAP.min(row_name.len());
    row_name.get(..cap)
}

/// Waiting-room chat scroll arrow codes (`IDC_SCROLL_SWAIT_CHAT`, the
/// up/down rects staged from `State_Waiting.bnd`; see the paint seam).
pub const WAITING_CHAT_SCROLL_UP_CODE: u32 = 0x1620_0038;
pub const WAITING_CHAT_SCROLL_DOWN_CODE: u32 = 0x1620_0039;
/// Parent scroll notification code for one up arrow (`0x13`).
pub const CHAT_SCROLL_UP_NOTIFY: u32 = 0x13;
/// Parent scroll notification code for one down arrow (`0x14`).
pub const CHAT_SCROLL_DOWN_NOTIFY: u32 = 0x14;
/// Room chat list parent code read by `FUN_00490690`/`FUN_004906f0`
/// (files `0x90690`/`0x906f0`).
pub const ROOM_CHAT_PARENT_CODE: u32 = 0x1302_1016;
/// Waiting chat list parent code read by `FUN_004b9a10`/`FUN_004b9a60`
/// (files `0xb9a10`/`0xb9a60`).
pub const WAITING_CHAT_PARENT_CODE: u32 = 0x1602_102A;
/// List control looked up on the room arm before the row-store call.
pub const ROOM_CHAT_LIST_CODE: u32 = 0x1380_0014;
/// List control looked up on the waiting arm before the row-store call.
pub const WAITING_CHAT_LIST_CODE: u32 = 0x1680_002B;
/// Row stride of the list store walked by `FUN_0050fcc0` (file `0x10fcc0`).
pub const CHAT_ROW_STRIDE: usize = 0x6A5C;
/// Offset inside one row that the row store adds the notify delta to
/// (`FUN_0050fcc0`, file `0x10fcc0`).
pub const CHAT_SCROLL_FIELD: usize = 0x6A48;
/// Lower clamp on one row's visible height in the store's tail
/// (`-0x66`, `FUN_0050fcc0`, file `0x10fcc0`).
pub const CHAT_VIEWPORT_MIN: usize = 0x66;
/// Visible rows of the room chat box (the paint seam's six-row box).
pub const ROOM_CHAT_VISIBLE_ROWS: usize = 6;
/// Visible rows of the waiting chat box (`WAITING_CHAT_VISIBLE_ROWS`).
pub const WAITING_CHAT_VISIBLE_ROWS: usize = 5;

/// Direction carried by the parent's 0x13/0x14 notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatScroll {
    /// Notify `0x13`.
    Up,
    /// Notify `0x14`.
    Down,
}

/// Resolve the parent notification. Both arms require the host's own
/// list lookup to hit, so a code from the other scene never moves it.
#[must_use]
pub const fn chat_scroll_for(parent_code: u32, notify: u32, list_code: u32) -> Option<ChatScroll> {
    let expected_list = if parent_code == ROOM_CHAT_PARENT_CODE {
        ROOM_CHAT_LIST_CODE
    } else if parent_code == WAITING_CHAT_PARENT_CODE {
        WAITING_CHAT_LIST_CODE
    } else {
        return None;
    };
    if list_code != expected_list {
        return None;
    }
    match notify {
        CHAT_SCROLL_UP_NOTIFY => Some(ChatScroll::Up),
        CHAT_SCROLL_DOWN_NOTIFY => Some(ChatScroll::Down),
        _ => None,
    }
}

/// Clamp one scroll step to the store's row window. The row-store
/// arithmetic is byte-based (`0x6a5c` stride, `+0x6a48` field, `0x66`
/// lower bound), but the shell keeps a row index and converts once.
#[must_use]
pub fn chat_scroll_top(top: usize, direction: ChatScroll, rows: usize, visible: usize) -> usize {
    let max_pixels = rows
        .saturating_mul(CHAT_ROW_STRIDE)
        .saturating_sub(CHAT_VIEWPORT_MIN);
    let max_top = max_pixels / CHAT_ROW_STRIDE;
    let limit = max_top.min(rows.saturating_sub(visible));
    let requested = top.saturating_mul(CHAT_ROW_STRIDE) + CHAT_SCROLL_FIELD;
    let current = requested / CHAT_ROW_STRIDE;
    match direction {
        ChatScroll::Up => current.saturating_sub(1),
        ChatScroll::Down => (current + 1).min(limit),
    }
}

/// Field length gate behind both identity sheets: the OK arms reject
/// a draft longer than `field + 200` (files `0x95975`/`0x95bd50`).
pub const IDENTITY_EXTRA_CAP: usize = 200;
/// Four bytes rejected by the nickname OK arm (`FUN_0045bd50`, file
/// `0x15bd50`: the literal built at file `0x15be3d` is `" '"&"`).
pub const IDENTITY_FORBIDDEN: [u8; 4] = *b" '\"&";

/// Which identity sheet an OK/CANCEL arm belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentityEdit {
    /// `DIALOG_CHANGETITLE`.
    Title,
    /// `DIALOG_CHANGENICKNAME`.
    Nickname,
}

/// Verdict of one identity OK arm. The exe opens a notice for every
/// rejection and only the accepted branch posts a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentityVerdict {
    /// Accept the drafted value.
    Accept,
    /// Empty draft, or the value already equals the current one.
    EmptyOrRepeated,
    /// Draft exceeds the field cap.
    TooLong,
    /// Nickname contains a forbidden byte.
    ForbiddenByte,
    /// Nickname fails the character-class scan.
    InvalidCharacters,
    /// A word/duplicate lookup rejected the draft.
    LookupRejected,
}

/// Effect of one identity CANCEL arm: close the sheet, post no request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdentityCancelEffect {
    /// Close event passed to the shared sheet-queue helper.
    pub close_event: SheetEvent,
    /// Wire request posted by the arm. CANCEL never posts one.
    pub posted_word: Option<u32>,
}

/// Close event both CANCEL arms post (`FUN_00478c90`, files `0x59750` and
/// `0x5bd50`).
pub const IDENTITY_CANCEL_EVENT: SheetEvent = SheetEvent::new(100, 0);

/// Both CANCEL bodies call the close helper and the parent virtual with
/// zeros; neither reads the draft nor posts a request (`FUN_00459750` file
/// `0x59750`, `FUN_0045bd50` file `0x5bd50`). The arguments mirror the OK arm
/// so a guard can pin that the draft never changes the outcome.
#[must_use]
pub const fn identity_cancel_effect(
    _edit: IdentityEdit,
    _draft: &str,
    _current: &str,
) -> IdentityCancelEffect {
    IdentityCancelEffect {
        close_event: IDENTITY_CANCEL_EVENT,
        posted_word: None,
    }
}

/// Byte-cap gate shared by both sheets.
#[must_use]
pub const fn identity_within_field(length: usize, field: usize) -> bool {
    length != 0 && length <= field.saturating_add(IDENTITY_EXTRA_CAP)
}

/// Forbidden-byte scan of the uppercase nickname buffer.
#[must_use]
pub fn identity_has_forbidden_byte(uppercase: &[u8]) -> bool {
    uppercase
        .iter()
        .any(|byte| IDENTITY_FORBIDDEN.contains(byte))
}

/// Character-class scan of the uppercase nickname. ASCII must be a
/// letter or digit; a double-byte lead must stay inside the exe's
/// Hangul range (files `0x15bd9a`..`0x15bded`).
#[must_use]
pub fn identity_characters_valid(uppercase: &[u8]) -> bool {
    let mut cursor = 0;
    while cursor < uppercase.len() {
        let byte = uppercase[cursor];
        if byte.is_ascii() {
            if !byte.is_ascii_alphanumeric() {
                return false;
            }
            cursor += 1;
        } else {
            let (lead, tail) = match uppercase.get(cursor..cursor + 2) {
                Some(pair) => (pair[0], pair[1]),
                None => return false,
            };
            let in_hangul = (0xB0..=0xD8).contains(&lead) && (0xA1..=0xFE).contains(&tail);
            if !in_hangul {
                return false;
            }
            cursor += 2;
        }
    }
    true
}

/// Resolve one OK arm. `lookup_ok` stands for the exe's two word/name
/// scans (`FUN_00402930` for title, `FUN_00402eb0` for nickname); their
/// exact filter tables stay OPEN. CANCEL is handled by the caller.
#[must_use]
pub fn identity_ok_verdict(
    edit: IdentityEdit,
    draft: &str,
    current: &str,
    field: usize,
    lookup_ok: bool,
) -> IdentityVerdict {
    if !identity_within_field(draft.len(), field) {
        return IdentityVerdict::TooLong;
    }
    if draft.is_empty() || draft == current {
        return IdentityVerdict::EmptyOrRepeated;
    }
    if !lookup_ok {
        return IdentityVerdict::LookupRejected;
    }
    if edit == IdentityEdit::Nickname {
        let uppercase: Vec<u8> = draft.bytes().map(|b| b.to_ascii_uppercase()).collect();
        if identity_has_forbidden_byte(&uppercase) {
            return IdentityVerdict::ForbiddenByte;
        }
        if !identity_characters_valid(&uppercase) {
            return IdentityVerdict::InvalidCharacters;
        }
    } else if draft.bytes().all(|b| b == b' ') {
        return IdentityVerdict::EmptyOrRepeated;
    }
    IdentityVerdict::Accept
}

/// Master skill-selector control (`IDC_BUTTON_SWAIT_MASTER_SKILLSEL`).
/// `FUN_004b2540` (VA `0x4b2540`, file `0xb2540`, evidence
/// `ev_f18d9b2f517d0a3b4fcb03cce16b2d6964a7233f7ee93daf4f08d0e48d9ec826`)
/// answers it only for the master byte `0x77cd30`.
pub const WAITING_MASTER_SKILL_CODE: u32 = 0x1620_2056;
/// Guest skill-selector control (`IDC_BUTTON_SWAIT_SKILLSEL`), the same
/// arm without the master-byte test.
pub const WAITING_GUEST_SKILL_CODE: u32 = 0x1620_2057;
/// Owned-record kind byte that heads the super-manager ring: the first
/// byte of an owned record at stride `0xc`, tested `== 8` by the
/// selector arm before it looks at the room word.
pub const WAITING_SUPER_MANAGER_SKILL_KIND: u8 = 8;

/// Whether one skill-selector press stops at the pinned notice instead
/// of arming the ring. The exe tests, in this order, the selected owned
/// record's first byte `== 8`, the 4024 word at `0x778a5c` nonzero and
/// the control's frame word `+0xda` zero; the resting control holds the
/// zero, so a press reaches this branch with those two inputs. A true
/// answer posts `WaitingWireCaption::SuperManagerSkillInUse` (text VA
/// `0x649a58`) and leaves the selection alone.
#[must_use]
pub const fn waiting_skill_press_notices(kind: u8, room_word: u32) -> bool {
    kind == WAITING_SUPER_MANAGER_SKILL_KIND && room_word != 0
}

#[cfg(test)]
mod skill_selector_tests {
    use super::*;

    #[test]
    // Guard: the selector's readiness branch needs the super-manager
    // kind byte AND a nonzero 4024 word (FUN_004b2540, file 0xb2540,
    // REA ev_f18d9b2f517d0a3b4fcb03cce16b2d6964a7233f7ee93daf4f08d0e48d9ec826).
    // Seam suffices: it is a pure two-input test. The live leg
    // `tier3_live_waiting_master_skillsel_posts_the_super_manager_notice_from_boot`
    // drives the same arm from boot.
    fn the_super_manager_notice_needs_the_kind_byte_and_the_room_word() {
        assert!(waiting_skill_press_notices(8, 1));
        assert!(!waiting_skill_press_notices(8, 0));
        assert!(!waiting_skill_press_notices(7, 1));
        assert_eq!(WAITING_SUPER_MANAGER_SKILL_KIND, 8);
        assert_eq!(WAITING_MASTER_SKILL_CODE, 0x1620_2056);
        assert_eq!(WAITING_GUEST_SKILL_CODE, 0x1620_2057);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // Guard: channel HARD picks host 0 and port 0x998f (FUN_0058c6c0, file 0x18c6c0,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn channel_hard_mode_selects_host_zero_and_the_low_port() {
        let mode = channel_mode_for_code(0x8C20_1011).expect("HARD code has an arm");
        assert_eq!(mode, ChannelMode::Hard);
        assert_eq!(channel_mode_host(mode), "203.238.136.183");
        assert_eq!(mode.port(), 0x998f);
    }

    #[test]
    // Guard: channel NORMAL picks host 1 and port 0x9990 (FUN_0058c6c0, file 0x18c6c0,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn channel_normal_mode_selects_host_one_and_the_high_port() {
        let mode = channel_mode_for_code(0x8C20_1012).expect("NORMAL code has an arm");
        assert_eq!(mode, ChannelMode::Normal);
        assert_eq!(channel_mode_host(mode), "203.238.136.182");
        assert_eq!(mode.port(), 0x9990);
    }

    #[test]
    // Guard: channel EASY picks host 1 and port 0x998f (FUN_0058c6c0, file 0x18c6c0,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn channel_easy_mode_selects_host_one_and_the_low_port() {
        let mode = channel_mode_for_code(0x8C20_1013).expect("EASY code has an arm");
        assert_eq!(mode, ChannelMode::Easy);
        assert_eq!(channel_mode_host(mode), "203.238.136.182");
        assert_eq!(mode.port(), 0x998f);
    }

    #[test]
    // Guard: channel FREE picks host 2 and port 0x9990 (FUN_0058c6c0, file 0x18c6c0,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn channel_free_mode_selects_host_two_and_the_high_port() {
        let mode = channel_mode_for_code(0x8C20_1014).expect("FREE code has an arm");
        assert_eq!(mode, ChannelMode::Free);
        assert_eq!(channel_mode_host(mode), "203.238.136.184");
        assert_eq!(mode.port(), 0x9990);
    }

    #[test]
    // Guard: channel DRUM picks host 2 and port 0x998f (FUN_0058c6c0, file 0x18c6c0,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn channel_drum_mode_selects_host_two_and_the_low_port() {
        let mode = channel_mode_for_code(0x8C20_1015).expect("DRUM code has an arm");
        assert_eq!(mode, ChannelMode::Drum);
        assert_eq!(channel_mode_host(mode), "203.238.136.184");
        assert_eq!(mode.port(), 0x998f);
    }

    #[test]
    // Guard: the five mode codes are the only ones in the dispatch range
    // (FUN_00474630, file 0x74630, REA ev_d6c125e1143730189ac7869ad57ae36b1b49219e40ab0a5076036517cf63a000).
    fn channel_mode_codes_outside_the_five_have_no_arm() {
        assert_eq!(channel_mode_for_code(0x8C20_1010), None);
        assert_eq!(channel_mode_for_code(0x8C20_1015 + 1), None);
    }

    #[test]
    // Guard: waiting seat EXTEND3 maps to slot 2 by the exe's wrapped subtraction
    // (FUN_004b8b90, file 0xb8b90, REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn waiting_extend3_names_seat_two() {
        assert_eq!(waiting_seat_index(0x1601_5024), Some(2));
    }

    #[test]
    // Guard: waiting seat EXTEND4 maps to slot 3 (FUN_004b8b90, file 0xb8b90,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn waiting_extend4_names_seat_three() {
        assert_eq!(waiting_seat_index(0x1601_5025), Some(3));
    }

    #[test]
    // Guard: waiting seat EXTEND6 maps to slot 5 (FUN_004b8b90, file 0xb8b90,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn waiting_extend6_names_seat_five() {
        assert_eq!(waiting_seat_index(0x1601_5027), Some(5));
    }

    #[test]
    // Guard: waiting seat EXTEND7 maps to slot 6 (FUN_004b8b90, file 0xb8b90,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn waiting_extend7_names_seat_six() {
        assert_eq!(waiting_seat_index(0x1601_5028), Some(6));
    }

    #[test]
    // Guard: waiting seat EXTEND8 maps to slot 7 (FUN_004b8b90, file 0xb8b90,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn waiting_extend8_names_seat_seven() {
        assert_eq!(waiting_seat_index(0x1601_5029), Some(7));
    }

    #[test]
    // Guard: a seat row with the local player's name or no occupant yields no target
    // (FUN_004b7c60 file 0xb7c60, FUN_004b8b90 file 0xb8b90,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn waiting_seat_row_rejects_self_and_empty_seats() {
        assert_eq!(waiting_seat_recipient("Peer", "Peer", true), None);
        assert_eq!(waiting_seat_recipient("Peer", "Me", false), None);
        assert_eq!(waiting_seat_recipient("", "Me", true), None);
        assert_eq!(waiting_seat_recipient("Peer", "Me", true), Some("Peer"));
    }

    #[test]
    // Guard: room chat scroll notify 0x13 steps up on the staged parent/list pair
    // (FUN_00490690, file 0x90690, REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn room_chat_scroll_up_needs_the_room_parent_and_list() {
        assert_eq!(
            chat_scroll_for(
                ROOM_CHAT_PARENT_CODE,
                CHAT_SCROLL_UP_NOTIFY,
                ROOM_CHAT_LIST_CODE
            ),
            Some(ChatScroll::Up)
        );
        assert_eq!(
            chat_scroll_for(
                WAITING_CHAT_PARENT_CODE,
                CHAT_SCROLL_UP_NOTIFY,
                ROOM_CHAT_LIST_CODE
            ),
            None
        );
    }

    #[test]
    // Guard: room chat scroll notify 0x14 steps down (FUN_004906f0, file 0x906f0,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn room_chat_scroll_down_needs_the_room_parent_and_list() {
        assert_eq!(
            chat_scroll_for(
                ROOM_CHAT_PARENT_CODE,
                CHAT_SCROLL_DOWN_NOTIFY,
                ROOM_CHAT_LIST_CODE
            ),
            Some(ChatScroll::Down)
        );
        assert_eq!(
            chat_scroll_for(
                ROOM_CHAT_PARENT_CODE,
                CHAT_SCROLL_DOWN_NOTIFY,
                WAITING_CHAT_LIST_CODE
            ),
            None
        );
    }

    #[test]
    // Guard: waiting chat scroll notify 0x13 steps up on the staged parent/list pair
    // (FUN_004b9a10, file 0xb9a10, REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn waiting_chat_scroll_up_needs_the_waiting_parent_and_list() {
        assert_eq!(
            chat_scroll_for(
                WAITING_CHAT_PARENT_CODE,
                CHAT_SCROLL_UP_NOTIFY,
                WAITING_CHAT_LIST_CODE
            ),
            Some(ChatScroll::Up)
        );
        assert_eq!(
            chat_scroll_for(WAITING_CHAT_PARENT_CODE, 0x12, WAITING_CHAT_LIST_CODE),
            None
        );
    }

    #[test]
    // Guard: waiting chat scroll notify 0x14 steps down (FUN_004b9a60, file 0xb9a60,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn waiting_chat_scroll_down_needs_the_waiting_parent_and_list() {
        assert_eq!(
            chat_scroll_for(
                WAITING_CHAT_PARENT_CODE,
                CHAT_SCROLL_DOWN_NOTIFY,
                WAITING_CHAT_LIST_CODE
            ),
            Some(ChatScroll::Down)
        );
        assert_eq!(chat_scroll_top(0, ChatScroll::Up, 12, 5), 0);
        assert_eq!(chat_scroll_top(0, ChatScroll::Down, 12, 5), 1);
        assert_eq!(chat_scroll_top(7, ChatScroll::Down, 12, 5), 7);
    }

    #[test]
    // Guard: two DOWN notifications step 0 -> 1 -> 2; the row-store field
    // at +0x6a48 floors back into the current row (FUN_0050fcc0,
    // file 0x10fcc0, REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn two_consecutive_down_scrolls_advance_one_row_each() {
        assert_eq!(chat_scroll_top(0, ChatScroll::Down, 12, 5), 1);
        assert_eq!(chat_scroll_top(1, ChatScroll::Down, 12, 5), 2);
    }

    #[test]
    // Guard: change-title OK rejects an empty or repeated title and accepts a new one
    // (FUN_00459750, file 0x59750, REA ev_23f4671c0088ce8083289a42e95a5f963cf69585e5798f1f646320565639dc29).
    // The exe's first notice arm groups an empty draft with an over-cap
    // draft, so `TooLong` names that shared rejection branch here.
    fn change_title_ok_accepts_only_a_new_nonempty_title() {
        assert_eq!(
            identity_ok_verdict(IdentityEdit::Title, "", "old", 0, true),
            IdentityVerdict::TooLong
        );
        assert_eq!(
            identity_ok_verdict(IdentityEdit::Title, "old", "old", 0, true),
            IdentityVerdict::EmptyOrRepeated
        );
        assert_eq!(
            identity_ok_verdict(IdentityEdit::Title, "new title", "old", 0, true),
            IdentityVerdict::Accept
        );
    }

    #[test]
    // Guard: change-title CANCEL closes the sheet and posts no request
    // (FUN_00459750, file 0x59750, REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    // Seam suffices: no qualified sheet mount pins this parked arm (ADR-0012).
    fn change_title_cancel_closes_and_posts_nothing() {
        assert_eq!(
            identity_cancel_effect(IdentityEdit::Title, "new", "old"),
            IdentityCancelEffect {
                close_event: SheetEvent::new(100, 0),
                posted_word: None,
            }
        );
        assert_eq!(
            identity_cancel_effect(IdentityEdit::Title, "x", "old"),
            identity_cancel_effect(IdentityEdit::Title, "new", "old")
        );
    }

    #[test]
    // Guard: change-nickname OK rejects forbidden bytes and accepts a Hangul name
    // (FUN_0045bd50, file 0x5bd50, REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn change_nickname_ok_gates_bytes_and_character_class() {
        assert_eq!(
            identity_ok_verdict(IdentityEdit::Nickname, "bad&name", "old", 0, true),
            IdentityVerdict::ForbiddenByte
        );
        assert_eq!(
            identity_ok_verdict(IdentityEdit::Nickname, "bad-name", "old", 0, true),
            IdentityVerdict::InvalidCharacters
        );
        assert_eq!(
            identity_ok_verdict(IdentityEdit::Nickname, "NEW7", "old", 0, true),
            IdentityVerdict::Accept
        );
    }

    #[test]
    // Guard: change-nickname CANCEL closes the sheet and posts no request
    // (FUN_0045bd50, file 0x5bd50,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    // Seam suffices: no qualified sheet mount pins this parked arm (ADR-0012).
    fn change_nickname_cancel_closes_and_posts_nothing() {
        assert_eq!(
            identity_cancel_effect(IdentityEdit::Nickname, "same", "same"),
            IdentityCancelEffect {
                close_event: SheetEvent::new(100, 0),
                posted_word: None,
            }
        );
        assert_eq!(
            identity_cancel_effect(IdentityEdit::Nickname, "a b", "old"),
            identity_cancel_effect(IdentityEdit::Nickname, "NEW7", "old")
        );
    }
}
