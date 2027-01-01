//! Chat-box paint generation: waiting, channel, and room lobby history
//! rows, draft ink, and focus carets.
//!
//! Kept behind re-exports in `super::paint`, so callers and the
//! existing scenario guards stay unchanged (#139 paint split).

use super::*;

/// Chat history view (`EDIT_SWAIT_CHAT 0x16300014` → rect 19,
/// `LIST_SWAIT_CHAT 0x1680002B` → rect 42, row template
/// `TEXT_SWAIT_CHAT 0x1640003C` under `SET 0x00031000`): one live row
/// per decoded 3012/3013 packet, fed through [`paint_waiting_chat`].
/// Rows come from live packets only — no history is invented.
pub(crate) const WAITING_CHAT_LIST_ID: &str = "IDC_LIST_SWAIT_CHAT";
/// Chat input line (`EDIT_SWAIT_CHAT` → rect 19).
pub(crate) const WAITING_CHAT_EDIT_ID: &str = "IDC_EDIT_SWAIT_CHAT";
/// Native history rect while no staged art names it. File-traced:
/// `State_Waiting.bnd` rect 42 `(24,455)-(511,553)` = `(24,455,487,98)`,
/// paired to `IDC_LIST_SWAIT_CHAT 0x1680002B` by ControlList code
/// ordinal (`code & 0xFFF` = 43 → ordinal 42) — geometry-audit.md
/// Waiting row, verified against `Interface1.opi`.
pub(crate) const WAITING_CHAT_LIST_RECT: Rect = Rect {
    x: 24,
    y: 455,
    w: 487,
    h: 98,
};
/// Native input rect while no staged art names it. File-traced:
/// `State_Waiting.bnd` rect 19 `(20,563)-(460,583)` = `(20,563,440,20)`,
/// paired to `IDC_EDIT_SWAIT_CHAT 0x16300014` by ControlList code
/// ordinal (`code & 0xFFF` = 20 → ordinal 19) — geometry-audit.md
/// Waiting row, verified against `Interface1.opi`.
pub(crate) const WAITING_CHAT_EDIT_RECT: Rect = Rect {
    x: 20,
    y: 563,
    w: 440,
    h: 20,
};
/// Row pitch of the history box, EXE-MEASURED 2026-11-09 (live rig
/// session, six 3011 rows in `~/scratch/geom-open-close/t1-chat-box.png`):
/// glyph tops at 456+17k, five 17 px intervals exact. (The earlier
/// photo-derived pitch agreed at 17.) Only the newest 5 rows render.
pub(crate) const WAITING_CHAT_ROW_H: i32 = 17;
/// Rows visible in the history box: EXE-OBSERVED 5 — the 98 px `LIST`
/// rect fits five 17 px rows and the sixth slot stays empty (rig
/// session 2026-11-09, `t1-chat-box.png`); was a 6-row derivation.
pub(crate) const WAITING_CHAT_VISIBLE_ROWS: usize = 5;
/// Focus-caret inset inside the input rect, EXE-MEASURED (rig session
/// 2026-11-09, `t1-waiting-empty.png`; capture before any canvas click
/// — the caret hides when the edit loses focus): caret ink bbox
/// (23,570) inside `EDIT_SWAIT_CHAT` rect 19 `(20,563,460,583)`.
pub(crate) const WAITING_CHAT_CARET_INSET: (i32, i32) = (3, 7);
/// Focus-caret bar size, EXE-MEASURED: solid core 1 px at x=24, rows
/// 570..578 (rig session 2026-11-09, same capture).
pub(crate) const WAITING_CHAT_CARET_SIZE: (u32, u32) = (2, 9);

/// Padding the exe adds to the text rectangle before it checks the
/// screen edges (`FUN_00517dd0`, file `0x117dd0`).
const EDIT_TEXT_PADDING: i32 = 4;
/// Flag bit that primes the edit's mask fill byte at `0x2a` (`*`)
/// on open (`FUN_00514990`, VA `0x514990` / file `0x114990`: the
/// opener stores the flag word at edit `+0x9c` and, when bit
/// `0x100` stands, writes `0x2a` to edit `+0x84`). The paint reads
/// that byte only to choose between the real text segment and a
/// segment filled with the byte (`FUN_00514ce0`, VA `0x514ce0` /
/// file `0x114ce0`, REA `ev_903b085508f0d3e85db72a4c260939ff473e0068f932888a3c4f237d05744008`):
/// it is a password-style mask byte, not a caret word. Room entry
/// opens with flag word 0 (`FUN_0048ef00`, VA `0x48ef00` / file
/// `0x8ef00`, REA `ev_1a0a21291c9ff7c3651ac94441a40404c3a50d5d00e123d485950c3595fb637a`),
/// so the room chat edit's mask byte stays 0.
const EDIT_MASK_FLAG: u32 = 0x100;
/// Primed mask fill byte (`*`, `FUN_00514990`, file `0x114990`).
const EDIT_MASK_FILL_BYTE: u8 = 0x2a;
/// Half-period of the edit caret blink in the exe paint: the
/// single-line paint `FUN_00514ce0` (file `0x114ce0`) draws the
/// caret bar only while `(timeGetTime() / 500) % 2 == 0`; there is
/// no timer arm (the window proc `FUN_00518230`, VA `0x518230` /
/// file `0x118230`, handles key/char/click messages and excludes
/// the IME messages, never `WM_TIMER`).
pub(crate) const EDIT_CARET_BLINK_HALF_PERIOD_MS: u64 = 500;

/// Whether the exe edit paint inks the focus caret at `now_ms`:
/// the `(ms / 500) % 2 == 0` phase of `FUN_00514ce0` (above).
#[must_use]
pub fn edit_caret_blink_visible(now_ms: u64) -> bool {
    (now_ms / EDIT_CARET_BLINK_HALF_PERIOD_MS).is_multiple_of(2)
}
/// Conversion flag the opener hands the IME setter: it asks for
/// conversion on, so the next typed character starts in the input
/// language's composed state (`FUN_00514990` file `0x114990` calls
/// `FUN_0051a4f0`; VA `0x51a4f0` / file `0x11a4f0`).
pub(crate) const EDIT_OPEN_CONVERSION_FLAG: i32 = 1;
/// This host owns no Windows input-method context, so every edit open
/// takes the setter's null-context arm: the exe still calls the release
/// helper there, and no conversion word can be written (the same arm the
/// composition reset takes, `FUN_00519fe0`).
pub(crate) const SHELL_HAS_IME_CONTEXT: bool = false;

/// Conversion and sentence words of one edit control's input-method
/// status.
///
/// `FUN_0051a4f0` (VA `0x51a4f0` / file `0x11a4f0`) reads both words off
/// the context, replaces the conversion word with the supplied flag
/// normalized to `0`/`1`, hands the sentence word back untouched, and
/// releases the context. A missing context writes nothing and the
/// release still runs — unlike the composition cancel, this function has
/// no null-context return.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct ImeConversionStatus {
    /// Conversion word as the exe stores it: `0` off, `1` on.
    pub conversion: u8,
    /// Sentence word, read then written back unchanged.
    pub sentence: u32,
}

/// One conversion switch: the words after the call, the word handed to
/// the IME (absent when no context exists), and the release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ImeConversionSwitch {
    /// The stored words after the call.
    pub status: ImeConversionStatus,
    /// The conversion word written, `None` when no context answered.
    pub written: Option<u8>,
    /// Whether the context release ran. The exe releases on every arm.
    pub released: bool,
    /// Whether the sentence word went back as it was read.
    pub sentence_preserved: bool,
}

impl ImeConversionStatus {
    /// Apply one mode switch. `flag_word` is a flag and never a word:
    /// any nonzero value asks for conversion on, so a caller cannot
    /// write a value the exe never stores.
    #[must_use]
    pub(crate) fn switched(self, has_context: bool, flag_word: i32) -> ImeConversionSwitch {
        if !has_context {
            return ImeConversionSwitch {
                status: self,
                written: None,
                released: true,
                sentence_preserved: true,
            };
        }
        let written = u8::from(flag_word != 0);
        ImeConversionSwitch {
            status: ImeConversionStatus {
                conversion: written,
                sentence: self.sentence,
            },
            written: Some(written),
            released: true,
            sentence_preserved: true,
        }
    }
}

/// Clamped text rectangle and its enabled arm.
///
/// The exe copies four bounds, raises the right and bottom edges by
/// one character plus [EDIT_TEXT_PADDING], then disables the box when
/// an origin is negative or an expanded edge passes the screen size
/// (`FUN_00517dd0`, VA `0x517dd0` / file `0x117dd0`). The screen
/// extent comes from the caller; no fixed desktop size is invented.
#[must_use]
pub(crate) fn clamp_edit_rect(
    bounds: [i32; 4],
    char_size: (i32, i32),
    screen_size: (i32, i32),
) -> (Rect, bool) {
    let [left, top, supplied_right, supplied_bottom] = bounds;
    let right = supplied_right.max(left.saturating_add(EDIT_TEXT_PADDING + char_size.0));
    let bottom = supplied_bottom.max(top.saturating_add(EDIT_TEXT_PADDING + char_size.1));
    let enabled = left >= 0 && top >= 0 && screen_size.0 >= right && screen_size.1 >= bottom;
    (
        Rect {
            x: left,
            y: top,
            w: u32::try_from(right.saturating_sub(left)).unwrap_or(0),
            h: u32::try_from(bottom.saturating_sub(top)).unwrap_or(0),
        },
        enabled,
    )
}

/// Visible line count derived from the clamped rectangle.
///
/// The exe divides the width minus [EDIT_TEXT_PADDING] by the average
/// character width; a negative stored count or a smaller derived count
/// replaces it, otherwise the caller's fallback wins
/// (`FUN_00517f00`, VA `0x517f00` / file `0x117f00`).
#[must_use]
pub(crate) fn edit_line_count(rect: Rect, char_width: i32, current: i32, fallback: i32) -> i32 {
    if char_width <= 0 {
        return fallback;
    }
    let derived = (i64::from(rect.w) - i64::from(EDIT_TEXT_PADDING)) / i64::from(char_width);
    if current < 0 || derived < i64::from(current) {
        i32::try_from(derived).unwrap_or(i32::MAX)
    } else {
        fallback
    }
}

/// State assembled by the edit-control opener before the first key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct EditOpenState {
    /// Clamped text rectangle.
    pub rect: Rect,
    /// Derived or fallback line count.
    pub lines: i32,
    /// Mask fill byte the opener primed at edit `+0x84` (0 unless
    /// the flag word carried `0x100`; see [`EDIT_MASK_FLAG`]).
    pub mask_fill_byte: u8,
    /// Whether any origin is negative or an edge is off screen.
    pub enabled: bool,
    /// Input-method conversion switch the opener runs before the first
    /// key (`FUN_00514990` calls `FUN_0051a4f0`).
    pub ime: ImeConversionSwitch,
}

impl EditOpenState {
    /// Whether the painter may ink a focus caret for this open state.
    /// The blink phase comes from [`edit_caret_blink_visible`] (the
    /// caller folds it into `visible`); the mask fill byte never
    /// gates the caret — the exe paint draws the bar on the same
    /// time phase whether the text segments are masked or real.
    #[must_use]
    pub(crate) fn caret_ready(self, visible: bool) -> bool {
        visible && self.enabled && self.lines >= 0
    }
}

/// Open an edit control from its bounds and font metrics.
///
/// `FUN_00514990` (VA `0x514990` / file `0x114990`) stores the identity
/// word, asks for conversion and composition state, copies four bounds,
/// builds the font, then clamps the rectangle, derives the line count
/// with fallback zero, and primes the caret when the flag word carries
/// `0x100`. A font with no metrics fails to open. Bare font rasterization
/// stays a presentation choice; only these control words are ported.
#[must_use]
pub(crate) fn open_edit_control(
    bounds: [i32; 4],
    char_size: (i32, i32),
    screen_size: (i32, i32),
    flag_word: u32,
) -> Option<EditOpenState> {
    if char_size.0 <= 0 || char_size.1 <= 0 {
        return None;
    }
    let (rect, enabled) = clamp_edit_rect(bounds, char_size, screen_size);
    Some(EditOpenState {
        rect,
        lines: edit_line_count(rect, char_size.0, 0, 0),
        mask_fill_byte: if flag_word & EDIT_MASK_FLAG != 0 {
            EDIT_MASK_FILL_BYTE
        } else {
            0
        },
        enabled,
        ime: ImeConversionStatus::default()
            .switched(SHELL_HAS_IME_CONTEXT, EDIT_OPEN_CONVERSION_FLAG),
    })
}

/// One waiting-room chat row from a live 3012/3013 packet
/// (`ScreenGame` converts `WaitingUserMessage`/`WaitingAdminMessage`
/// into this display form; the painter never decodes the wire).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingChatMessage {
    /// Chatter nickname.
    pub sender: String,
    /// Chat text (UTF-8, lossy-decoded from the raw wire bytes).
    pub text: String,
    /// True for 3013 administrator lines — selects the `0x71e6` ink
    /// over the 3012 `0xdedede` (see [`chat_admin_ink`]).
    pub admin: bool,
}

impl WaitingChatMessage {
    /// Player chat row (3012).
    #[must_use]
    pub fn user(sender: &str, text: &str) -> Self {
        Self {
            sender: sender.to_owned(),
            text: text.to_owned(),
            admin: false,
        }
    }

    /// Administrator chat row (3013).
    #[must_use]
    pub fn admin(sender: &str, text: &str) -> Self {
        Self {
            sender: sender.to_owned(),
            text: text.to_owned(),
            admin: true,
        }
    }
}

/// Display text of one chat row: the enqueue printf's `[%12s] %s`
/// line (format VA `0x64d8d4`, call file `0x15f076`,
/// `docs/channel-fill.md`) — bracket, sender right-aligned to width
/// 12, bracket, space, text. User and administrator rows share the
/// line; the kind only picks the appended ink. ASCII names pad the
/// field exactly like the exe's C runtime; wider multibyte names ride
/// the presentation stand-in (rasterizer owner decision). The former
/// `[ADMIN]` prefix and the photo-guessed 13-wide field are replaced
/// by this pinned format.
#[must_use]
pub fn waiting_chat_row_text(message: &WaitingChatMessage) -> String {
    if message.sender.is_empty() {
        // Pre-formatted raw system line (exe 3009 `0x64da3c` / 3007
        // `0x64da20` full `[정보] ...` string passed straight to the
        // `FUN_00479010` chat append sink).
        return message.text.clone();
    }
    format!("[{:>12}] {}", message.sender, message.text)
}

/// Rows the history box shows from one viewport top: the exe's row
/// store keeps a cursor into the earliest visible row. `top` counts
/// rows back from the newest line.
#[must_use]
pub fn waiting_chat_visible_messages_from_top(
    messages: &[WaitingChatMessage],
    top: usize,
) -> &[WaitingChatMessage] {
    let skip = messages
        .len()
        .saturating_sub(WAITING_CHAT_VISIBLE_ROWS)
        .saturating_sub(top);
    messages.get(skip..).unwrap_or(&[])
}

/// Rows the history box shows: the newest [`WAITING_CHAT_VISIBLE_ROWS`].
#[must_use]
pub fn waiting_chat_visible_messages(messages: &[WaitingChatMessage]) -> &[WaitingChatMessage] {
    waiting_chat_visible_messages_from_top(messages, 0)
}

/// Ink of 3012 user rows: the exe poller appends with color
/// `0xdedede` (call file `0xb9f8c`, `docs/channel-fill.md`) through
/// the GDI `SetTextColor` path (`docs/gdi-text.md`) — COLORREF
/// `0x00BBGGRR`, symmetric here: light gray.
pub(crate) fn chat_user_ink() -> u32 {
    pack_xrgb(0xDE, 0xDE, 0xDE)
}

/// Ink of 3013 administrator rows: color `0x71e6` (call file
/// `0xb9fbf`) as a COLORREF — red `0xe6`, green `0x71`, blue `0x00`,
/// the warm amber every reference row reads as.
pub(crate) fn chat_admin_ink() -> u32 {
    pack_xrgb(0xE6, 0x71, 0x00)
}

/// Ink of opcode-0 system rows: color `0x129fc9` as a COLORREF —
/// red `0xc9`, green `0x9f`, blue `0x12`. The room poller
/// `FUN_0048f090` (VA `0x48f090`, file `0x8f090`, REA
/// `ev_2df62c530e1c92071bb225d11c192d3a9e70e19df9352f1a1f13a6923c25db52`)
/// appends packed opcode `0` rows with this color, gated on the
/// flag word reading zero or the state's own id; the waiting poller
/// `FUN_004b9dc0` (REA
/// `ev_abe5fa7d145c10936064130cf8cc3ba870b4c0edff092dfcc02dd2c0418514b0`)
/// carries the same opcode-0 arm. Room-entry hint lines and the
/// PC-room notices post as `(2 << 16) | 0` records, so they land
/// here, not in the admin amber.
pub(crate) fn chat_system_ink() -> u32 {
    pack_xrgb(0xC9, 0x9F, 0x12)
}

/// Ink of one history row: the 3013 gate picks the admin amber,
/// every other row the user gray.
pub(crate) fn chat_row_ink(admin: bool) -> u32 {
    if admin {
        chat_admin_ink()
    } else {
        chat_user_ink()
    }
}

/// Ink of one display row: `ink_override` carries the explicit exe
/// tag inks (2018 delivery cyan `0,200,255` and 2018 refusal `0x129fc9`
/// system ink, `0x48f090`); otherwise the legacy `zero_ink` flag, the
/// opcode-0 system row `0x129fc9` ink ([`chat_system_ink`]), or the
/// user/admin row ink. No exe 2018 row uses zero ink.
#[must_use]
pub fn chat_row_ink_for(message: &ChannelChatMessage) -> u32 {
    if let Some(ink) = message.ink_override {
        ink
    } else if message.zero_ink {
        0
    } else if message.system_line {
        chat_system_ink()
    } else {
        chat_row_ink(message.admin)
    }
}

/// Frame y of history row `offset`: the list origin plus
/// [`WAITING_CHAT_ROW_H`] steps (photo-pinned pitch).
#[must_use]
pub(crate) fn waiting_chat_row_y(list_y: i32, offset: usize) -> i32 {
    list_y.saturating_add(
        i32::try_from(offset)
            .unwrap_or(i32::MAX)
            .saturating_mul(WAITING_CHAT_ROW_H),
    )
}

/// Frame origin of the history box: the staged `LIST` rect while bound,
/// else the scaled native rect 42.
pub(crate) fn waiting_chat_list_origin(
    frame: &Frame<'_>,
    placements: &[ScenePlacement],
) -> (i32, i32) {
    if let Some(origin) = waiting_bnd_origin(placements, WAITING_CHAT_LIST_ID, frame) {
        return origin;
    }
    let scaled = scale_rect_to_frame(&WAITING_CHAT_LIST_RECT, frame.w, frame.h);
    (scaled.x, scaled.y)
}

/// Frame origin of the input line: the staged `EDIT` rect while bound,
/// else the scaled native rect 19.
pub(crate) fn waiting_chat_edit_origin(
    frame: &Frame<'_>,
    placements: &[ScenePlacement],
) -> (i32, i32) {
    if let Some(origin) = waiting_bnd_origin(placements, WAITING_CHAT_EDIT_ID, frame) {
        return origin;
    }
    let scaled = scale_rect_to_frame(&WAITING_CHAT_EDIT_RECT, frame.w, frame.h);
    (scaled.x, scaled.y)
}

/// Paint live chat rows plus the input line: the newest visible rows
/// stack from the history origin at the photo-pinned 17 px pitch,
/// straight on the box art (the reference rows carry no scrim band),
/// each in its appended ink — 3012 user rows `0xdedede`, 3013 admin
/// rows `0x71e6` ([`chat_row_ink`]) — the draft paints at the input
/// origin and the focus caret rides the insertion point (inset plus
/// typed width — the reference shows the caret on an empty input).
/// Rows come only from live packets; the caret is the input-line
/// state, not history. Missing placements fall back to the scaled
/// native rects so the flat fallback still reads.
pub fn paint_waiting_chat(
    frame: &mut Frame<'_>,
    messages: &[WaitingChatMessage],
    input: &str,
    placements: &[ScenePlacement],
) {
    paint_waiting_chat_from_top(frame, messages, input, placements, 0);
}

/// The same history box, scrolled to `top` rows back from the newest
/// line (`IDC_SCROLL_SWAIT_CHAT` parent notify 0x13/0x14).
pub fn paint_waiting_chat_from_top(
    frame: &mut Frame<'_>,
    messages: &[WaitingChatMessage],
    input: &str,
    placements: &[ScenePlacement],
    top: usize,
) {
    let (list_x, list_y) = waiting_chat_list_origin(frame, placements);
    for (offset, message) in waiting_chat_visible_messages_from_top(messages, top)
        .iter()
        .enumerate()
    {
        draw_text(
            frame,
            list_x,
            waiting_chat_row_y(list_y, offset),
            &waiting_chat_row_text(message),
            chat_row_ink(message.admin),
        );
    }
    let (edit_x, edit_y) = waiting_chat_edit_origin(frame, placements);
    let caret_x =
        edit_x + WAITING_CHAT_CARET_INSET.0 + i32::try_from(text_width(input)).unwrap_or(i32::MAX);
    let caret_y = edit_y + WAITING_CHAT_CARET_INSET.1;
    if !input.is_empty() {
        draw_text(frame, edit_x, edit_y, input, art_title_ink());
    }
    fill_rect(
        frame,
        &Rect {
            x: caret_x,
            y: caret_y,
            w: WAITING_CHAT_CARET_SIZE.0,
            h: WAITING_CHAT_CARET_SIZE.1,
        },
        art_title_ink(),
    );
}

/// Rows visible in the channel history box: the newest
/// [`CHANNEL_CHAT_VISIBLE_ROWS`], mirroring the waiting box.
pub(crate) const CHANNEL_CHAT_VISIBLE_ROWS: usize = 6;
/// Channel chat rows share the lobby list pitch (8 px).
pub(crate) const CHANNEL_CHAT_ROW_H: i32 = 8;

/// One channel chat row from a live 2013/2014/2016/2019/2029 packet
/// (`ScreenGame` converts the wire message into this display form;
/// the painter never decodes the wire). Announcements (2016) carry
/// notice text with no sender; rank notices (2029) bracket the
/// ranked nickname around the song-plus-rank text; both ride the
/// admin amber like 2014 rows. Opcode-0 system rows (room-entry
/// hints, PC-room notices) carry no sender either and ride the
/// `0x129fc9` system ink instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelChatMessage {
    /// Chatter nickname.
    pub sender: String,
    /// Chat text (UTF-8, lossy-decoded from the raw wire bytes).
    pub text: String,
    /// True for 2014 administrator lines (the 3013 `0x71e6` ink).
    pub admin: bool,
    /// True for opcode-0 system lines posted locally by the exe
    /// (`FUN_00479010(line, 0, 2)`): the `0x129fc9` ink, no sender.
    pub system_line: bool,
    /// Whisper addressee for 2019 rows (`None` for channel lines).
    pub whisper_recipient: Option<String>,
    /// Legacy zero-ink flag (exe 2018 rows use tag inks, not zero ink).
    pub zero_ink: bool,
    /// Explicit XRGB row ink override when the exe tag fixes ink (`0x48f090`).
    pub ink_override: Option<u32>,
}

impl ChannelChatMessage {
    /// Player chat row (2013).
    #[must_use]
    pub fn user(sender: &str, text: &str) -> Self {
        Self {
            sender: sender.to_owned(),
            text: text.to_owned(),
            admin: false,
            system_line: false,
            whisper_recipient: None,
            zero_ink: false,
            ink_override: None,
        }
    }

    /// Administrator chat row (2014).
    #[must_use]
    pub fn admin(sender: &str, text: &str) -> Self {
        Self {
            sender: sender.to_owned(),
            text: text.to_owned(),
            admin: true,
            system_line: false,
            whisper_recipient: None,
            zero_ink: false,
            ink_override: None,
        }
    }

    /// Incoming whisper row (2019): the recipient is the local
    /// addressee, kept so the row names both ends.
    #[must_use]
    pub fn whisper(sender: &str, recipient: &str, text: &str) -> Self {
        Self {
            sender: sender.to_owned(),
            text: text.to_owned(),
            admin: false,
            system_line: false,
            whisper_recipient: Some(recipient.to_owned()),
            zero_ink: false,
            ink_override: None,
        }
    }

    /// Lobby announcement row (2016).
    #[must_use]
    pub fn announcement(text: &str) -> Self {
        Self {
            sender: String::new(),
            text: text.to_owned(),
            admin: true,
            system_line: false,
            whisper_recipient: None,
            zero_ink: false,
            ink_override: None,
        }
    }

    /// 2018 refusal row: `0x55c190` formats `0x64d8e0` and posts `(line,0,0)`
    /// which `0x48f090` paints in `0x129fc9` system ink (visible glyphs).
    /// Escapes verified byte-identical to `0x64d8e0 + 2` CP949 suffix
    /// (`ev_7b8be830861487a22b1969330d6c06689b8dc7b378fa48ee287bca3e89e5ba38`).
    #[must_use]
    pub fn refusal(name: &str) -> Self {
        Self {
            sender: String::new(),
            text: format!(
                "{name}\u{b2d8}\u{c5d0}\u{ac8c} \u{ba54}\u{c2dc}\u{c9c0}\u{b97c} \u{bcf4}\u{b0b4}\u{c9c0} \u{babb}\u{d588}\u{c2b5}\u{b2c8}\u{b2e4}."
            ),
            admin: false,
            system_line: false,
            whisper_recipient: None,
            zero_ink: false,
            ink_override: Some(chat_system_ink()),
        }
    }

    /// 2018 delivery row: `0x55c190` formats `"[%12s] << %s"` with the
    /// `0x768590` cursor name and second-string content; `0x48f090` inks
    /// tag `0x7e2` with `0xffc800` COLORREF (XRGB `0,200,255`).
    #[must_use]
    pub fn delivery(name: &str, content: &str) -> Self {
        Self {
            sender: String::new(),
            text: format!("[{name:>12}] << {content}"),
            admin: false,
            system_line: false,
            whisper_recipient: None,
            zero_ink: false,
            ink_override: Some(pack_xrgb(0x00, 0xC8, 0xFF)),
        }
    }

    /// Opcode-0 system row (`0x48f090` low tag 0 branch, `0x129fc9` ink).
    #[must_use]
    pub fn system(text: &str) -> Self {
        Self {
            sender: String::new(),
            text: text.to_owned(),
            admin: false,
            system_line: true,
            whisper_recipient: None,
            zero_ink: false,
            ink_override: None,
        }
    }

    /// Rank-notice row (2029).
    #[must_use]
    pub fn rank(nickname: &str, song_title: &str, ranking: i32) -> Self {
        Self {
            sender: String::new(),
            text: rank_notice_board_text(nickname, song_title, ranking),
            admin: true,
            system_line: false,
            whisper_recipient: None,
            zero_ink: false,
            ink_override: None,
        }
    }
}

/// Notice-board text of one rank notice (2029) in the exe field order:
/// nickname, song title, ranking. The five board writers match the staged
/// music id against the song table, then format nickname plus resolved
/// title plus ranking through VA `0x647f98` (file `0x247f98`,
/// `ev_133075857d3238c74755d5877b7f0947bf716daf2cf1829fc7dd722ab2074fba`):
/// trailing space included. The shell stages no song table, so callers
/// pass `M{id}` while it names no song.
#[must_use]
pub fn rank_notice_board_text(nickname: &str, song_title: &str, ranking: i32) -> String {
    format!(
        "{nickname} 음악전사님께서 [{song_title}] 곡에 새로운 랭킹 [{ranking}]위가 되셨습니다~ "
    )
}

/// Display text of one channel row: the waiting `[%12s] %s` bracket
/// line for channel rows; whisper rows use the 2019 receive formatter
/// `[%12s] >> %s` (VA `0x64d918`, handler `FUN_0055c280`,
/// `ev_c983075190aa83ad275a9cfd1192f7f0665fd53831d6d6387e37894d24980bbe`);
/// sender-less rows (announcements and rank notices) paint their text
/// bare (no bracket without a sender).
#[must_use]
pub fn channel_chat_row_text(message: &ChannelChatMessage) -> String {
    if message.whisper_recipient.is_some() {
        return format!("[{:>12}] >> {}", message.sender, message.text);
    }
    if message.sender.is_empty() {
        return message.text.clone();
    }
    format!("[{:>12}] {}", message.sender, message.text)
}

/// Rows the channel history shows: the newest [`CHANNEL_CHAT_VISIBLE_ROWS`].
#[must_use]
pub fn channel_chat_visible_messages(messages: &[ChannelChatMessage]) -> &[ChannelChatMessage] {
    let skip = messages.len().saturating_sub(CHANNEL_CHAT_VISIBLE_ROWS);
    messages.get(skip..).unwrap_or(&[])
}

/// Paint live channel rows below the channel list: the newest visible
/// rows stack at the lobby 8 px pitch, straight on the scene (no scrim
/// band), each in its appended ink — 2014 admin rows, 2016
/// announcements, and 2029 rank notices amber, every other row user
/// gray ([`chat_row_ink`]). Rows come only from live packets; empty
/// histories paint nothing.
pub fn paint_channel_chat(
    frame: &mut Frame<'_>,
    messages: &[ChannelChatMessage],
    channel_rows: usize,
) {
    for (offset, message) in channel_chat_visible_messages(messages).iter().enumerate() {
        let step = i32::try_from(offset).unwrap_or(i32::MAX);
        let y = index_as_row(channel_rows, frame.h as i32)
            .saturating_add(CHANNEL_ROW_H)
            .saturating_add(step.saturating_mul(CHANNEL_CHAT_ROW_H));
        draw_text(
            frame,
            frame.w as i32 / 4,
            y,
            &channel_chat_row_text(message),
            chat_row_ink_for(message),
        );
    }
}

/// Staged room-lobby chat list (`IDC_LIST_SROOM_CHAT 0x13800014`).
pub(crate) const ROOM_CHAT_LIST_CODE: u32 = 0x1380_0014;
/// Staged room-lobby chat input line (`IDC_EDIT_SROOM_CHAT 0x13300015`).
pub(crate) const ROOM_CHAT_EDIT_CODE: u32 = 0x1330_0015;
/// Row pitch of the room history box in native px. Frame-measured
/// in the pinned 7.55 room frame: row ink tops sit at
/// `list.y + 2 + 17k` (y=434/451/468/485/502/519 against the list
/// rect y=432), the same 17 px the waiting box measures
/// ([`WAITING_CHAT_ROW_H`]) for the CListBox-plus-`TEXT_*_CHAT`
/// widget pair.
pub(crate) const ROOM_CHAT_ROW_H: i32 = 17;
/// First-row ink inset below the list rect top in native px
/// (pinned frame: ink at y=434 against rect y=432). The draw
/// inset is one more than the ink inset: at this em the
/// rasterizer's glyph tops land 1 px above the cell top they are
/// drawn at, both measured against the pinned frame's ink tops.
pub(crate) const ROOM_CHAT_TOP_INSET: i32 = 3;
/// Glyph em of the room history rows in native px (pinned frame:
/// 8 px ink, the ~9 px em the DESC and rank wells in the same
/// scene ride; the exe's squeezed 6 px advance is glyph
/// presentation under owner ruling e8d01, so the em pins the ink
/// height while advances follow the modern rasterizer).
pub(crate) const ROOM_CHAT_PX_SCALE: f32 = 9.0;
/// Focus-caret inset inside the room input rect: the waiting box's
/// exe-measured inset ([`WAITING_CHAT_CARET_INSET`]) borrowed for the
/// taller-by-one-pixel room edit (UNMEASURED, same next step).
pub(crate) const ROOM_CHAT_CARET_INSET: (i32, i32) = WAITING_CHAT_CARET_INSET;

/// Paint the room lobby chat panel (ticket #37): the newest history
/// rows stack from the staged `IDC_LIST_SROOM_CHAT` origin at
/// [`ROOM_CHAT_ROW_H`], each in its appended ink ([`chat_row_ink`]),
/// and the draft line inks the staged `IDC_EDIT_SROOM_CHAT` origin with
/// the focus caret at the borrowed inset. Both rects come from the
/// parsed staged block (owner rule `f38f3`): without them the painter
/// draws nothing (no fallback geometry is invented). Rows come from
/// live packets and the exe's local opcode-0 system posts (the
/// room-entry hints and PC-room notices).
pub fn paint_room_chat(
    frame: &mut Frame<'_>,
    messages: &[ChannelChatMessage],
    input: &str,
    placements: &[ScenePlacement],
) {
    paint_room_chat_from_top(frame, messages, input, placements, 0);
}

/// Paint the visible room history rows into the staged list rect
/// at the pinned frame layout ([`ROOM_CHAT_TOP_INSET`],
/// [`ROOM_CHAT_ROW_H`], [`ROOM_CHAT_PX_SCALE`]), each row in its
/// appended ink. Zero-ink rows (the 2018 refusal kind) paint no
/// glyphs, as the exe posts them with no color at all.
fn paint_room_chat_history(frame: &mut Frame<'_>, list: Rect, rows: &[ChannelChatMessage]) {
    if rows.is_empty() || list.w == 0 || list.h == 0 {
        return;
    }
    let frame_scale = text_frame_scale(frame);
    let scale = ROOM_CHAT_PX_SCALE * frame_scale;
    if scale <= 0.0 {
        return;
    }
    let inset = (ROOM_CHAT_TOP_INSET as f32 * frame_scale).round() as i32;
    let pitch = (ROOM_CHAT_ROW_H as f32 * frame_scale).round().max(1.0) as i32;
    let mut image = o2jam_text::Image::blank(list.w, list.h);
    for (offset, message) in rows.iter().enumerate() {
        let ink = chat_row_ink_for(message);
        if ink == 0 {
            continue;
        }
        let y =
            inset.saturating_add(pitch.saturating_mul(i32::try_from(offset).unwrap_or(i32::MAX)));
        if y >= list.h as i32 {
            break;
        }
        o2jam_text::draw_text(
            &mut image,
            o2jam_text::system_font(),
            0,
            y.max(0),
            &channel_chat_row_text(message),
            caption_ink(ink),
            scale,
        );
    }
    composite_text_image(frame, &list, &image);
}

/// Same room panel with an explicit focus-caret phase. The exe
/// creates the chat edit and focuses it on room entry (`FUN_0048ef00`,
/// file `0x48ef00`, batch EV `ev_71c5651f…`), so the caret blinks; a
/// pinned instant can sit in its off phase.
pub fn paint_room_chat_from_top_with_caret(
    frame: &mut Frame<'_>,
    messages: &[ChannelChatMessage],
    input: &str,
    placements: &[ScenePlacement],
    top: usize,
    caret_visible: bool,
) {
    let (frame_w, frame_h) = (frame.w, frame.h);
    let staged = |code: u32| {
        placements
            .iter()
            .find(|placed| placed.code == code)
            .map(|placed| scale_rect_to_frame(&placed.rect, frame_w, frame_h))
    };
    if let Some(list) = staged(ROOM_CHAT_LIST_CODE) {
        let pitch = u32::try_from(ROOM_CHAT_ROW_H).unwrap_or(1);
        let rows = usize::try_from(list.h / pitch).unwrap_or(0);
        let skip = messages.len().saturating_sub(rows).saturating_sub(top);
        paint_room_chat_history(frame, list, messages.get(skip..).unwrap_or(&[]));
    }
    let Some(edit) = staged(ROOM_CHAT_EDIT_CODE) else {
        return;
    };
    if !input.is_empty() {
        draw_text(frame, edit.x, edit.y, input, art_title_ink());
    }
    // The staged edit rectangle doubles as the opener's bounds. No
    // font is loaded here: one-cell metrics keep the existing caret
    // geometry while the open/clamp/line-count arms decide readiness.
    let opened = open_edit_control(
        [
            edit.x,
            edit.y,
            edit.x
                .saturating_add(i32::try_from(edit.w).unwrap_or(i32::MAX)),
            edit.y
                .saturating_add(i32::try_from(edit.h).unwrap_or(i32::MAX)),
        ],
        (1, 1),
        (frame_w as i32, frame_h as i32),
        0,
    );
    if !opened.is_some_and(|state| state.caret_ready(caret_visible)) {
        return;
    }
    let caret_x = edit
        .x
        .saturating_add(ROOM_CHAT_CARET_INSET.0)
        .saturating_add(i32::try_from(text_width(input)).unwrap_or(i32::MAX));
    fill_rect(
        frame,
        &Rect {
            x: caret_x,
            y: edit.y.saturating_add(ROOM_CHAT_CARET_INSET.1),
            w: WAITING_CHAT_CARET_SIZE.0,
            h: WAITING_CHAT_CARET_SIZE.1,
        },
        art_title_ink(),
    );
}

/// The same room panel, scrolled `top` rows back from the newest line
/// (`IDC_SCROLL_SROOM_CHAT` parent notify 0x13/0x14), with the caret on.
pub fn paint_room_chat_from_top(
    frame: &mut Frame<'_>,
    messages: &[ChannelChatMessage],
    input: &str,
    placements: &[ScenePlacement],
    top: usize,
) {
    paint_room_chat_from_top_with_caret(frame, messages, input, placements, top, true);
}

#[cfg(test)]
mod edit_open_statics {
    use super::*;

    /// CONFIRMED seam guard; fresh evidence
    /// `ev_34586bea693362b073e86af7534ca6cf5ac42126321e684c2cf093e66861f47d`.
    /// Tier 0 seam: the opener is a pure word-and-bounds calculation;
    /// the window's real font and IME context are outside this pin.
    /// Exe: FUN_00514990 at VA `0x514990` / file `0x114990`,
    /// ev_32d2.cddf.6e07.196a.e546.8444.e48e.8420.1921.5b68.9361.
    /// 5572.a163.2fa1.1fee.0015. The `+0x84` prime is the mask fill
    /// byte (paint `FUN_00514ce0` file `0x114ce0`, REA
    /// `ev_903b085508f0d3e85db72a4c260939ff473e0068f932888a3c4f237d05744008`):
    /// flag `0x100` fills masked segments with `*` and never gates
    /// the caret, whose blink is the paint's own time phase.
    #[test]
    fn tier0_edit_open_pins_bounds_metrics_and_mask_byte() {
        let opened = open_edit_control([20, 563, 460, 583], (6, 12), (800, 600), 0x100)
            .expect("a font with metrics opens");
        assert_eq!((opened.rect.x, opened.rect.y), (20, 563));
        assert_eq!((opened.rect.w, opened.rect.h), (440, 20));
        assert_eq!(
            opened.lines, 0,
            "open passes a zero fallback and current count"
        );
        assert_eq!(opened.mask_fill_byte, 0x2a);
        assert!(opened.enabled);
        assert!(
            opened.caret_ready(true),
            "a masked edit still blinks its caret on the time phase"
        );

        let plain = open_edit_control([20, 563, 460, 583], (6, 12), (800, 600), 0)
            .expect("plain flags still open");
        assert_eq!(plain.mask_fill_byte, 0);
        assert!(plain.caret_ready(true));
        assert_eq!(
            open_edit_control([20, 563, 460, 583], (0, 12), (800, 600), 0),
            None,
            "no font metrics means no open"
        );
    }

    /// CONFIRMED seam guard; fresh evidence
    /// `ev_34586bea693362b073e86af7534ca6cf5ac42126321e684c2cf093e66861f47d`.
    /// Tier 0 seam: the blink phase is the exe paint's own clock
    /// read, pinned at both edges of the 500 ms half-period. Exe:
    /// `FUN_00514ce0` VA `0x514ce0` / file `0x114ce0` draws the
    /// caret bar only while `(timeGetTime() / 500) % 2 == 0` (REA
    /// `ev_903b085508f0d3e85db72a4c260939ff473e0068f932888a3c4f237d05744008`);
    /// no timer message arms it (window proc `FUN_00518230` file
    /// `0x118230`, REA `ev_1a0a21291c9ff7c3651ac94441a40404c3a50d5d00e123d485950c3595fb637a`).
    /// The live caller folds this phase into the room chat caret
    /// at `ScreenGame::paint_room`.
    #[test]
    fn edit_caret_blink_phase_is_the_500ms_paint_clock() {
        assert_eq!(EDIT_CARET_BLINK_HALF_PERIOD_MS, 500);
        for now_ms in [0, 1, 499, 1000, 1499] {
            assert!(edit_caret_blink_visible(now_ms), "{now_ms} ms is on-phase");
        }
        for now_ms in [500, 999, 1500] {
            assert!(
                !edit_caret_blink_visible(now_ms),
                "{now_ms} ms is off-phase"
            );
        }
    }

    /// CONFIRMED seam guard; fresh evidence
    /// `ev_34586bea693362b073e86af7534ca6cf5ac42126321e684c2cf093e66861f47d`.
    /// Tier 0 seam: rectangle expansion and the disable arm are pure
    /// arithmetic on supplied bounds.
    /// Exe: FUN_00517dd0 at VA `0x517dd0` / file `0x117dd0`,
    /// ev_7b11.9d44.8ec3.0328.67a3.7a31.2c55.a3cc.2dc9.9aee.ead1.
    /// cb62.ce7c.c933.3ae4.40b8.
    #[test]
    fn tier0_edit_rect_expands_by_four_and_disables_offscreen() {
        let (rect, enabled) = clamp_edit_rect([10, 20, 12, 24], (6, 12), (800, 600));
        assert_eq!((rect.x, rect.y, rect.w, rect.h), (10, 20, 10, 16));
        assert!(enabled);

        let (_, off_right) = clamp_edit_rect([10, 20, 900, 24], (6, 12), (800, 600));
        assert!(!off_right, "a right edge past the screen disables");
        let (_, off_bottom) = clamp_edit_rect([10, 20, 12, 700], (6, 12), (800, 600));
        assert!(!off_bottom, "a bottom edge past the screen disables");
        let (_, negative) = clamp_edit_rect([-1, 20, 12, 24], (6, 12), (800, 600));
        assert!(!negative, "a negative origin disables");
    }

    /// CONFIRMED seam guard; fresh evidence
    /// `ev_34586bea693362b073e86af7534ca6cf5ac42126321e684c2cf093e66861f47d`.
    /// Tier 0 seam: the line-count choice is pure integer math.
    /// Exe: FUN_00517f00 at VA `0x517f00` / file `0x117f00`,
    /// ev_2021.efc5.2874.a258.5664.30aa.6b7f.ffa9.d4c8.2788.16a6.
    /// 3d94.44b4.355b.9d00.90b6.
    #[test]
    fn tier0_edit_line_count_uses_derived_or_fallback() {
        let rect = Rect {
            x: 0,
            y: 0,
            w: 99,
            h: 20,
        };
        assert_eq!(edit_line_count(rect, 8, 3, 7), 7);
        assert_eq!(edit_line_count(rect, 8, -1, 7), 11, "(99-4)/8");
        assert_eq!(edit_line_count(rect, 8, 20, 7), 11);
        assert_eq!(edit_line_count(rect, 0, 3, 7), 7);
    }
}

#[cfg(test)]
mod ime_conversion_statics {
    use super::*;

    /// CONFIRMED seam guard; fresh evidence
    /// `ev_34586bea693362b073e86af7534ca6cf5ac42126321e684c2cf093e66861f47d`.
    /// Guard: the conversion switch writes the flag normalized to `0`/`1`,
    /// keeps the sentence word, and releases the context on both arms.
    ///
    /// Tier 0 seam: the setter is a pure word calculation here because
    /// this host holds no input-method context — the live chat open
    /// (`main.rs::run_play` -> `ScreenGame::paint` ->
    /// `paint_room_chat_from_top_with_caret` -> `open_edit_control`)
    /// therefore takes the null-context arm, where the exe writes no
    /// conversion word either. The context arm is pinned as the seam an
    /// IME-backed host would drive; the Tier 3 IME key leg stays OPEN.
    /// Exe: FUN_0051a4f0 at VA `0x51a4f0` / file `0x11a4f0`,
    /// ev_605880d533f9cb55c2312b522c86aac04844421fce9ff6e1b8c74193b46f24bf.
    #[test]
    fn tier0_ime_conversion_follows_the_mode_flag_and_releases_the_context() {
        let read_back = ImeConversionStatus {
            conversion: 0,
            sentence: 0x9,
        };

        let on = read_back.switched(true, 5);
        assert_eq!(
            on.written,
            Some(1),
            "any nonzero flag asks for conversion on"
        );
        assert_eq!(on.status.conversion, 1);
        assert_eq!(
            on.status.sentence, 0x9,
            "the sentence word goes back unchanged"
        );
        assert!(on.sentence_preserved);
        assert!(on.released, "a context is released after the write");

        let off = ImeConversionStatus {
            conversion: 1,
            sentence: 0x9,
        }
        .switched(true, 0);
        assert_eq!(off.written, Some(0), "a zero flag turns conversion off");
        assert_eq!(off.status.conversion, 0);
        assert_eq!(off.status.sentence, 0x9);

        let no_context = read_back.switched(false, 5);
        assert_eq!(no_context.written, None, "no context means no write");
        assert_eq!(
            no_context.status, read_back,
            "no context leaves both words as they were read"
        );
        assert!(
            no_context.released,
            "the exe releases the context even when none answered"
        );

        let opened = open_edit_control([20, 563, 460, 583], (6, 12), (800, 600), 0)
            .expect("plain flags still open");
        assert_eq!(opened.ime.written, None);
        assert!(opened.ime.released);
        assert_eq!(opened.ime.status.conversion, 0);
    }
}
