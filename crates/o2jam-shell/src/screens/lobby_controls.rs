//! Static control arms for the waiting-room, room, and channel rows.
//!
//! Every constant here comes from the 7.55 decompiled dispatch, not from
//! a capture. The export is `ev_9fc9e96f23f35d457c7ef664315298f7ea4827
//! 28e7fa010c67e4d4f2c310c2d5`; the targeted batch for the ten dispatch
//! functions is `ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559`.
//! All offsets below are file offsets in `OTwo.exe` SHA-256
//! `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.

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

    /// Five-family index the exe stores in `DAT_0076fc38`
    /// (`FUN_00474630`, VA `0x474630`, file `0x74630`): the mode code
    /// minus `0x8c201011`, so HARD `0` through DRUM `4`.
    #[must_use]
    pub const fn family_index(self) -> u8 {
        match self {
            Self::Hard => 0,
            Self::Normal => 1,
            Self::Easy => 2,
            Self::Free => 3,
            Self::Drum => 4,
        }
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
/// Thumb face of the Room chat scrollbar (`IDC_BUTTON_SROOM_SCROLLBAR`):
/// the `State_Room.bnd` rect `(1,19)-(19,37)` is 18x18, the size that
/// names a thumb, so it occupies the `+0x98` child slot the press pump
/// tests second (`FUN_0050e8d0`, file `0x10e8d0`).
pub const ROOM_CHAT_THUMB_CODE: u32 = 0x1320_0019;
/// Track face of the Room chat scrollbar (`IDC_BUTTON_SROOM_SCROLLRANGE`):
/// the `State_Room.bnd` rect `(1,19)-(19,108)` is 18x89, the pair whose
/// top `+0xac` and bottom `+0xb4` bound the cursor, so it occupies the
/// `+0xa8` child slot the pump tests first (`FUN_0050e8d0`).
pub const ROOM_CHAT_TRACK_CODE: u32 = 0x1320_001A;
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
/// Rows the append's follow band keeps at the bottom of the store's
/// window: `FUN_00510730` steps the offset one row only while
/// `(rows - visible) - 2 < offset` (VA `0x510730`, file `0x110730`, the
/// `SUB ECX, 0x2` after the rows/visible difference at VA `0x510d9e` and
/// `0x511719`, ev `ev_3b653e56d70b994a5eed699e8a6d8dc2e24562e9c75ac36fc481a9318442ec8f`).
pub const CHAT_FOLLOW_BAND_ROWS: usize = 2;
/// Visible rows of the room chat box: the exe's list reset fills the
/// group's visible word `+0x6a4c` from `(rect bottom - rect top) / 0x11`
/// (`FUN_00511ce0`, VA `0x511ce0`, file `0x111ce0`,
/// ev `ev_a3cd9a8e173444fdb94d08afe0ff936a027c82e07c8ed2a02a8759a1e0d118e6`),
/// and `IDC_LIST_SROOM_CHAT 0x13800014` stages 119 px tall, so
/// `119 / 17 = 7`. The scroll control's authored page agrees: its
/// `ControlList` value is `"O2_SBS_VERT 7 100"` (`Interface1.opi` file
/// `0x46fe93a`).
pub const ROOM_CHAT_VISIBLE_ROWS: usize = 7;
/// Visible rows of the waiting chat box: `IDC_LIST_SWAIT_CHAT` stages
/// 98 px tall, so `98 / 17 = 5` through the same reset division, and the
/// scroll control's authored page is `5` (`"O2_SBS_VERT 5 35"`).
pub const WAITING_CHAT_VISIBLE_ROWS: usize = 5;

/// One scene's chat-scrollbar faces: the composite parent whose
/// `ControlList` value carries the authored `style page range` string,
/// the two parts of the strip, the list it scrolls, and the rows that
/// list box inks.
///
/// Both scenes read the same control class: the parent lookup seeds the
/// range (`FUN_0050f030`, VA `0x50f030`, file `0x10f030`), every appended
/// row raises it (`FUN_00510730`, VA `0x510730`, file `0x110730`), and the
/// two notify arms hand the pixel delta to the same row store
/// (`FUN_0050fcc0`, VA `0x50fcc0`, file `0x10fcc0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChatScrollFaces {
    /// Composite parent carrying the scrollbar and its parameter string.
    pub parent: u32,
    /// List control the parent notify arm looks up first.
    pub list: u32,
    /// Thumb face, second child slot (`+0x98`).
    pub thumb: u32,
    /// Track face, third child slot (`+0xa8`).
    pub track: u32,
    /// Rows the staged list box inks (`+0x6a4c`).
    pub visible_rows: usize,
}

impl ChatScrollFaces {
    /// `STATE_ROOM`: `IDC_SCROLL_SROOM_CHAT`, `IDC_LIST_SROOM_CHAT`.
    pub const ROOM: Self = Self {
        parent: ROOM_CHAT_PARENT_CODE,
        list: ROOM_CHAT_LIST_CODE,
        thumb: ROOM_CHAT_THUMB_CODE,
        track: ROOM_CHAT_TRACK_CODE,
        visible_rows: ROOM_CHAT_VISIBLE_ROWS,
    };

    /// `STATE_WAITING`: `IDC_SCROLL_SWAIT_CHAT`, `IDC_LIST_SWAIT_CHAT`.
    pub const WAITING: Self = Self {
        parent: WAITING_CHAT_PARENT_CODE,
        list: WAITING_CHAT_LIST_CODE,
        thumb: WAITING_CHAT_THUMB_CODE,
        track: WAITING_CHAT_TRACK_CODE,
        visible_rows: WAITING_CHAT_VISIBLE_ROWS,
    };
}

/// Convert the exe's row-store offset into the rows hidden below the
/// newest line, which is what our painters index with.
///
/// The store's offset (`+0x6a48`) names the **first visible row**: `0` is
/// the oldest row the ring still holds, the clamp ceiling `rows -
/// visible` is the row that follows the newest line, and the reset seeds
/// it to zero (`FUN_00511da0`, VA `0x511da0`, file `0x111da0`). Our
/// viewport fields count the other way: `0` is the newest window.
#[must_use]
pub fn chat_hidden_from_offset(offset: usize, rows: usize, visible: usize) -> usize {
    rows.saturating_sub(visible).saturating_sub(offset)
}

/// Convert rows hidden below the newest line into the exe's row-store
/// offset; the inverse of [`chat_hidden_from_offset`].
#[must_use]
pub fn chat_offset_from_hidden(hidden: usize, rows: usize, visible: usize) -> usize {
    rows.saturating_sub(visible).saturating_sub(hidden)
}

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

    /// Rows one arrow press adds: one row while the range exceeds the
    /// page. `FUN_0050ebf0(n)` passes `n * +0xc8` and `FUN_0050ec20`
    /// divides by `+0xc8` again (`FDIV` at file `0x10ec5c`, asm
    /// `ev_554dc3c0e00bf7b1ee705887d208672106336c78d9b350f27aa1b4e835eb9307`;
    /// Ghidra pseudocode drops that division), adding `trunc(v / +0xc8)`
    /// to the logical thumb word `+0xb8` while `|v| >= +0xc8` (`_fabs`).
    /// The parent notify arm then adds that unit delta to the row store.
    #[must_use]
    pub fn line_step(&self) -> usize {
        if self.range() > self.page {
            1
        } else {
            0
        }
    }

    /// Rows the parent adds for a press `offset` pixels below the track
    /// origin. `FUN_0050ed00` divides the pixel offset by the `+0xc8`
    /// double and truncates (`FDIV` at file `0x10ed1b`, assembly
    /// `ev_74504586c6df61c0289b0ab1f3f66e58c2c9d2d6a545297667475fac8f4f6c46`),
    /// clamps to `[0, +0xbc - +0xc0]`, and `FUN_0050ee50` reports the
    /// unit delta, which the list store adds to its row offset.
    #[must_use]
    pub fn track_press_rows(&self, offset: i32, top: usize) -> i64 {
        let ppu = self.pixels_per_row();
        let target = if ppu > 0.0 {
            (f64::from(offset) / ppu)
                .trunc()
                .clamp(0.0, f64::from(self.thumb_limit())) as i64
        } else {
            0
        };
        target - i64::from(self.thumb_for_top(top))
    }

    /// Thumb pixel the store re-derives from one row offset.
    ///
    /// The store's tail ends with the lift `range - (rows - offset)`
    /// (`FUN_0050fcc0`, VA `0x50fcc0`, file `0x10fcc0`, ev
    /// `ev_e5315bfabefc02c4b089467b96df7a9a7f1d34e61c8a3adbda98ab5b94729fb4`),
    /// handed to `FUN_0050efe0` with the notify word off. The lift is
    /// clamped twice on the way in: to `[0, range]` by the wrapper
    /// `FUN_0050efe0` (VA `0x50efe0`, file `0x10efe0`) and then to
    /// `[0, range - page]` by the setter `FUN_0050edb0` (VA `0x50edb0`,
    /// file `0x10edb0`), so one clamp to [`Self::thumb_limit`] covers
    /// both. `range` is the control's own word, which the append caps at
    /// the ring; the row count inside the lift is the store's true count.
    #[must_use]
    pub fn thumb_for_top(&self, top: usize) -> i32 {
        let top = i32::try_from(top).unwrap_or(i32::MAX);
        let derived = self.range() - (self.rows - top);
        derived.clamp(0, self.thumb_limit())
    }

    /// Pixels the lifted thumb paints below the track origin.
    ///
    /// The control lays the thumb rect from the track origin and replaces
    /// that origin on the scrolling axis with `trunc(origin + pixel *
    /// `+0xc8`)` (`FUN_0050ee50`, VA `0x50ee50`, file `0x10ee50`, ev
    /// `ev_18b8c6b7fcf832e1e079afa6f5e3a32c1b5bf60813b98b4084cdd6d62d1521e6`:
    /// the integer load of the thumb word, the double multiply, the
    /// integer add of the origin, then the `FUN_005f7260` conversion).
    /// `FUN_005f7260` truncates toward zero (ev
    /// `ev_ecfc0bab134a8ddfa453a2dba5ae543457a4cfb4f910a6fd61abae77dd223f2a`),
    /// and the origin is a non-negative integer, so the whole part of the
    /// product is the travel this returns.
    #[must_use]
    pub fn painted_thumb_travel(&self, top: usize) -> i32 {
        let travel = f64::from(self.thumb_for_top(top)) * self.pixels_per_row();
        let whole = travel.trunc();
        if whole < 1.0 {
            return 0;
        }
        if whole >= f64::from(i32::MAX) {
            return i32::MAX;
        }
        #[allow(clippy::cast_possible_truncation)]
        let pixels = whole as i32;
        pixels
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

/// The store offset after one appended row, with `rows` already counted.
///
/// `FUN_00510730` (VA `0x510730`, file `0x110730`, ev
/// `ev_4242c52d6b9b1499fbb8056cb44b985134251f7f4bbdbc1c66050d6f4682a977`)
/// counts the new row, seeds the control's range and then runs its follow
/// branch in the store's own unit: while `(rows - visible) -
/// CHAT_FOLLOW_BAND_ROWS < offset` it steps the offset one row through the
/// control's line step, which the store clamps to `rows - visible`; outside
/// the band the offset does not move, so the first visible row freezes and
/// the reader keeps their place while the log grows. A list that does not
/// exceed one page keeps the offset it has: the append's line step is zero
/// pixels there, and below a page the append returns before the band test.
///
/// The step's size is `trunc(pixels per row)` and the thumb, already on its
/// limit, reports a one-row delta; the store clamp then lands on the
/// ceiling. That is the branch taken while the range is below 100; from
/// there the append adds one to the offset in place. With 79 to 99 Room
/// rows the double falls below one pixel and the step reports no delta at
/// all, so the offset would not move (OPEN: this helper still steps one
/// row through that band; `MAX_MAIN_ROOM_CHAT_ROWS` now holds the exe's
/// 100-row ring, so those rows are reachable).
#[must_use]
pub fn chat_offset_after_append(offset: usize, rows: usize, visible: usize) -> usize {
    if rows <= visible {
        return offset;
    }
    let current = i64::try_from(offset).unwrap_or(i64::MAX);
    let band = i64::try_from(rows - visible).unwrap_or(i64::MAX)
        - i64::try_from(CHAT_FOLLOW_BAND_ROWS).unwrap_or(i64::MAX);
    if band < current {
        chat_scroll_offset(current.saturating_add(1), rows, visible)
    } else {
        offset
    }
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
    // kind byte AND a nonzero 0x778a5c word (FUN_004b2540, file 0xb2540;
    // fresh batch ev_e384b6647183c1c48192753849a5be1ad1e5035904525f66687cf559f8386d78,
    // earlier ev_f18d9b2f517d0a3b4fcb03cce16b2d6964a7233f7ee93daf4f08d0e48d9ec826).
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

    /// Seam: pure code-to-slot map; exe FUN_004b8b90 bounds
    /// 0x16015022..0x16015029 and subtracts 0x16015022
    /// (ev_e384b6647183c1c48192753849a5be1ad1e5035904525f66687cf559f8386d78).
    #[test]
    // Guard: waiting seat EXTEND3 maps to slot 2 by the exe's wrapped subtraction
    // (FUN_004b8b90, file 0xb8b90, REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn waiting_extend3_names_seat_two() {
        assert_eq!(waiting_seat_index(0x1601_5024), Some(2));
    }

    /// Seam: pure code-to-slot map; exe FUN_004b8b90 subtracts 0x16015022
    /// (ev_e384b6647183c1c48192753849a5be1ad1e5035904525f66687cf559f8386d78).
    #[test]
    // Guard: waiting seat EXTEND4 maps to slot 3 (FUN_004b8b90, file 0xb8b90,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn waiting_extend4_names_seat_three() {
        assert_eq!(waiting_seat_index(0x1601_5025), Some(3));
    }

    /// Seam: pure code-to-slot map; exe FUN_004b8b90 subtracts 0x16015022
    /// (ev_e384b6647183c1c48192753849a5be1ad1e5035904525f66687cf559f8386d78).
    #[test]
    // Guard: waiting seat EXTEND6 maps to slot 5 (FUN_004b8b90, file 0xb8b90,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn waiting_extend6_names_seat_five() {
        assert_eq!(waiting_seat_index(0x1601_5027), Some(5));
    }

    /// Seam: pure code-to-slot map; exe FUN_004b8b90 subtracts 0x16015022
    /// (ev_e384b6647183c1c48192753849a5be1ad1e5035904525f66687cf559f8386d78).
    #[test]
    // Guard: waiting seat EXTEND7 maps to slot 6 (FUN_004b8b90, file 0xb8b90,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn waiting_extend7_names_seat_six() {
        assert_eq!(waiting_seat_index(0x1601_5028), Some(6));
    }

    /// Seam: pure code-to-slot map; exe FUN_004b8b90 subtracts 0x16015022
    /// (ev_e384b6647183c1c48192753849a5be1ad1e5035904525f66687cf559f8386d78).
    #[test]
    // Guard: waiting seat EXTEND8 maps to slot 7 (FUN_004b8b90, file 0xb8b90,
    // REA ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559).
    fn waiting_extend8_names_seat_seven() {
        assert_eq!(waiting_seat_index(0x1601_5029), Some(7));
    }

    /// Seam: pure row check; exe FUN_004b7c60 copies <= 0x14 bytes and
    /// rejects empty/self (strcmp with DAT_0077cd05); FUN_004b8b90 gates the
    /// seat range (ev_e384b6647183c1c48192753849a5be1ad1e5035904525f66687cf559f8386d78).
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

    /// Seam: pure notify gate; exe FUN_004b9a10 requires parent 0x1602102a,
    /// notify 0x13 and list lookup 0x1680002b
    /// (ev_4e9f0219aaf6f425d7fdb419faef87867eef96f8a11a92c572e1b4bcbcad0330).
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

    /// Seam: pure notify gate; exe FUN_004b9a60 requires notify 0x14 on the
    /// same parent/list pair (ev_4e9f0219aaf6f425d7fdb419faef87867eef96f8a11a92c572e1b4bcbcad0330).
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

    /// Seam: pure step + store clamp; exe FUN_0050fcc0 adds the delta and
    /// clamps to [rows-visible] (ev_652ded3a0c216905e1e0b4fafa4ffe7fde86e7c1ca9d9fc717ecbc70e4aed813).
    #[test]
    // Guard: two DOWN notifications step 0 -> 1 -> 2; the row store clamps
    // the offset to rows - visible (FUN_0050fcc0, file 0x10fcc0,
    // REA ev_94f0a8597c5459cfcf196f7fccd13318bc0eb85f66bb3497698e766483a6a904).
    fn two_consecutive_down_scrolls_advance_one_row_each() {
        assert_eq!(chat_scroll_top(0, ChatScroll::Down, 1, 12, 5), 1);
        assert_eq!(chat_scroll_top(1, ChatScroll::Down, 1, 12, 5), 2);
    }

    /// Seam: pure notify words; exe FUN_0050ee50 sends kind 0xd/word 0x13
    /// for positive and 0xe/word 0x14 for negative
    /// (ev_652ded3a0c216905e1e0b4fafa4ffe7fde86e7c1ca9d9fc717ecbc70e4aed813).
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

    /// Seam: pure parser; exe FUN_0050e320 parses `%s%d%d` into style,
    /// +0xc0 page and +0xbc range
    /// (ev_652ded3a0c216905e1e0b4fafa4ffe7fde86e7c1ca9d9fc717ecbc70e4aed813).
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
    // Guard: the Room chat scrollbar carries its own page, not the
    // Waiting one. `IDC_SCROLL_SROOM_CHAT` (`0x13021016`) names
    // `"O2_SBS_VERT 7 100"` at `Interface1.opi` file `0x46fe93a`
    // (`o2jam-dump rect --id IDC_SCROLL_SROOM_CHAT`: block `STATE_ROOM`,
    // 20x127 at (591,428)); the parser is `FUN_0050e320` (VA `0x50e320`,
    // file `0x10e320`, ev `ev_e82807b3e2cca01ab1cb2a2986ada201aa411a478ed3e7de44aec58ded578b0c`).
    fn scroll_spec_parses_the_room_chat_parameter_string() {
        let spec = parse_scroll_spec("O2_SBS_VERT\t7\t\t100").expect("the Room chat spec");
        assert!(spec.vertical);
        assert_eq!(spec.page, 7, "the Room bar treats seven rows as visible");
        assert_eq!(
            spec.range, 100,
            "the authored range is replaced by the row count"
        );
    }

    /// Seam: pure height/0x11 arithmetic; exe FUN_00511ce0 divides the list
    /// rect height by 0x11 (ev_652ded3a0c216905e1e0b4fafa4ffe7fde86e7c1ca9d9fc717ecbc70e4aed813)
    /// and the staged heights are 119/98 px.
    #[test]
    // Guard: the shipped list boxes agree with their authored pages. The
    // list reset divides its own rect by `0x11` (`FUN_00511ce0`, VA
    // `0x511ce0`, file `0x111ce0`, ev
    // `ev_a3cd9a8e173444fdb94d08afe0ff936a027c82e07c8ed2a02a8759a1e0d118e6`):
    // `IDC_LIST_SROOM_CHAT` stages 119 px and `IDC_LIST_SWAIT_CHAT` 98 px,
    // so 7 and 5 rows; the scroll controls author the same 7 and 5.
    fn chat_visible_rows_match_the_staged_list_heights() {
        let room_list_height = 551 - 432;
        let waiting_list_height = 553 - 455;
        assert_eq!(
            room_list_height / 0x11,
            ROOM_CHAT_VISIBLE_ROWS,
            "the Room list box inks seven rows"
        );
        assert_eq!(
            waiting_list_height / 0x11,
            WAITING_CHAT_VISIBLE_ROWS,
            "the Waiting list box inks five rows"
        );
    }

    /// Seam: pure inverse math; exe offset +0x6a48 starts 0 (FUN_00511da0)
    /// and clamps to rows-visible (FUN_0050fcc0,
    /// ev_652ded3a0c216905e1e0b4fafa4ffe7fde86e7c1ca9d9fc717ecbc70e4aed813).
    #[test]
    // Guard: the exe names the FIRST visible row, our painters count rows
    // hidden below the newest one, so the two conversions must be exact
    // inverses over the store's window. Store clamp
    // `FUN_0050fcc0` (VA `0x50fcc0`, file `0x10fcc0`, ev
    // `ev_df1699b928149e7bf458f1102f9e0cf72763cefe04d4a4f8269e0da7e4ea8436`);
    // reset seed of the offset `FUN_00511da0` (VA `0x511da0`, file
    // `0x111da0`, ev `ev_bc1a365abfc35b5d778512cb0566b83ba13ea4ea97ebd0b625fb14b850dd8b2d`).
    fn chat_hidden_and_offset_are_inverses_over_the_store_window() {
        // Twenty Room rows, seven of them in the box: the last page is
        // offset 13, the newest window hides nothing below it.
        assert_eq!(chat_offset_from_hidden(0, 20, 7), 13);
        assert_eq!(chat_hidden_from_offset(13, 20, 7), 0);
        // The oldest row the store reaches hides the whole window.
        assert_eq!(chat_offset_from_hidden(13, 20, 7), 0);
        assert_eq!(chat_hidden_from_offset(0, 20, 7), 13);
        // A list shorter than the box has one page, whatever the offset.
        assert_eq!(chat_offset_from_hidden(0, 4, 7), 0);
        assert_eq!(chat_hidden_from_offset(0, 4, 7), 0);
        // Five Waiting rows in a twelve-row history: page limit 7.
        assert_eq!(chat_offset_from_hidden(0, 12, 5), 7);
        assert_eq!(chat_hidden_from_offset(7, 12, 5), 0);
    }

    /// Seam: pure double math; exe FUN_0050f030 seeds (track-thumb)/(range-page)
    /// and FUN_0050ebf0/FUN_0050ec20 step ±1 unit
    /// (ev_652ded3a0c216905e1e0b4fafa4ffe7fde86e7c1ca9d9fc717ecbc70e4aed813).
    /// seam: pure step math of the arrow rule (`FUN_0050ebf0`/`FUN_0050ec20`,
    /// file `0x10ebf0`/`0x10ec20`). One arrow press scales `±1` by `+0xc8`
    /// then divides by `+0xc8` (`FDIV` at VA `0x50ec5c`, assembly
    /// `ev_554dc3c0e00bf7b1ee705887d208672106336c78d9b350f27aa1b4e835eb9307`),
    /// moving the logical thumb one unit regardless of pixels per row.
    #[test]
    fn waiting_chat_line_step_is_the_pixels_per_row_double_truncated() {
        let fresh = ChatScrollTrack::new(5, 69 - 18, 12);
        assert_eq!(fresh.range(), 12);
        assert_eq!(fresh.thumb_limit(), 7);
        assert!((fresh.pixels_per_row() - 51.0 / 7.0).abs() < f64::EPSILON);
        assert_eq!(fresh.line_step(), 1);
        assert_eq!(
            chat_scroll_top(0, ChatScroll::Down, fresh.line_step(), 12, 5),
            1
        );
        assert_eq!(
            chat_scroll_top(7, ChatScroll::Up, fresh.line_step(), 12, 5),
            6
        );
        // Fewer than one pixel per row still moves one logical thumb unit.
        let long = ChatScrollTrack::new(5, 69 - 18, 60);
        assert!(long.pixels_per_row() < 1.0);
        assert_eq!(long.line_step(), 1);
        // Range does not exceed the page: no scrollable travel.
        let short = ChatScrollTrack::new(5, 69 - 18, 4);
        assert!((short.pixels_per_row() - 0.0).abs() < f64::EPSILON);
        assert_eq!(short.line_step(), 0);
    }

    /// Seam: pure clamp/delta math; exe FUN_0050e7c0/FUN_0050ed00 clamp the
    /// thumb to [0, +0xbc-+0xc0] and notify the delta
    /// (ev_652ded3a0c216905e1e0b4fafa4ffe7fde86e7c1ca9d9fc717ecbc70e4aed813).
    /// seam: pure thumb unit math (`FUN_0050ed00` divides track pixel by
    /// `+0xc8` before truncating; `FDIV` at VA `0x50ed1b` / file `0x10ed1b`,
    /// assembly `ev_74504586c6df61c0289b0ab1f3f66e58c2c9d2d6a545297667475fac8f4f6c46`).
    #[test]
    fn waiting_chat_track_press_maps_pixels_to_rows() {
        let track = ChatScrollTrack::new(5, 69 - 18, 12);
        assert_eq!(track.thumb_for_top(0), 0);
        assert_eq!(track.thumb_for_top(7), 7);
        // Pixel 68 converts to trunc(68 / (51/7)) = 9 units, clamped to limit 7.
        assert_eq!(track.track_press_rows(68, 0), 7);
        assert_eq!(chat_scroll_offset(7, 12, 5), 7);
        // The very top returns to row zero from the limit.
        assert_eq!(track.track_press_rows(0, 7), -7);
        assert_eq!(chat_scroll_offset(7 - 7, 12, 5), 0);
        // Four pixels is under one unit (4 / 7.2857 < 1): no movement.
        assert_eq!(track.track_press_rows(4, 0), 0);
        // Thirty pixels is trunc(30 / 7.2857) = 4 units.
        assert_eq!(track.track_press_rows(30, 0), 4);
        assert_eq!(chat_scroll_offset(4, 12, 5), 4);
    }

    #[test]
    // Guard: the store's tail lifts the thumb to `range - (rows - offset)`
    // and clamps it to the thumb limit (FUN_0050fcc0 VA 0x50fcc0 file
    // 0x10fcc0, REA
    // ev_e5315bfabefc02c4b089467b96df7a9a7f1d34e61c8a3adbda98ab5b94729fb4;
    // wrapper FUN_0050efe0 VA 0x50efe0, setter FUN_0050edb0 VA 0x50edb0).
    // The ring case pins the two different row counts: the range stops at
    // 100 while the lift still subtracts the store's true row count.
    fn chat_store_lift_pins_the_thumb_pixel_of_a_row_offset() {
        // Twelve Room rows, page 7, 71 px of travel.
        let room = ChatScrollTrack::new(7, 71, 12);
        assert_eq!(room.range(), 12);
        assert_eq!(room.thumb_limit(), 5);
        assert_eq!(
            room.thumb_for_top(5),
            5,
            "the newest window sits on the thumb limit"
        );
        assert_eq!(room.thumb_for_top(3), 3, "one row back is one pixel up");
        assert_eq!(
            room.thumb_for_top(0),
            0,
            "the oldest row sits on the origin"
        );
        // A page that fills the list has no travel at all.
        let page = ChatScrollTrack::new(7, 71, 4);
        assert_eq!(page.range(), 4);
        assert_eq!(page.thumb_limit(), 0);
        assert_eq!(page.thumb_for_top(0), 0);
        // 120 rows: the range stops at the 100-row ring, the lift does not.
        let ring = ChatScrollTrack::new(7, 71, 120);
        assert_eq!(ring.range(), 100);
        assert_eq!(ring.thumb_limit(), 93);
        assert_eq!(ring.thumb_for_top(20), 0, "100 - (120 - 20) is off the top");
        assert_eq!(ring.thumb_for_top(40), 20, "100 - (120 - 40)");
        assert_eq!(ring.thumb_for_top(60), 40, "100 - (120 - 60)");
        assert_eq!(ring.thumb_for_top(99), 79, "100 - (120 - 99)");
    }

    /// Seam: pure thumb travel math; exe FUN_0050ee50 multiplies the thumb
    /// word by +0xc8 and truncates toward zero
    /// (ev_652ded3a0c216905e1e0b4fafa4ffe7fde86e7c1ca9d9fc717ecbc70e4aed813).
    #[test]
    // Guard: the painted position is the lifted thumb pixel times the
    // `+0xc8` double, truncated toward zero (FUN_0050ee50 VA 0x50ee50 file
    // 0x10ee50, REA
    // ev_18b8c6b7fcf832e1e079afa6f5e3a32c1b5bf60813b98b4084cdd6d62d1521e6;
    // FUN_005f7260 truncation REA
    // ev_ecfc0bab134a8ddfa453a2dba5ae543457a4cfb4f910a6fd61abae77dd223f2a).
    fn chat_thumb_paints_the_truncated_row_travel() {
        // Room: 71 px of travel over 12 - 7 rows is 14.2 px per row.
        let room = ChatScrollTrack::new(7, 71, 12);
        assert!((room.pixels_per_row() - 14.2).abs() < 1e-9);
        assert_eq!(
            room.painted_thumb_travel(5),
            71,
            "the tail sits on the track bottom"
        );
        assert_eq!(room.painted_thumb_travel(4), 56, "trunc(4 * 14.2 = 56.8)");
        assert_eq!(room.painted_thumb_travel(3), 42, "trunc(3 * 14.2 = 42.6)");
        assert_eq!(room.painted_thumb_travel(1), 14, "trunc(14.2)");
        assert_eq!(
            room.painted_thumb_travel(0),
            0,
            "the oldest row paints on the origin"
        );
        // Waiting: 51 px of travel over 12 - 5 rows.
        let waiting = ChatScrollTrack::new(5, 51, 12);
        assert!((waiting.pixels_per_row() - 51.0 / 7.0).abs() < 1e-9);
        assert_eq!(waiting.painted_thumb_travel(7), 51);
        assert_eq!(
            waiting.painted_thumb_travel(6),
            43,
            "trunc(6 * 7.2857 = 43.71)"
        );
        assert_eq!(
            waiting.painted_thumb_travel(3),
            21,
            "trunc(3 * 7.2857 = 21.86)"
        );
        // A list that does not exceed its page has a zero double, so every
        // offset paints the thumb on the track origin.
        let page = ChatScrollTrack::new(7, 71, 7);
        assert_eq!(page.painted_thumb_travel(0), 0);
    }

    /// Seam: pure clamp math; exe FUN_0050fcc0 clamps to rows-visible,
    /// floors at rows-0x66 and 0
    /// (ev_652ded3a0c216905e1e0b4fafa4ffe7fde86e7c1ca9d9fc717ecbc70e4aed813).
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
    // Guard: the append's follow band is the exe's `-2` on the store's
    // ceiling (`FUN_00510730` VA `0x510730`, file `0x110730`:
    // `(rows - visible) - 2 < offset`, REA
    // ev_3b653e56d70b994a5eed699e8a6d8dc2e24562e9c75ac36fc481a9318442ec8f).
    fn chat_append_follow_band_is_two_rows_below_the_ceiling() {
        assert_eq!(CHAT_FOLLOW_BAND_ROWS, 2);
    }

    #[test]
    // Guard: one appended row steps the store offset only inside the band.
    // Twelve Room rows grow to thirteen, seven visible: the ceiling was 5
    // and becomes 6, so the old bottom row (5) still sits inside the band
    // and steps to 6, while one row back (4) is already outside it and
    // holds. The band is pinned at two rows: offset 4 holds (a three-row
    // band would step it) and offset 5 follows (a one-row band would hold
    // it). `FUN_00510730` VA `0x510730`, file `0x110730`, REA
    // ev_4242c52d6b9b1499fbb8056cb44b985134251f7f4bbdbc1c66050d6f4682a977;
    // store clamp `FUN_0050fcc0` VA `0x50fcc0`, file `0x10fcc0`, REA
    // ev_df1699b928149e7bf458f1102f9e0cf72763cefe04d4a4f8269e0da7e4ea8436.
    fn chat_append_steps_the_store_offset_only_inside_the_follow_band() {
        assert_eq!(chat_offset_after_append(0, 13, 7), 0);
        assert_eq!(chat_offset_after_append(2, 13, 7), 2);
        assert_eq!(chat_offset_after_append(3, 13, 7), 3);
        assert_eq!(
            chat_offset_after_append(4, 13, 7),
            4,
            "one row back is outside the band"
        );
        assert_eq!(
            chat_offset_after_append(5, 13, 7),
            6,
            "the old bottom row steps one row and the store clamps"
        );
        assert_eq!(
            chat_offset_after_append(6, 13, 7),
            6,
            "the ceiling never passes the newest window"
        );
    }

    #[test]
    // Guard: a page that is not shorter than the list keeps its offset:
    // the append's line step is zero pixels while `range == page`, and
    // below a page it returns before the band test (`FUN_00510730` VA
    // `0x510730`, file `0x110730`, REA
    // ev_3b653e56d70b994a5eed699e8a6d8dc2e24562e9c75ac36fc481a9318442ec8f).
    fn chat_append_keeps_the_offset_of_a_page_that_fills_the_list() {
        assert_eq!(chat_offset_after_append(0, 4, 7), 0);
        assert_eq!(chat_offset_after_append(0, 7, 7), 0);
        assert_eq!(chat_offset_after_append(3, 7, 7), 3);
    }

    #[test]
    // Guard: in the hidden-row unit the append either freezes the first
    // visible row (the reader keeps their place, so one more row is hidden
    // below the window) or slides the window down one row at the bottom.
    // Store clamp and conversions `FUN_0050fcc0` VA `0x50fcc0`, file
    // `0x10fcc0`, REA
    // ev_df1699b928149e7bf458f1102f9e0cf72763cefe04d4a4f8269e0da7e4ea8436.
    fn chat_append_freezes_the_window_outside_the_band_and_follows_at_the_tail() {
        // A reader two rows behind the newest line: the window holds.
        let two_back = chat_offset_from_hidden(2, 12, 7);
        let after_two_back = chat_offset_after_append(two_back, 13, 7);
        assert_eq!(after_two_back, two_back, "the first visible row holds");
        assert_eq!(chat_hidden_from_offset(after_two_back, 13, 7), 3);
        // A reader on the newest window keeps the tail in view.
        let at_tail = chat_offset_from_hidden(0, 12, 7);
        let after_tail = chat_offset_after_append(at_tail, 13, 7);
        assert_eq!(after_tail, 6, "the window slides to the new bottom");
        assert_eq!(chat_hidden_from_offset(after_tail, 13, 7), 0);
    }
}
