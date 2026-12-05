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
/// The composite copies its children in ordinal order into
/// `+0x78 + index * 0x10` (`FUN_0050e4e0`, VA `0x50e4e0`, file
/// `0x10e4e0`, ev `ev_e82807b3…`), so the staged top arrow owns the
/// `+0x78` slot and the staged bottom arrow the `+0x88` slot.
pub const WAITING_CHAT_SCROLL_UP_CODE: u32 = 0x1620_0038;
pub const WAITING_CHAT_SCROLL_DOWN_CODE: u32 = 0x1620_0039;
/// Thumb face of that scrollbar (`+0x98`, 18x18 in `State_Waiting.bnd`
/// rect 57). The press pump tests the track pair first and the thumb
/// rect second (`FUN_0050e8d0`, file `0x10e8d0`).
pub const WAITING_CHAT_THUMB_CODE: u32 = 0x1620_003A;
/// Track face of that scrollbar (`+0xa8`, 18x69 in `State_Waiting.bnd`
/// rect 58): the pair whose top `+0xac` and bottom `+0xb4` the motion
/// tick clamps the cursor into (`FUN_0050e7c0`, file `0x10e7c0`).
/// The Wait rows name it `SCROLLRANGE` and the thumb `SCROLLBAR`; the
/// staged sizes are what settle which is which.
pub const WAITING_CHAT_TRACK_CODE: u32 = 0x1620_003B;
/// Parent scroll notification code for one **up** arrow (`0x14`).
/// `FUN_0050ee50` sends `0x13` with a positive delta and `0x14` with a
/// negative one; the `+0x78` child (the staged top arrow) steps `-1`
/// (`FUN_0050e8d0`), so the up press carries `0x14`.
pub const CHAT_SCROLL_UP_NOTIFY: u32 = 0x14;
/// Parent scroll notification code for one **down** arrow (`0x13`).
pub const CHAT_SCROLL_DOWN_NOTIFY: u32 = 0x13;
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
/// Rows one chat store holds: the message-word ring is indexed by the
/// row count modulo this value and the control's range stops growing
/// here (`% 100`, `FUN_00510730`, VA `0x510730`, file `0x110730`,
/// ev `ev_2883021f…`).
pub const CHAT_RING_ROWS: usize = 100;
/// Ring floor of one chat store's scroll offset, subtracted as `-0x66`
/// (`FUN_0050fcc0`, VA `0x50fcc0`, file `0x10fcc0`, ev `ev_94f0a859…`):
/// the offset never names a row the ring has already overwritten.
pub const CHAT_RING_FLOOR: usize = 0x66;
/// Visible rows of the room chat box (the paint seam's six-row box).
pub const ROOM_CHAT_VISIBLE_ROWS: usize = 6;
/// Visible rows of the waiting chat box (`WAITING_CHAT_VISIBLE_ROWS`).
pub const WAITING_CHAT_VISIBLE_ROWS: usize = 5;

/// Direction carried by the parent's 0x13/0x14 notification. `0x14` is
/// the up word: the class steps its first child slot (`+0x78`, the
/// staged top arrow) by `-1` and notifies the negative delta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatScroll {
    /// Notify `0x14`.
    Up,
    /// Notify `0x13`.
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

/// One scroll control's authored parameters: the quoted `ControlList`
/// value the class parses when it is built (`FUN_0050e320`, VA
/// `0x50e320`, file `0x10e320`, ev `ev_e82807b3…`). `State_Waiting.bnd`
/// names `"O2_SBS_VERT\t5\t\t35"` for `IDC_SCROLL_SWAIT_CHAT`
/// (`Interface1.opi` file `0x4704271`): page 5, range 35.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollSpec {
    /// Vertical bar: the track runs down `+0xac`..`+0xb4`.
    pub vertical: bool,
    /// Authored page (`+0xc0`): rows the control treats as visible.
    pub page: i32,
    /// Authored range (`+0xbc`): replaced by the live row count before
    /// the first press, see [`ChatScrollTrack`].
    pub range: i32,
}

/// Parse one scroll control's quoted parameter value.
///
/// # Errors
///
/// `None` when the value is not one of the two bar styles or does not
/// carry two integer words.
#[must_use]
pub fn parse_scroll_spec(quoted: &str) -> Option<ScrollSpec> {
    let mut words = quoted.split_whitespace();
    let vertical = match words.next()? {
        "O2_SBS_VERT" => true,
        "O2_SBS_HORZ" => false,
        _ => return None,
    };
    Some(ScrollSpec {
        vertical,
        page: words.next()?.parse().ok()?,
        range: words.next()?.parse().ok()?,
    })
}

/// The exe's scroll-control unit chain: a thumb that lives in track
/// pixels, a range that counts rows, and one double that converts
/// between them.
///
/// Fields mirror `CCScrollBar`: the thumb `+0xb8`, the range `+0xbc`,
/// the page `+0xc0` and the pixels-per-row double `+0xc8`. The scene
/// entry seeds the range and thumb to zero (`FUN_004ba6c0`, VA
/// `0x4ba6c0`, file `0xba6c0`, ev `ev_b89427bc…`: `FUN_0050f030(0,0)`),
/// and every appended chat row raises the range by one until the ring
/// is full (`FUN_00510730`, file `0x110730`). So the range is the row
/// count, capped at [`CHAT_RING_ROWS`] — never the authored `35`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChatScrollTrack {
    /// Authored page (`+0xc0`).
    page: i32,
    /// Rows the list holds (`+0x6a44`).
    rows: i32,
    /// Thumb travel: track length minus thumb length, in pixels.
    travel: i32,
}

impl ChatScrollTrack {
    /// Build one track from its authored page and the two staged
    /// lengths. `travel` is zero when the thumb fills the track.
    #[must_use]
    pub fn new(page: i32, travel: i32, rows: usize) -> Self {
        Self {
            page,
            rows: i32::try_from(rows).unwrap_or(i32::MAX),
            travel: travel.max(0),
        }
    }

    /// Live range (`+0xbc`): the row count, capped at the ring.
    #[must_use]
    pub fn range(&self) -> i32 {
        self.rows
            .min(i32::try_from(CHAT_RING_ROWS).unwrap_or(i32::MAX))
    }

    /// Thumb limit (`+0xbc - +0xc0`): the last legal thumb pixel.
    #[must_use]
    pub fn thumb_limit(&self) -> i32 {
        (self.range() - self.page).max(0)
    }

    /// Pixels one row moves the thumb (the `+0xc8` double,
    /// `FUN_0050f030`): zero while the range does not exceed the page.
    #[must_use]
    pub fn pixels_per_row(&self) -> f64 {
        if self.range() > self.page {
            f64::from(self.travel) / f64::from(self.range() - self.page)
        } else {
            0.0
        }
    }

    /// Rows one arrow press adds. `FUN_0050ebf0(n)` scales `n` lines by
    /// the `+0xc8` double and `FUN_0050ec20` adds only the whole pixel
    /// part, so a press narrower than one row moves nothing.
    #[must_use]
    pub fn line_step(&self) -> usize {
        let step = self.pixels_per_row().trunc();
        if step < 1.0 {
            return 0;
        }
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let step = step as usize;
        step
    }

    /// Rows the parent adds for a press `offset` pixels down the track.
    /// The motion tick absolute-sets the thumb to that pixel, clamped to
    /// `[0, limit]`, and `FUN_0050ee50` reports the difference; the list
    /// store adds that difference straight onto its row offset.
    #[must_use]
    pub fn track_press_rows(&self, offset: i32, top: usize) -> i64 {
        let target = i64::from(offset.clamp(0, self.thumb_limit()));
        target - i64::from(self.thumb_for_top(top))
    }

    /// Thumb pixel the store re-derives from one row offset
    /// (`FUN_0050fcc0` tail: `range - (rows - offset)`, notify off).
    #[must_use]
    pub fn thumb_for_top(&self, top: usize) -> i32 {
        let top = i32::try_from(top).unwrap_or(i32::MAX);
        let derived = self.range() - (self.rows - top);
        derived.clamp(0, self.thumb_limit())
    }
}

/// Clamp one chat list's scroll offset the way the list store does
/// (`FUN_0050fcc0`, file `0x10fcc0`): the offset may not pass
/// `rows - visible`, the ring floor keeps it on rows the store still
/// holds, and a negative offset floors at zero.
#[must_use]
pub fn chat_scroll_offset(top: i64, rows: usize, visible: usize) -> usize {
    let ceiling = rows.saturating_sub(visible);
    let clamped = if top < 0 {
        0
    } else {
        usize::try_from(top).unwrap_or(usize::MAX).min(ceiling)
    };
    clamped.max(rows.saturating_sub(CHAT_RING_FLOOR))
}

/// One arrow press: step `rows` by `step` and clamp through
/// [`chat_scroll_offset`]. `step` is the control's [`ChatScrollTrack::line_step`]
/// in rows.
#[must_use]
pub fn chat_scroll_top(
    top: usize,
    direction: ChatScroll,
    step: usize,
    rows: usize,
    visible: usize,
) -> usize {
    let step = i64::try_from(step).unwrap_or(i64::MAX);
    let current = i64::try_from(top).unwrap_or(i64::MAX);
    let next = match direction {
        ChatScroll::Up => current - step,
        ChatScroll::Down => current + step,
    };
    chat_scroll_offset(next, rows, visible)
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

    // Guard: the selector's readiness branch needs the super-manager
    // kind byte AND a nonzero 0x778a5c word (FUN_004b2540, file 0xb2540,
    // REA ev_f18d9b2f517d0a3b4fcb03cce16b2d6964a7233f7ee93daf4f08d0e48d9ec826).
    // Seam suffices: a pure two-input test; the tier-3 leg
    // `tier3_live_waiting_master_skillsel_posts_the_super_manager_notice_from_boot`
    // drives the same arm from boot.
    #[test]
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
    // Guard: waiting chat scroll notify 0x13 steps down (FUN_004b9a60, file 0xb9a60,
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
        assert_eq!(chat_scroll_top(0, ChatScroll::Up, 1, 12, 5), 0);
        assert_eq!(chat_scroll_top(0, ChatScroll::Down, 1, 12, 5), 1);
        assert_eq!(chat_scroll_top(7, ChatScroll::Down, 1, 12, 5), 7);
    }

    #[test]
    // Guard: two DOWN notifications step 0 -> 1 -> 2; the row store clamps
    // the offset to rows - visible (FUN_0050fcc0, file 0x10fcc0,
    // REA ev_94f0a8597c5459cfcf196f7fccd13318bc0eb85f66bb3497698e766483a6a904).
    fn two_consecutive_down_scrolls_advance_one_row_each() {
        assert_eq!(chat_scroll_top(0, ChatScroll::Down, 1, 12, 5), 1);
        assert_eq!(chat_scroll_top(1, ChatScroll::Down, 1, 12, 5), 2);
    }

    #[test]
    // Guard: the notify words are the class's, not the arrow's: a positive
    // step notifies 0x13 and a negative one 0x14, and the staged top arrow
    // is the slot that steps -1 (FUN_0050ee50 VA 0x50ee50 file 0x10ee50,
    // FUN_0050e8d0 VA 0x50e8d0 file 0x10e8d0,
    // REA ev_94f0a8597c5459cfcf196f7fccd13318bc0eb85f66bb3497698e766483a6a904).
    fn chat_scroll_notify_words_follow_the_step_sign() {
        assert_eq!(CHAT_SCROLL_UP_NOTIFY, 0x14);
        assert_eq!(CHAT_SCROLL_DOWN_NOTIFY, 0x13);
    }

    #[test]
    // Guard: the scroll control parses its authored page and range out of the
    // quoted ControlList value (FUN_0050e320 VA 0x50e320 file 0x10e320:
    // `sscanf(param + 4, "%s%d%d", style, &+0xc0, &+0xbc)`,
    // REA ev_e82807b3e2cca01ab1cb2a2986ada201aa411a478ed3e7de44aec58ded578b0c).
    fn scroll_spec_parses_the_waiting_chat_parameter_string() {
        let spec = parse_scroll_spec("O2_SBS_VERT\t5\t\t35").expect("the Waiting chat spec");
        assert!(spec.vertical);
        assert_eq!(spec.page, 5);
        assert_eq!(spec.range, 35);
        assert!(
            !parse_scroll_spec("O2_SBS_HORZ 4 20")
                .expect("shop spec")
                .vertical
        );
        assert_eq!(parse_scroll_spec("Wait_Scroll_Up.ojs"), None);
    }

    #[test]
    // Guard: one Waiting arrow press adds trunc(pixels per row) rows: the
    // `+0xc8` double is (track - thumb)/(range - page) = (69 - 18)/(12 - 5)
    // for a twelve-row history (FUN_0050f030 VA 0x50f030 file 0x10f030,
    // FUN_0050ec20 VA 0x50ec20 file 0x10ec20,
    // REA ev_94f0a8597c5459cfcf196f7fccd13318bc0eb85f66bb3497698e766483a6a904).
    fn waiting_chat_line_step_is_the_pixels_per_row_double_truncated() {
        let fresh = ChatScrollTrack::new(5, 69 - 18, 12);
        assert_eq!(fresh.range(), 12);
        assert_eq!(fresh.thumb_limit(), 7);
        assert!((fresh.pixels_per_row() - 51.0 / 7.0).abs() < f64::EPSILON);
        assert_eq!(fresh.line_step(), 7);
        assert_eq!(
            chat_scroll_top(0, ChatScroll::Down, fresh.line_step(), 12, 5),
            7
        );
        assert_eq!(
            chat_scroll_top(7, ChatScroll::Up, fresh.line_step(), 12, 5),
            0
        );
        // Under one pixel per row the class adds nothing at all.
        let long = ChatScrollTrack::new(5, 69 - 18, 60);
        assert!(long.pixels_per_row() < 1.0);
        assert_eq!(long.line_step(), 0);
        // Range does not exceed the page: the double is zero, not negative.
        let short = ChatScrollTrack::new(5, 69 - 18, 4);
        assert!((short.pixels_per_row() - 0.0).abs() < f64::EPSILON);
        assert_eq!(short.line_step(), 0);
    }

    #[test]
    // Guard: a track press absolute-sets the thumb to the cursor's pixel and
    // reports the delta as rows; the store re-derives the thumb from the row
    // offset afterwards (FUN_0050ed00 VA 0x50ed00 file 0x10ed00,
    // FUN_0050e7c0 VA 0x50e7c0 file 0x10e7c0,
    // REA ev_94f0a8597c5459cfcf196f7fccd13318bc0eb85f66bb3497698e766483a6a904).
    fn waiting_chat_track_press_maps_pixels_to_rows() {
        let track = ChatScrollTrack::new(5, 69 - 18, 12);
        assert_eq!(track.thumb_for_top(0), 0);
        assert_eq!(track.thumb_for_top(7), 7);
        // Bottom of the track clamps to the thumb limit: a full page down.
        assert_eq!(track.track_press_rows(68, 0), 7);
        assert_eq!(chat_scroll_offset(7, 12, 5), 7);
        // The very top returns to row zero.
        assert_eq!(track.track_press_rows(0, 7), -7);
        assert_eq!(chat_scroll_offset(7 - 7, 12, 5), 0);
        // A press four pixels down moves four rows, not a page.
        assert_eq!(track.track_press_rows(4, 0), 4);
        assert_eq!(chat_scroll_offset(4, 12, 5), 4);
    }

    #[test]
    // Guard: the store keeps the offset inside [rows - ring floor, rows -
    // visible] and never negative (FUN_0050fcc0 VA 0x50fcc0 file 0x10fcc0,
    // REA ev_94f0a8597c5459cfcf196f7fccd13318bc0eb85f66bb3497698e766483a6a904).
    fn chat_store_clamps_the_scroll_offset() {
        assert_eq!(chat_scroll_offset(-9, 12, 5), 0);
        assert_eq!(chat_scroll_offset(3, 12, 5), 3);
        assert_eq!(chat_scroll_offset(99, 12, 5), 7);
        assert_eq!(chat_scroll_offset(2, 200, 5), 98);
        assert_eq!(chat_scroll_offset(150, 200, 5), 150);
        assert_eq!(chat_scroll_offset(3, 4, 5), 0);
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
