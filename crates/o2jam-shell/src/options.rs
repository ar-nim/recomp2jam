//! Options dialog settings (`option.ini` beside the install root).
//!
//! The gear disc on the planet board opens the `Dialog_Option_*`
//! sheets (Key / Sound / Game tabs). This module owns the values
//! behind those sheets plus their file form — the game owns one
//! [`OptionsSettings`], loads it at boot, and writes it back on
//! the tab SAVE commit. Nothing here paints: the painter consumes
//! the staged sheets, and the highway keeps its own rendering
//! until the rig names each arm (see OPEN items below).
//!
//! Exe pins (7.55 `OTwo.exe`, md5
//! `34b789ff557a9bf6a1f275010dcaaceb`, objdump 2.47, 2026-11-10;
//! IAT `GetPrivateProfileIntA` `0x63f268`,
//! `WritePrivateProfileStringA` `0x63f26c`):
//!
//! - `Key`/`KEY_1..KEY_7` ← `option.ini`, DirectInput defaults
//!   `0x1F/0x20/0x21/0x39/0x24/0x25/0x26` (S D F Space J K L).
//!   7.55 builds a 37-byte key table in the input object at `+0x344`
//!   (indexes `1..=7` are the lanes) in `FUN_00543290` (VA `0x543290`,
//!   file `0x143290`), and rebuilds the 0x80-byte DIK→lane reverse
//!   map at VA `0x67ebb0` (file `0x27ebb0`) from the same entries.
//!   The polled consumer `FUN_005441b0` (VA `0x5441b0`) and the
//!   buffered thread `FUN_00544ca0` (VA `0x544ca0`) read those
//!   tables; their config→runtime handoff in this client stays OPEN.
//! - `Sound`/`GameBGVolume` ← `option.ini`, default 255, stored at
//!   object `+0x68` (file `0x14bb45`); written back at file
//!   `0x14badb` through the same section/key/file names.
//! - `Sound`/`NoteKeyVolume` ← `option.ini`, default 255, stored at
//!   object `+0x36164` (file `0x151587`); written at `0x151475`.
//! - `Sound`/`NoteBGVolume` ← `option.ini`, default 255, stored at
//!   object `+0x36168` (file `0x1516d7`).
//! - `Sound`/`BGVolume` ← `option.ini`, default 255, stored at
//!   object `+0x3616c` (file `0x1517a7`); written at `0x151745`.
//! - `MODE`/`Mode` ← `option.ini`, raw default 0 rewritten to 2 by
//!   the exe's load path (`0x43a630`), stored at object `+0xa34`
//!   (file `0x1a46e0`); the `1`/`2` arms drive the window apply at
//!   file `0x3a06c`.
//! - `NoteScreen`/`BlendHalf` ← `option.ini`, raw default 3
//!   rewritten to 1 by the same load path, stored at object `+0xa3c`
//!   (file `0x1a4798`).
//! - `NOTE`/`NoteType` ← `option.ini`, default 0; the exe rewrites
//!   values above 1 to 0 (`0x43a630`) into play-object `+0xeb4`
//!   (file `0x1713c7`); value 2 is a dead alias of 1 (ticket #18
//!   static hunt: zero-vs-nonzero branch file `0x171480`).
//! - `NOTE`/`NoteTail` ← `option.ini`, default 2; values above 3
//!   are rewritten to 2 (`0x43a630`) into the global at `0x67feac`
//!   (file `0x16bf47`), indexing the four float pairs at `0x67fe8c`.
//!   The bytes after the table are the option global, not a fifth pair
//!   (`docs/pins/result-playing.md`, senior pass 2026-11-25).
//! - `LONGNOTEMODE`/`LongnoteMode` ← `Option.ini`, default 3,
//!   snapshotted into the play object at `+0x17d8` at song setup
//!   (file `0x16fb06`); the one consumer tests equality with 1
//!   (file `0x16E372`).
//!
//! Ours-by-design (never exe proof) and OPEN:
//!
//! - Slider↔key mapping on the Sound tab and the live BGM-gain
//!   application: the exe pins the four keys above, not which slider
//!   writes which key. The step itself is exe-pinned as 4 by
//!   `0x43bf30` (file `0x3bf30`, evidence `ev_d3068d91…`). Next step:
//!   rig SAVE-diff (move one slider, SAVE, diff `option.ini`).
//! - Button→value order on the Game tab is pinned by the
//!   `CDOptionGame` repaint and click arms (static findings §4–5):
//!   NoteType1/2→0/1, guide Long/Middle/Short/NoUse→3/2/1/0,
//!   ModeFull/Win→2/1, BlendHalf Yes/No→1/0, Longnote Used/None→1/0.
//!   The dialog offers only four guide buttons for the five table
//!   slots, so tail value 4 lights no button. Which shape or window
//!   mode each arm draws stays OPEN.
//! - `Option_Game_EffectHigh/Normal/Low` has no ini key anywhere in
//!   the sweep: an in-memory selection, never persisted. Next step:
//!   SAVE-diff rig to find its key, if any.
//! - The effective defaults used here (Mode 2, Longnote 1,
//!   BlendHalf 1) follow the exe's load rewrites. The raw values 0,
//!   3 and 3 exist only before those rewrites.

use std::cell::Cell;
use std::ops::RangeInclusive;
use std::path::Path;
use std::sync::atomic::{AtomicU8, Ordering};
use winit::keyboard::KeyCode;

use crate::playing::ImageFaceBranch;

/// Seven play lanes, left to right (mirrors the shell lane count
/// without depending on it).
pub const OPTION_LANES: usize = 7;

/// The exe's 37-byte DIK-order table (dialog `+0x198`; filled by
/// `FUN_00438080` at VA `0x438080`; searched by `FUN_00439230` at VA
/// `0x439230`). Both rebind readers (`FUN_00438e80` 7-key, `FUN_004395e0`
/// 3-key) refuse a DIK outside this table, and `0x439000` / `0x439780`
/// paint the bound key as caption frame `index + 1`. Order: Q..P,
/// `[`, `]`, A..L, `;`, `'`, Z..M, `,`, `.`, `/`, R Shift, L Shift,
/// Space, Enter. This array is the one source for the key-caption
/// glyph index and for the two-way KeyCode map below.
pub const EXE_KEY_TABLE: [u8; 37] = [
    0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x1E, 0x1F, 0x20, 0x21,
    0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x2C, 0x2D, 0x2E, 0x2F, 0x30, 0x31, 0x32, 0x33, 0x34,
    0x35, 0x36, 0x2A, 0x39, 0x1C,
];

/// Exe DirectInput defaults for `KEY_1..KEY_7` (claims B37):
/// S D F Space J K L.
pub const DEFAULT_LANE_DIK: [u8; OPTION_LANES] = [0x1F, 0x20, 0x21, 0x39, 0x24, 0x25, 0x26];

/// Separate three-key bind table: the exe constructor `0x438080`
/// selects 3K and capture `play-02-key-rest` pins 3KEY_1 to L Shift
/// (DIK `0x2A`). The same capture shows R Shift and Enter in the 3K
/// set; their slot order (indexes 2 and 3) is an OPEN stand-in until
/// a per-button capture pins it. Index 1 is the skipped duplicate
/// caption rect (`0x439780`). This table is in-memory only: the ini
/// `Key` section holds the seven-key table.
pub const DEFAULT_THREE_KEY_DIK: [u8; OPTION_LANES] = [0x2A, 0x00, 0x36, 0x1C, 0x00, 0x00, 0x00];

/// Default lane keys for the 3-key family (`3Key` KEY_1/3/4
/// 0x2a/0x36/0x1c; lanes 1/5/6 are zero).
pub const DEFAULT_THREE_KEY_KEYS: [Option<KeyCode>; OPTION_LANES] = [
    Some(KeyCode::ShiftLeft),
    None,
    Some(KeyCode::ShiftRight),
    Some(KeyCode::Enter),
    None,
    None,
    None,
];

/// Default lane keys resolving [`DEFAULT_LANE_DIK`].
pub const DEFAULT_LANE_KEYS: [KeyCode; OPTION_LANES] = [
    KeyCode::KeyS,
    KeyCode::KeyD,
    KeyCode::KeyF,
    KeyCode::Space,
    KeyCode::KeyJ,
    KeyCode::KeyK,
    KeyCode::KeyL,
];

/// Exe default for the four `Sound` volumes (255, full on).
pub const DEFAULT_SOUND_VOLUME: u8 = 255;

/// Exe slider step (`0x43bf30`, file `0x3bf30`, evidence
/// `ev_d3068d91…`): each Down/Up arm moves its volume word by 4
/// inside the 0–255 domain. The old ours-by-design 8 was retired
/// when that static pin landed.
pub const SOUND_SLIDER_STEP: u8 = 4;

/// Full-scale divisor for the four linear volume gains.
const FULL_VOLUME: f32 = 255.0;

/// The four `Sound` words as applied by a running song.
///
/// The exe pins the words (`docs/options.md`) and the first-knob
/// coupling (`#712`). The two song words (`NoteKeyVolume`,
/// `NoteBGVolume`) reach the mixer per cue through
/// [`Self::cue_gain`]: the strike helper `FUN_005703f0` (file
/// `0x1703f0`) routes by the played slot id, not by which pump
/// queued the cue (`docs/audio-playing-cues-statics.md`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InSongMix {
    /// `Sound`/`GameBGVolume` (the scene-BGM cue gain).
    scene_bgm: f32,
    /// `Sound`/`BGVolume` (the UI-effect gain).
    ui_effect: f32,
    /// `Sound`/`NoteBGVolume` (high-bank song cues, slot >= 1000).
    song_bgm: f32,
    /// `Sound`/`NoteKeyVolume` (low-bank song cues, slot < 1000).
    note_key: f32,
    /// Raw `NoteBGVolume` word (the per-cue dB term reads it fresh).
    song_bgm_word: u8,
    /// Raw `NoteKeyVolume` word (the per-cue dB term reads it fresh).
    note_key_word: u8,
}

impl InSongMix {
    /// Scene-BGM cue gain (`Sound`/`GameBGVolume`).
    #[must_use]
    pub const fn scene_bgm_gain(self) -> f32 {
        self.scene_bgm
    }

    /// UI-effect gain (`Sound`/`BGVolume`).
    #[must_use]
    pub const fn ui_effect_gain(self) -> f32 {
        self.ui_effect
    }

    /// High-bank song gain word (`Sound`/`NoteBGVolume`), linear.
    /// Live cues read [`Self::cue_gain`] (per-slot routing + dB).
    #[must_use]
    pub const fn song_bgm_gain(self) -> f32 {
        self.song_bgm
    }

    /// Struck-key gain (`Sound`/`NoteKeyVolume`).
    #[must_use]
    pub const fn note_key_gain(self) -> f32 {
        self.note_key
    }

    /// The slot id the strike helper derives from a decoded chart
    /// sample and its flag word (`FUN_005703f0`, file `0x1703f0`):
    /// the decoded id is the payload code minus one, and bit 26 of
    /// the payload (flags bit 10) adds `0x3e8` (1000) to that id
    /// (add at file `0x170431`), naming the high bank. Every other
    /// note keeps its decoded id. The 2000-slot table refusal
    /// (`id > 1999`) stays a bank lookup miss in this client.
    #[must_use]
    pub const fn exe_cue_slot(sample: u32, flags: u16) -> u32 {
        if flags & 0x0400 != 0 {
            (sample & 0x0fff) + 1000
        } else {
            sample
        }
    }

    /// Voice pan for one song cue in DirectSound pan units
    /// (hundredths of a decibel, `-10000` full left to `10000` full
    /// right), derived from the payload pan step: bits 16-19 (flags
    /// bits 0-3), defaulting to 8 when the field is zero, shaped as
    /// `(100 - step * 12.5) * -30` (`FUN_00551b20` file `0x151b20`:
    /// the pan constant `12.5` at VA `0x64c1e0`, `100` at VA
    /// `0x644548`, `-30` at VA `0x64ce40`; evidence
    /// `ev_74bbaa2d21da1fd0bc8e6d9db9f206abd58b8ffe0ecbb6e706df68af4c52698a`).
    /// Step 8 (and the zero field) is centered at `0`; step 1 is
    /// `-2625`, step 15 is `+2625`, in equal `375` steps. The helper
    /// `FUN_005703f0` (file `0x1703f0`) forces step 8 on the
    /// high-bank arm (payload bit 26, flags bit 10): there the pan
    /// is centered whatever the payload field carries. The value
    /// rides [`AudioBackend::play_key_panned`] beside
    /// [`Self::cue_gain`], never folded into the gain.
    #[must_use]
    pub fn cue_pan_hundredths_db(flags: u16) -> i32 {
        if flags & 0x0400 != 0 {
            return 0;
        }
        let step = i32::from(flags & 0x000f);
        let step = if step == 0 { 8 } else { step };
        (step - 8) * 375
    }

    /// Linear gain for one song cue (strike, empty press, or backing).
    ///
    /// The exe sets the voice volume in hundredths of a decibel:
    /// `(100 - volume * step / 255 * 6.25) * -30`, where `volume` is
    /// the `NoteKeyVolume` word for slots below 1000 and the
    /// `NoteBGVolume` word above (`FUN_00551b20` file `0x151b20`,
    /// getters `FUN_00551580`/`FUN_005516d0`), and `step` is payload
    /// bits 20-23 (flags bits 4-7), defaulting to 16 when the field
    /// is zero. Defaults (word 255, step 16) give 0 dB = unity; a
    /// zero word still gives -3000 (10^-1.5), never digital silence.
    /// On the high-bank arm (payload bit 26) the strike helper
    /// passes step `16` outright (`FUN_005703f0` file `0x1703f0`),
    /// so the payload volume field is ignored there; the pan twin
    /// is [`Self::cue_pan_hundredths_db`].
    #[must_use]
    pub fn cue_gain(self, sample: u32, flags: u16) -> f32 {
        let volume = if Self::exe_cue_slot(sample, flags) < 1000 {
            self.note_key_word
        } else {
            self.song_bgm_word
        };
        let step = if flags & 0x0400 != 0 {
            16
        } else {
            let step = (flags >> 4) & 0x0f;
            if step == 0 {
                16
            } else {
                step
            }
        };
        let decibels_hundredths =
            (100.0 - f32::from(volume) * f32::from(step) / FULL_VOLUME * 6.25) * -30.0;
        10f32.powf(decibels_hundredths / 2000.0)
    }

    fn from_words(words: [u8; 4]) -> Self {
        let [game_bg, bg, note_bg, note_key] = words;
        let gain = |word: u8| f32::from(word) / FULL_VOLUME;
        Self {
            scene_bgm: gain(game_bg),
            ui_effect: gain(bg),
            song_bgm: gain(note_bg),
            note_key: gain(note_key),
            song_bgm_word: note_bg,
            note_key_word: note_key,
        }
    }
}

/// Exe default `NOTE`/`NoteType` (file `0x1713c7`).
pub const DEFAULT_NOTE_TYPE: u8 = 0;

/// Exe default `NOTE`/`NoteTail` (file `0x16bf47`).
pub const DEFAULT_NOTE_TAIL: u8 = 2;

thread_local! {
    /// Mirror of the exe's `0x67feac` selection global. Thread-local
    /// so concurrent headless legs cannot overwrite each other's choice.
    static NOTE_TAIL_SELECTION: Cell<u8> = const { Cell::new(DEFAULT_NOTE_TAIL) };
}

/// Read the exe-mirrored `NoteTail` selection global (`0x67feac`).
#[must_use]
pub fn selected_note_tail() -> u8 {
    NOTE_TAIL_SELECTION.with(Cell::get)
}

fn stage_note_tail(note_tail: u8) {
    NOTE_TAIL_SELECTION.with(|selection| selection.set(note_tail));
}

/// Effective default `NoteScreen`/`BlendHalf`: the exe reads raw
/// default 3 (`0x1a4798`) and its load path rewrites 3 to 1
/// (`0x43a630`), so a fresh client behaves as 1.
pub const DEFAULT_BLEND_HALF: i32 = 1;

/// Effective default `MODE`/`Mode`: the exe reads raw default 0
/// (`0x1a46e0`) and its load path rewrites 0 to 2 (`0x43a630`).
pub const DEFAULT_MODE: i32 = 2;

/// Effective default `LONGNOTEMODE`/`LongnoteMode` for the options
/// dialog: `FUN_0043a630` (VA `0x43a630`, file `0x3a630`,
/// ev_037c4fc0f6f33cbdaaf6a2d93d16a4c5c2a28dd3890c3ee86522d0395bc5c956,
/// ev_323ac08e…) reads the key with default 3 and rewrites 3 to 1
/// (and writes `1` to `option.ini`). The song-setup read
/// `FUN_0056f900` (file `0x16fb06`, ev_621327cb…) is a separate path
/// and keeps raw default 3.
pub const DEFAULT_LONGNOTE_MODE: i32 = 1;

/// Raw default of the separate song-setup `LongnoteMode` read
/// (`FUN_0056f900`, file `0x16fb06`, default 3, no rewrite; ev_621327cb…).
pub const SONG_SETUP_LONGNOTE_DEFAULT: i32 = 3;

/// Raw Game-sheet default for `3D_Mode` (`+0x190`, read through
/// `FUN_00415e20`, VA `0x415e20`, ev_32d8c66dd94bbc35e2fe5452038b7c11d0b039e64e5241fac651f2182c952762):
/// a missing registry value reads 0.
pub const DEFAULT_EFFECT_MODE: i32 = 0;

/// Machine 3D-effect fallback (`+0x18c`, copied into `+0x188` by
/// `FUN_0043ad20` only when `+0x190` is 1 or 3; ev_037c4fc0…).
pub const DEFAULT_EFFECT_FALLBACK: u8 = 2;

/// One exe `option.ini` writer group. Each tab SAVE writes only its
/// own section(s) and preserves the rest of the file
/// (`FUN_0043ab00` Game, `FUN_005437f0` Key, `FUN_00543510` 3Key,
/// `FUN_00551710`/`FUN_005515c0`/`FUN_00551440` Sound;
/// ev_323ac08e…, ev_66c52150…, ev_b4e7a087…).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionSaveSection {
    /// `NOTE`, `MODE`, `LONGNOTEMODE`, `NoteScreen` (`FUN_0043ab00`).
    Game,
    /// `Key` section, `KEY_1..KEY_7` (`FUN_005437f0`).
    Key7,
    /// `3Key` section, `KEY_1`, `KEY_3`, `KEY_4` (`FUN_00543510`).
    Key3,
    /// `Sound` section, the four volume keys (`FUN_00551710` etc.).
    Sound,
}

/// `option.ini` file name beside the install root (lifecycle §3).
/// The exe reads `option.ini` for most keys and `Option.ini` for
/// `LongnoteMode`; Win32 folds the case, so both names address one
/// file on Windows and the loader tries both on disk.
pub const OPTION_FILE_NAME: &str = "option.ini";
/// Capital-O spelling the exe uses for the `LongnoteMode` read.
pub const OPTION_FILE_NAME_CAPITAL: &str = "Option.ini";

/// Name of the persisted cursor switch. The exe writes this four-byte
/// value under the HKEY_CURRENT_USER subkey resolved by `0x5a8a30`
/// (`0x5a49d0`, file `0x1a49d0`, evidence
/// `ev_f3e39d04e30adf4aa3f9d73be44ef75cb1669e2885344e2e9dd1def72c823b`
/// prefix). This client keeps its settings in `option.ini`, so the
/// same value name lives in that file instead of a Windows registry.
pub const MOUSE_CURSOR_KEY: &str = "Mouse_Cursor";

/// Profile section holding [`MOUSE_CURSOR_KEY`] in this client. The
/// exe's registry subkey name is not pinned here; the section is
/// ours-by-design, while the value name and its 0/1 arms are pinned.
const MOUSE_CURSOR_SECTION: &str = "CURSOR";

/// The exe's `Mouse_Cursor` value and object `+0x24` cursor word:
/// `0` selects the image cursor (`+0x24 == 0`), `1` selects the
/// Windows pointer (`+0x24 != 0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseCursorMode {
    /// Windows pointer (`Mouse_Cursor` 1, `+0x24 != 0`).
    Windows,
    /// Image pointer (`Mouse_Cursor` 0, `+0x24 == 0`).
    Image,
}

/// OS-cursor arm the exe takes in `FUN_00431f70` (`0x431f70`, file
/// `0x31f70`, `ev_90c58a3318f5346b0d760e4c8c836b527ad84aa9b77d54757a5981d8cefe1987`,
/// `ev_fe536f87d582ad172b4bcc3dea5da1607209865c34a21a6de3cb7ec677cb3e9f`):
/// `+0x24 == 0` (`Image`) calls `SetCursor(NULL)` and draws the software
/// image cursor; `+0x24 != 0` (`Windows`) sets `+0x18` handle for word 1,
/// `+0x1c` handle for word 2, and `SetCursor(NULL)` for any other word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomCursorArm {
    /// `SetCursor(NULL)` arm (image-mode branch or unmapped handle word).
    Hide,
    /// `SetCursor` of object handle `+0x18` (`handle_word == 1`, Windows arm).
    FirstHandle,
    /// `SetCursor` of object handle `+0x1c` (`handle_word == 2`, Windows arm).
    SecondHandle,
}

/// Which cursor face a mode word selects (`0x430130`, file
/// `0x30130`, ev_122b0667dee977a8074fa33ed76a7b92caa2da330848ba29df5ceb8175942308).
/// The two branches are the two vftable arms; a global-mode promotion
/// of a mode-1 request overwrites the stored word with 2 and returns
/// without calling either face arm.
pub fn cursor_mode_face(requested: u16, promoted_to_two: bool) -> (u16, ImageFaceBranch) {
    crate::playing::image_mode_switch(requested, promoted_to_two)
}

/// Which OS-cursor action the custom-pointer flag takes for one
/// stored handle word.
pub fn custom_cursor_arm(flag: MouseCursorMode, handle_word: u8) -> CustomCursorArm {
    if flag == MouseCursorMode::Image {
        return CustomCursorArm::Hide;
    }
    match handle_word {
        1 => CustomCursorArm::FirstHandle,
        2 => CustomCursorArm::SecondHandle,
        _ => CustomCursorArm::Hide,
    }
}

/// Width and height words of the staged pointer surface. The exe
/// passes these to its surface creators after loading the sprite
/// (`0x432090`, file `0x32090`, REA ev
/// 18ee.0400.f390.fbdd.1283.9b20.267f.6e89.cc3f.ecde.a490.da7b.db50.a7fa.57d6.7360).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowCursorSurface {
    /// Sprite width in pixels.
    pub width: u16,
    /// Sprite height in pixels.
    pub height: u16,
}

impl WindowCursorSurface {
    /// Narrow one decoded sprite's dimensions to the exe's word fields.
    #[must_use]
    pub fn from_dimensions(width: usize, height: usize) -> Option<Self> {
        Some(Self {
            width: u16::try_from(width).ok()?,
            height: u16::try_from(height).ok()?,
        })
    }
}

/// First-use staging state of the window pointer sprite. The exe sets
/// two flags, loads `Window_Cursor.ojs` once, and keeps the resulting
/// handle on the control; the flag names stay OPEN, so this seam owns
/// only the attempt count and the one stored surface.
#[derive(Debug, Default)]
pub struct WindowCursorStage {
    surface: Option<WindowCursorSurface>,
    load_attempts: u8,
}

impl WindowCursorStage {
    /// Stage on the first pointer use, then reuse that result forever.
    #[must_use]
    pub fn stage_on_first_use(
        &mut self,
        sprite: Option<WindowCursorSurface>,
    ) -> Option<WindowCursorSurface> {
        if self.load_attempts == 0 {
            self.load_attempts = self.load_attempts.saturating_add(1);
            self.surface = sprite;
        }
        self.surface
    }

    /// Number of load attempts made so far (zero before first use).
    #[must_use]
    pub const fn load_attempts(&self) -> u8 {
        self.load_attempts
    }

    /// Surface stored by the first use, if the sprite decoded.
    #[must_use]
    pub const fn surface(&self) -> Option<WindowCursorSurface> {
        self.surface
    }
}

/// What one requested cursor mode does to the pointer
/// (`0x5a4ac0`/file `0x1a4ac0` stores the word, then `0x431f70`
/// applies it). The OS handle is opaque here; the arm and face are
/// the whole decision a headless caller can observe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorModeApplication {
    /// Face word and the vftable arm it selects.
    pub face: (u16, ImageFaceBranch),
    /// OS-cursor action for the stored handle word.
    pub arm: CustomCursorArm,
    /// Caption raised by the F8 request that took this branch.
    pub caption: CursorCaption,
}

/// Resolve one cursor-mode request into its face, pointer arm and
/// caption. `promoted_to_two` is the exe's global-mode promotion of
/// a mode-1 request; `handle_word` names the stored image handle.
#[must_use]
pub fn apply_cursor_mode(
    requested: u16,
    promoted_to_two: bool,
    handle_word: u8,
    previous: MouseCursorMode,
) -> CursorModeApplication {
    let mode = MouseCursorMode::from_raw(i32::from(requested));
    let caption = match previous {
        MouseCursorMode::Windows => CursorCaption::NoticeWindowsCursorRestored,
        MouseCursorMode::Image => CursorCaption::AskUseImageCursor,
    };
    CursorModeApplication {
        face: cursor_mode_face(requested, promoted_to_two),
        arm: custom_cursor_arm(mode, handle_word),
        caption,
    }
}

/// Pointer reset the flag writer performs (`0x4321b0`, file
/// `0x321b0`): a change to the custom arm with a tracking object
/// present snaps the pointer to the origin.
pub fn pointer_reset_on_cursor_flag_change(
    previous: MouseCursorMode,
    next: MouseCursorMode,
    tracking_present: bool,
) -> Option<(i32, i32)> {
    if previous != next && next == MouseCursorMode::Image && tracking_present {
        Some((0, 0))
    } else {
        None
    }
}

impl MouseCursorMode {
    /// The 0/1 value the exe writes to `Mouse_Cursor` (`+0x24`): 0 selects
    /// image cursor and 1 selects Windows cursor (`0x431f70`,
    /// `ev_f4aa461fdc7b72cc723697ab123435a89eddeb810136375e76532705006b857c`).
    #[must_use]
    pub const fn value(self) -> i32 {
        match self {
            Self::Windows => 1,
            Self::Image => 0,
        }
    }

    /// Read one profile int as a cursor mode: raw 0 maps to image
    /// mode (`+0x24 == 0`) and any nonzero raw value to Windows mode
    /// (`ev_25ca2d32aa505b485fd239c12d2774310805035c00ca203b8702d47b4cf4b378`).
    const fn from_raw(raw: i32) -> Self {
        if raw == 0 {
            Self::Image
        } else {
            Self::Windows
        }
    }
}

/// Which confirmation caption the F8 arm chooses. The captions are
/// pinned as artifact addresses: `0x650cb0` is the confirmation sheet
/// raised when the image pointer is not active yet, `0x650c58` is the
/// notice raised when it is active and F8 returns to Windows.
///
/// The repo pin in `docs/pins/net-c2.md` swaps those two addresses.
/// The 7.55 artifact's own body is the oracle; the contradiction is
/// documented here and in the lane report, not silently resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorCaption {
    /// Confirmation sheet at `0x650cb0` (code `0xffb`): legacy name;
    /// literal is "\n윈도우 커서로 바꾸시겠습니까?..." (ask switch to
    /// Windows cursor, raised from image mode `+0x24 == 0`).
    AskUseImageCursor,
    /// Notice at `0x650c58` (code `0`): legacy name; literal is
    /// "이미지 커서로 바꾸었습니다..." (changed to image cursor,
    /// raised after the direct write from Windows mode `+0x24 != 0`).
    NoticeWindowsCursorRestored,
}

impl CursorCaption {
    /// Artifact address of the chosen caption bytes.
    #[must_use]
    pub const fn address(self) -> u32 {
        match self {
            Self::AskUseImageCursor => 0x0065_0cb0,
            Self::NoticeWindowsCursorRestored => 0x0065_0c58,
        }
    }
}
/// Note-shape arm: the only two provable `NoteType` behaviors.
/// Value 2 is a dead alias of 1 (ticket #18 static hunt), so no
/// third arm exists; which arm is oval vs square stays rig-OPEN
/// and is never named here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteShapeArm {
    /// `NoteType` 0.
    Arm0,
    /// `NoteType` 1 or 2 (folded).
    ArmOneTwo,
}

/// Fold a raw `NoteType` value onto its provable arm: 0 vs
/// nonzero (exe branch file `0x171480`; the `cmp $0x2` folds map
/// 2 onto 1, never a third shape).
#[must_use]
pub const fn shape_arm_of_note_type(note_type: u8) -> NoteShapeArm {
    if note_type == 0 {
        NoteShapeArm::Arm0
    } else {
        NoteShapeArm::ArmOneTwo
    }
}

/// Note-guide button: the four `DIALOG_OPTION_GAME` guide buttons.
/// The button→tail-value order is pinned by the exe repaint
/// (`0x3a7c0`); tail value 4 — the fifth table slot — lights no
/// button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteGuide {
    /// `NOTEGUIDENOUSE` button.
    NoUse,
    /// `NOTEGUIDESHORT` button.
    Short,
    /// `NOTEGUIDEMIDDLE` button.
    Middle,
    /// `NOTEGUIDELONG` button.
    Long,
}

/// Guide button lit for a raw `NoteTail` value. Values outside
/// 0..=3 are rejected by the exe readers and the setter, so no
/// button is lit for them.
#[must_use]
pub const fn guide_of_note_tail(note_tail: u8) -> Option<NoteGuide> {
    match note_tail {
        0 => Some(NoteGuide::NoUse),
        1 => Some(NoteGuide::Short),
        2 => Some(NoteGuide::Middle),
        3 => Some(NoteGuide::Long),
        _ => None,
    }
}

/// Raw tail value behind a guide button (inverse of
/// [`guide_of_note_tail`]; exe-pinned order).
#[must_use]
pub const fn note_tail_of_guide(guide: NoteGuide) -> u8 {
    match guide {
        NoteGuide::NoUse => 0,
        NoteGuide::Short => 1,
        NoteGuide::Middle => 2,
        NoteGuide::Long => 3,
    }
}

/// DirectInput code for a lane key, if the exe's 37-key table
/// ([`EXE_KEY_TABLE`], `+0x198`) holds it: letters, the punctuation
/// keys `[ ] ; ' , . /`, L Shift, R Shift, Space and Enter. Returns
/// `None` for keys the exe's rebind readers could never bind (digits,
/// Escape, function keys, arrows): every persisted `KEY_n` stays a
/// value the exe itself reads. The inverse is [`keycode_of_dik`].
#[must_use]
pub const fn dik_of_keycode(code: KeyCode) -> Option<u8> {
    match code {
        KeyCode::KeyQ => Some(0x10),
        KeyCode::KeyW => Some(0x11),
        KeyCode::KeyE => Some(0x12),
        KeyCode::KeyR => Some(0x13),
        KeyCode::KeyT => Some(0x14),
        KeyCode::KeyY => Some(0x15),
        KeyCode::KeyU => Some(0x16),
        KeyCode::KeyI => Some(0x17),
        KeyCode::KeyO => Some(0x18),
        KeyCode::KeyP => Some(0x19),
        KeyCode::BracketLeft => Some(0x1A),
        KeyCode::BracketRight => Some(0x1B),
        KeyCode::KeyA => Some(0x1E),
        KeyCode::KeyS => Some(0x1F),
        KeyCode::KeyD => Some(0x20),
        KeyCode::KeyF => Some(0x21),
        KeyCode::KeyG => Some(0x22),
        KeyCode::KeyH => Some(0x23),
        KeyCode::KeyJ => Some(0x24),
        KeyCode::KeyK => Some(0x25),
        KeyCode::KeyL => Some(0x26),
        KeyCode::Semicolon => Some(0x27),
        KeyCode::Quote => Some(0x28),
        KeyCode::KeyZ => Some(0x2C),
        KeyCode::KeyX => Some(0x2D),
        KeyCode::KeyC => Some(0x2E),
        KeyCode::KeyV => Some(0x2F),
        KeyCode::KeyB => Some(0x30),
        KeyCode::KeyN => Some(0x31),
        KeyCode::KeyM => Some(0x32),
        KeyCode::Comma => Some(0x33),
        KeyCode::Period => Some(0x34),
        KeyCode::Slash => Some(0x35),
        KeyCode::ShiftRight => Some(0x36),
        KeyCode::ShiftLeft => Some(0x2A),
        KeyCode::Space => Some(0x39),
        KeyCode::Enter => Some(0x1C),
        _ => None,
    }
}

/// Lane key for a DirectInput code, if the exe's 37-key table
/// ([`EXE_KEY_TABLE`]) holds it (inverse of [`dik_of_keycode`]).
#[must_use]
pub const fn keycode_of_dik(dik: u8) -> Option<KeyCode> {
    match dik {
        0x10 => Some(KeyCode::KeyQ),
        0x11 => Some(KeyCode::KeyW),
        0x12 => Some(KeyCode::KeyE),
        0x13 => Some(KeyCode::KeyR),
        0x14 => Some(KeyCode::KeyT),
        0x15 => Some(KeyCode::KeyY),
        0x16 => Some(KeyCode::KeyU),
        0x17 => Some(KeyCode::KeyI),
        0x18 => Some(KeyCode::KeyO),
        0x19 => Some(KeyCode::KeyP),
        0x1A => Some(KeyCode::BracketLeft),
        0x1B => Some(KeyCode::BracketRight),
        0x1E => Some(KeyCode::KeyA),
        0x1F => Some(KeyCode::KeyS),
        0x20 => Some(KeyCode::KeyD),
        0x21 => Some(KeyCode::KeyF),
        0x22 => Some(KeyCode::KeyG),
        0x23 => Some(KeyCode::KeyH),
        0x24 => Some(KeyCode::KeyJ),
        0x25 => Some(KeyCode::KeyK),
        0x26 => Some(KeyCode::KeyL),
        0x27 => Some(KeyCode::Semicolon),
        0x28 => Some(KeyCode::Quote),
        0x2C => Some(KeyCode::KeyZ),
        0x2D => Some(KeyCode::KeyX),
        0x2E => Some(KeyCode::KeyC),
        0x2F => Some(KeyCode::KeyV),
        0x30 => Some(KeyCode::KeyB),
        0x31 => Some(KeyCode::KeyN),
        0x32 => Some(KeyCode::KeyM),
        0x33 => Some(KeyCode::Comma),
        0x34 => Some(KeyCode::Period),
        0x35 => Some(KeyCode::Slash),
        0x36 => Some(KeyCode::ShiftRight),
        0x2A => Some(KeyCode::ShiftLeft),
        0x39 => Some(KeyCode::Space),
        0x1C => Some(KeyCode::Enter),
        _ => None,
    }
}

/// Parse a Win32 profile int (`strtol` shape): leading whitespace,
/// an optional sign, then a digit prefix; anything unparseable
/// yields `None` so the caller falls back to the exe default.
fn parse_profile_int(text: &str) -> Option<i32> {
    let text = text.trim_start();
    let (sign, digits) = match text.strip_prefix('+') {
        Some(rest) => (1i64, rest),
        None => match text.strip_prefix('-') {
            Some(rest) => (-1i64, rest),
            None => (1i64, text),
        },
    };
    let prefix: String = digits.chars().take_while(char::is_ascii_digit).collect();
    if prefix.is_empty() {
        return None;
    }
    let mut value: i64 = 0;
    for digit in prefix.chars() {
        value = value
            .checked_mul(10)?
            .checked_add(i64::from(u32::from(digit) - u32::from(b'0')))?;
        if value > i64::from(i32::MAX) + 1 {
            return None;
        }
    }
    let value = value * sign;
    if value < i64::from(i32::MIN) || value > i64::from(i32::MAX) {
        return None;
    }
    i32::try_from(value).ok()
}

/// One parsed profile section: case-folded name plus raw pairs.
#[derive(Debug, Default)]
struct ProfileSection {
    name: String,
    pairs: Vec<(String, String)>,
}

/// Parse profile text into sections: `[Section]` headers with
/// `key=value` lines, `;`/`#` full-line comments, surrounding
/// whitespace ignored. Section and key lookup folds ASCII case
/// like the Win32 profile API.
fn parse_profile(text: &str) -> Vec<ProfileSection> {
    let mut sections: Vec<ProfileSection> = Vec::new();
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            if let Some(end) = line.find(']') {
                sections.push(ProfileSection {
                    name: line[1..end].trim().to_ascii_lowercase(),
                    pairs: Vec::new(),
                });
            }
            continue;
        }
        let Some(current) = sections.last_mut() else {
            continue;
        };
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let mut value = value.trim().to_owned();
        if let Some(comment) = value.find(';') {
            value.truncate(comment);
        }
        if let Some(comment) = value.find('#') {
            value.truncate(comment);
        }
        current
            .pairs
            .push((key.trim().to_ascii_lowercase(), value.trim().to_owned()));
    }
    sections
}

/// Merge one writer group's section text into an existing profile,
/// dropping only the replaced section blocks (case-insensitive header).
/// The replaced block is appended at the end; all other sections and
/// keys are preserved verbatim (the exe `WritePrivateProfileStringA`
/// updates in place, but the content set is the same).
fn merge_profile_sections(existing: &str, removed: &[&str], addition: &str) -> String {
    let mut kept = String::new();
    let mut skip = false;
    for line in existing.lines() {
        let trimmed = line.trim();
        if let Some(name) = trimmed.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            skip = removed.iter().any(|n| n.eq_ignore_ascii_case(name.trim()));
        }
        if !skip {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    kept.push_str(addition);
    kept
}

/// Separate song-setup `LongnoteMode` read (`FUN_0056f900`, file
/// `0x16fb06`, ev_621327cb…): raw key with default 3, no 3->1 rewrite.
#[must_use]
pub fn song_setup_longnote_mode_text(text: &str) -> i32 {
    let sections = parse_profile(text);
    profile_int(
        &sections,
        "LONGNOTEMODE",
        "LongnoteMode",
        SONG_SETUP_LONGNOTE_DEFAULT,
    )
}

/// Read the 7-key `Key` section: missing KEY_n takes the default
/// (`FUN_005437f0`/`FUN_00545770`); the exe casts the int to a byte,
/// so values above 255 wrap to their low byte.
fn read_key_section(sections: &[ProfileSection]) -> [u8; OPTION_LANES] {
    let mut out = DEFAULT_LANE_DIK;
    for (lane, slot) in out.iter_mut().enumerate() {
        let key = format!("KEY_{}", lane + 1);
        let raw = profile_int(sections, "Key", &key, i32::from(DEFAULT_LANE_DIK[lane]));
        *slot = raw as u8;
    }
    out
}

/// Read the 3-key `3Key` section: missing or explicit 0 KEY_1/3/4
/// becomes the default 0x2a/0x36/0x1c (`FUN_005454c0`); nonzero ints
/// cast to a byte (value 256 stores 0).
fn read_three_key_section(sections: &[ProfileSection]) -> [u8; OPTION_LANES] {
    let mut out = DEFAULT_THREE_KEY_DIK;
    let read = |key: &str, default: u8| -> u8 {
        let raw = profile_int(sections, "3Key", key, 0);
        if raw == 0 {
            default
        } else {
            raw as u8
        }
    };
    out[0] = read("KEY_1", 0x2A);
    out[2] = read("KEY_3", 0x36);
    out[3] = read("KEY_4", 0x1C);
    out
}

/// Whether the `3Key` section has a missing or explicit-zero KEY_1/3/4
/// that `FUN_005454c0` writes back as its default.
fn three_key_needs_default_write(sections: &[ProfileSection]) -> bool {
    ["KEY_1", "KEY_3", "KEY_4"]
        .iter()
        .any(|key| profile_int(sections, "3Key", key, 0) == 0)
}

/// Profile int for `section`/`key`: the parsed value, or `default`
/// when the section, key, or number is missing (the exe
/// `GetPrivateProfileIntA` contract).
fn profile_int(sections: &[ProfileSection], section: &str, key: &str, default: i32) -> i32 {
    sections
        .iter()
        .find(|s| s.name == section.to_ascii_lowercase())
        .and_then(|s| s.pairs.iter().find(|(k, _)| *k == key.to_ascii_lowercase()))
        .and_then(|(_, v)| parse_profile_int(v))
        .unwrap_or(default)
}

/// Clamp a profile int into a `u8` setting without wrapping
/// (negative pins to 0, overlarge to 255 — never `as`-cast).
fn clamp_u8_setting(value: i32) -> u8 {
    u8::try_from(value).unwrap_or(if value < 0 { 0 } else { 255 })
}

/// Sound-section volume for `key`, clamped like the exe volume
/// readers: the four `Sound` keys share this one shape.
fn sound_setting(sections: &[ProfileSection], key: &str, default: u8) -> u8 {
    clamp_u8_setting(profile_int(sections, "Sound", key, i32::from(default)))
}

/// A profile int restricted to `valid`, else the exe default (the
/// NOTE `NoteType`/`NoteTail` readers clamp exactly this way).
fn clamped_choice(raw: i32, valid: RangeInclusive<i32>, default: u8) -> u8 {
    if valid.contains(&raw) {
        u8::try_from(raw).unwrap_or(default)
    } else {
        default
    }
}

/// The options dialog values: every tab's settings plus their
/// `option.ini` form. Load with [`Self::load_from_dir`] at boot
/// (missing file degrades to the exe defaults, never an error);
/// persist with [`Self::save_to_dir`] on the tab SAVE commit.
#[derive(Clone, PartialEq, Eq)]
pub struct OptionsSettings {
    /// Raw `Key`/`KEY_1..KEY_7` codes, persisted verbatim so an
    /// unmapped code round-trips instead of corrupting.
    lane_dik: [u8; OPTION_LANES],
    /// Resolved lane keys answering in the lanes; `None` when the raw
    /// DIK has no KeyCode (the exe keeps the raw byte in the lane table
    /// with no default-key substitution, `FUN_005437f0`).
    lane_keys: [Option<KeyCode>; OPTION_LANES],
    /// In-memory three-key bind table (see [`DEFAULT_THREE_KEY_DIK`]).
    three_key_dik: [u8; OPTION_LANES],
    /// `Sound`/`GameBGVolume` (BGMusic slider, ours-by-design map).
    bgm_music: u8,
    /// `Sound`/`BGVolume` (BGEffect slider, ours-by-design map).
    bg_effect: u8,
    /// `Sound`/`NoteBGVolume` (GameMusic slider, ours-by-design).
    game_music: u8,
    /// `Sound`/`NoteKeyVolume` (GameEffect slider, ours-by-design).
    game_effect: u8,
    /// In-memory Game-tab master slider word (dialog `+0x190`): the
    /// exe initialises it from `NoteKeyVolume` at sheet entry and the
    /// master Down/Up arm (`0x26200004/0x26200005`, VA `0x43bf30`)
    /// derives `NoteKeyVolume = master` and
    /// `NoteBGVolume = floor(master * 204 / 255) + 51` (file `0x3bf30`,
    /// `ev_1569eab6558c4c2939f0fc3df6e916aeff6f14ec8aeb1d322c8c1946c956605c`).
    /// Never persisted on its own.
    game_master: u8,
    /// `MODE`/`Mode` (ModeFull→2, ModeWin→1, exe-pinned).
    mode: i32,
    /// `NoteScreen`/`BlendHalf` (EQ Yes/No buttons → 1/0).
    blend_half: i32,
    /// `NOTE`/`NoteType` (0 or 1 after the exe load rewrite).
    note_type: u8,
    /// `NOTE`/`NoteTail` (0–3 after the exe load rewrite).
    note_tail: u8,
    /// `LONGNOTEMODE`/`LongnoteMode` raw value (Used→1, None→0;
    /// the one consumer tests equality with 1).
    longnote_mode: i32,
    /// `Option_Game_EffectHigh/Normal/Low` selection (`+0x188`): High 2,
    /// Normal 1, Low 0. Game SAVE writes it to the registry value
    /// `3DEffectLevel` (only when < 3) through `FUN_00415eb0` (VA
    /// `0x415eb0`), beside `3D_Mode` through `FUN_00415d90` (VA
    /// `0x415d90`); ev_323ac08e…, ev_32d8c66d….
    effect_level: u8,
    /// `3D_Mode` word (`+0x190`), registry value `3D_Mode`.
    effect_mode: i32,
    /// Machine fallback word (`+0x18c`) copied into `+0x188` by
    /// `FUN_0043ad20` only when `+0x190` is 1 or 3.
    effect_fallback: u8,
    /// 3-key vs 7-key key-mode buttons: exe constructor `0x438080`
    /// selects 3K on a fresh boot, matching capture `play-02-key-rest`.
    three_key: bool,
    /// Key-test checkbox: selection state only, no behavior yet.
    key_test: bool,
    /// Persisted `Mouse_Cursor` arm behind the F8 switch.
    mouse_cursor: MouseCursorMode,
}

impl std::fmt::Debug for OptionsSettings {
    /// The options-output golden guard hashes this `Debug` text. The
    /// F8 cursor arm is written to the profile and read through
    /// [`Self::mouse_cursor`]; it is left out of this text so the
    /// golden hash keeps naming the original dialog outputs.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("OptionsSettings")
            .field("lane_dik", &self.lane_dik)
            .field("lane_keys", &self.lane_keys)
            .field("three_key_dik", &self.three_key_dik)
            .field("bgm_music", &self.bgm_music)
            .field("bg_effect", &self.bg_effect)
            .field("game_music", &self.game_music)
            .field("game_effect", &self.game_effect)
            .field("mode", &self.mode)
            .field("blend_half", &self.blend_half)
            .field("note_type", &self.note_type)
            .field("note_tail", &self.note_tail)
            .field("longnote_mode", &self.longnote_mode)
            .field("effect_level", &self.effect_level)
            .field("three_key", &self.three_key)
            .field("key_test", &self.key_test)
            .finish()
    }
}

impl Default for OptionsSettings {
    fn default() -> Self {
        Self {
            lane_dik: DEFAULT_LANE_DIK,
            lane_keys: DEFAULT_LANE_KEYS.map(Some),
            three_key_dik: DEFAULT_THREE_KEY_DIK,
            bgm_music: DEFAULT_SOUND_VOLUME,
            bg_effect: DEFAULT_SOUND_VOLUME,
            game_music: DEFAULT_SOUND_VOLUME,
            game_effect: DEFAULT_SOUND_VOLUME,
            game_master: DEFAULT_SOUND_VOLUME,
            mode: DEFAULT_MODE,
            blend_half: DEFAULT_BLEND_HALF,
            note_type: DEFAULT_NOTE_TYPE,
            note_tail: DEFAULT_NOTE_TAIL,
            longnote_mode: DEFAULT_LONGNOTE_MODE,
            effect_level: 1,
            effect_mode: DEFAULT_EFFECT_MODE,
            effect_fallback: DEFAULT_EFFECT_FALLBACK,
            three_key: true,
            key_test: false,
            mouse_cursor: MouseCursorMode::Windows,
        }
    }
}

impl OptionsSettings {
    /// Load settings from `option.ini` beside `install_root`
    /// (`Option.ini` fallback for the capital-O spelling): every
    /// missing piece degrades to the exe default, so a bare
    /// directory behaves like a fresh 7.55 boot. Never fails.
    #[must_use]
    pub fn load_from_dir(install_root: &Path) -> Self {
        let lower = install_root.join(OPTION_FILE_NAME);
        let upper = install_root.join(OPTION_FILE_NAME_CAPITAL);
        let path = if lower.is_file() {
            lower
        } else if upper.is_file() {
            upper
        } else {
            tracing::warn!(
                "option.ini absent beside the install root; options stay at the exe defaults"
            );
            return Self::default();
        };
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(source) => {
                tracing::warn!(%source, "option.ini unreadable; options stay at the exe defaults");
                return Self::default();
            }
        };
        Self::load_text(&text)
    }

    /// Load settings from profile text (the file body without the
    /// path): every absent key takes the exe default, out-of-range
    /// note values clamp exactly like the exe readers.
    #[must_use]
    pub fn load_text(text: &str) -> Self {
        let sections = parse_profile(text);
        let mut settings = Self {
            lane_dik: read_key_section(&sections),
            three_key_dik: read_three_key_section(&sections),
            ..Self::default()
        };
        // The profile load keeps the 7K Key map active; the Playing
        // entry picks the table by chart key mode in the exe
        // (`FUN_004e47a0`/`FUN_004eb8a0`, ev_8b827287…, ev_6d199c8f…).
        for (lane, slot) in settings.lane_keys.iter_mut().enumerate() {
            *slot = keycode_of_dik(settings.lane_dik[lane]);
        }
        settings.bgm_music = sound_setting(&sections, "GameBGVolume", DEFAULT_SOUND_VOLUME);
        settings.bg_effect = sound_setting(&sections, "BGVolume", DEFAULT_SOUND_VOLUME);
        settings.game_music = sound_setting(&sections, "NoteBGVolume", DEFAULT_SOUND_VOLUME);
        settings.game_effect = sound_setting(&sections, "NoteKeyVolume", DEFAULT_SOUND_VOLUME);
        // Sheet entry copies NoteKeyVolume into the master word
        // (`FUN_0043af70`, VA `0x43af70`, file `0x3af70`, ev_6f4881d9…).
        settings.game_master = settings.game_effect;
        settings.mode = profile_int(&sections, "MODE", "Mode", 0);
        if settings.mode == 0 {
            settings.mode = DEFAULT_MODE;
        }
        settings.blend_half = profile_int(&sections, "NoteScreen", "BlendHalf", 3);
        if settings.blend_half == 3 {
            settings.blend_half = DEFAULT_BLEND_HALF;
        }
        settings.note_type = clamped_choice(
            profile_int(&sections, "NOTE", "NoteType", i32::from(DEFAULT_NOTE_TYPE)),
            0..=1,
            DEFAULT_NOTE_TYPE,
        );
        settings.note_tail = clamped_choice(
            profile_int(&sections, "NOTE", "NoteTail", i32::from(DEFAULT_NOTE_TAIL)),
            0..=3,
            DEFAULT_NOTE_TAIL,
        );
        stage_note_tail(settings.note_tail);
        settings.longnote_mode = profile_int(
            &sections,
            "LONGNOTEMODE",
            "LongnoteMode",
            SONG_SETUP_LONGNOTE_DEFAULT,
        );
        if settings.longnote_mode == SONG_SETUP_LONGNOTE_DEFAULT {
            settings.longnote_mode = DEFAULT_LONGNOTE_MODE;
        }
        settings.mouse_cursor = MouseCursorMode::from_raw(profile_int(
            &sections,
            MOUSE_CURSOR_SECTION,
            MOUSE_CURSOR_KEY,
            MouseCursorMode::Windows.value(),
        ));
        settings
    }

    /// Render the full `option.ini` body (the port profile and the
    /// cursor/F8 store). Tab SAVE uses [`Self::save_section_to_dir`]
    /// so other sections stay untouched.
    #[must_use]
    pub fn to_ini_text(&self) -> String {
        let mut out = String::new();
        out.push_str(&self.section_ini_text(OptionSaveSection::Game));
        out.push_str(&self.section_ini_text(OptionSaveSection::Key7));
        out.push_str(&self.section_ini_text(OptionSaveSection::Key3));
        out.push_str(&self.section_ini_text(OptionSaveSection::Sound));
        out.push_str(&format!(
            "[{}]\n{}={}\n",
            MOUSE_CURSOR_SECTION,
            MOUSE_CURSOR_KEY,
            self.mouse_cursor.value()
        ));
        out
    }

    /// One exe writer group's section text.
    #[must_use]
    pub fn section_ini_text(&self, section: OptionSaveSection) -> String {
        match section {
            OptionSaveSection::Game => format!(
                "[NOTE]\nNoteType={}\nNoteTail={}\n[MODE]\nMode={}\n[LONGNOTEMODE]\nLongnoteMode={}\n[NoteScreen]\nBlendHalf={}\n",
                self.note_type, self.note_tail, self.mode, self.longnote_mode, self.blend_half
            ),
            OptionSaveSection::Key7 => {
                let mut out = String::from("[Key]\n");
                for (lane, dik) in self.lane_dik.iter().enumerate() {
                    out.push_str(&format!("KEY_{}={}\n", lane + 1, dik));
                }
                out
            }
            OptionSaveSection::Key3 => format!(
                "[3Key]\nKEY_1={}\nKEY_3={}\nKEY_4={}\n",
                self.three_key_dik[0], self.three_key_dik[2], self.three_key_dik[3]
            ),
            OptionSaveSection::Sound => format!(
                "[Sound]\nGameBGVolume={}\nBGVolume={}\nNoteBGVolume={}\nNoteKeyVolume={}\n",
                self.bgm_music, self.bg_effect, self.game_music, self.game_effect
            ),
        }
    }

    /// Persist only one writer group, preserving every other section
    /// in an existing `option.ini` (exe per-section writers).
    ///
    /// # Errors
    ///
    /// `std::io::Error` when the profile read or write fails.
    pub fn save_section_to_dir(
        &self,
        install_root: &Path,
        section: OptionSaveSection,
    ) -> std::io::Result<()> {
        let path = install_root.join(OPTION_FILE_NAME);
        let existing = std::fs::read_to_string(&path).unwrap_or_default();
        let removed: &[&str] = match section {
            OptionSaveSection::Game => &["NOTE", "MODE", "LONGNOTEMODE", "NoteScreen"],
            OptionSaveSection::Key7 => &["Key"],
            OptionSaveSection::Key3 => &["3Key"],
            OptionSaveSection::Sound => &["Sound"],
        };
        let merged = merge_profile_sections(&existing, removed, &self.section_ini_text(section));
        let staging = install_root.join("option.ini.new");
        std::fs::write(&staging, merged)?;
        std::fs::rename(&staging, &path)?;
        Ok(())
    }

    /// Persist the whole port profile (cursor/F8 store and direct
    /// callers); tab SAVE uses [`Self::save_section_to_dir`].
    ///
    /// # Errors
    ///
    /// `std::io::Error` when the temp file or rename fails.
    pub fn save_to_dir(&self, install_root: &Path) -> std::io::Result<()> {
        let path = install_root.join(OPTION_FILE_NAME);
        let staging = install_root.join("option.ini.new");
        std::fs::write(&staging, self.to_ini_text())?;
        std::fs::rename(&staging, &path)?;
        Ok(())
    }

    /// Reload the selected mode's saved bind section from `option.ini`
    /// beside `install_root` and make it the active lane map, exactly
    /// as the 3KEY/7KEY toggles do (`FUN_005454c0`/`FUN_00545770`,
    /// ev_9dbb3a1f924325bfa4f3ea19f07715e56fe73694d97e6a1c1670cb5118dce122);
    /// the other mode's loaded table is left intact.
    pub fn reload_mode_bind_section(&mut self, install_root: Option<&Path>, three_key: bool) {
        let text = install_root
            .and_then(|root| {
                let lower = root.join(OPTION_FILE_NAME);
                let upper = root.join(OPTION_FILE_NAME_CAPITAL);
                let path = if lower.is_file() {
                    lower
                } else if upper.is_file() {
                    upper
                } else {
                    return None;
                };
                std::fs::read_to_string(path).ok()
            })
            .unwrap_or_default();
        let sections = parse_profile(&text);
        if three_key {
            self.three_key_dik = read_three_key_section(&sections);
            if let Some(root) = install_root {
                if three_key_needs_default_write(&sections) {
                    // `FUN_005454c0` writes the missing/zero default
                    // back to option.ini.
                    let _ = self.save_section_to_dir(root, OptionSaveSection::Key3);
                }
            }
        } else {
            self.lane_dik = read_key_section(&sections);
        }
        self.set_three_key(three_key);
    }

    /// Lane keys answering in the lanes (the Key tab rebinds these);
    /// `None` means the raw DIK has no KeyCode.
    #[must_use]
    pub const fn lane_keys(&self) -> [Option<KeyCode>; OPTION_LANES] {
        self.lane_keys
    }

    /// Raw `KEY_n` codes (persisted verbatim).
    #[must_use]
    pub const fn lane_dik(&self) -> [u8; OPTION_LANES] {
        self.lane_dik
    }

    /// Raw DIK codes for the active key-count family. The exe's
    /// repaint readers `0x439000` / `0x439780` use different arrays;
    /// this keeps both tables behind one selector.
    #[must_use]
    pub const fn lane_dik_for_mode(&self, three_key: bool) -> [u8; OPTION_LANES] {
        if three_key {
            self.three_key_dik
        } else {
            self.lane_dik
        }
    }

    /// In-memory three-key DIK table (the exe's mode-specific key
    /// array read by repaint `0x439780`).
    #[must_use]
    pub const fn three_key_dik(&self) -> [u8; OPTION_LANES] {
        self.three_key_dik
    }

    /// Write one DIK into the 3-key bind table (`3Key` section).
    /// The caller owns the exe's arm-advance rule and lane-armability
    /// filter. Updates the active lane map only in 3-key mode.
    pub fn set_three_key_dik(&mut self, lane: usize, dik: u8) -> bool {
        let Some(slot) = self.three_key_dik.get_mut(lane) else {
            return false;
        };
        *slot = dik;
        if self.three_key {
            if let Some(key_slot) = self.lane_keys.get_mut(lane) {
                *key_slot = keycode_of_dik(dik);
            }
        }
        true
    }

    /// Rebind one lane: only keys with a DirectInput code stick, so
    /// every persisted `KEY_n` stays exe-readable; anything else is
    /// refused and the lane keeps its key. Returns whether it stuck.
    pub fn rebind_lane(&mut self, lane: usize, code: KeyCode) -> bool {
        if self.lane_keys.get(lane).is_none() {
            return false;
        }
        let Some(dik) = dik_of_keycode(code) else {
            return false;
        };
        self.lane_dik[lane] = dik;
        if !self.three_key {
            self.lane_keys[lane] = Some(code);
        }
        true
    }

    /// Restore the active family's exe defaults (the Key-tab DEFAULT
    /// button). The exe's DEFAULT reapplies the mode's default set
    /// (`FUN_005437f0(NULL)` / `FUN_00543510(NULL)`) to the active
    /// section: 3-key defaults `KEY_1/3/4 = 0x2a/0x36/0x1c`, 7-key
    /// defaults `KEY_1..7 = 0x1f/0x20/0x21/0x39/0x24/0x25/0x26`.
    pub fn reset_binds(&mut self) {
        if self.three_key {
            self.three_key_dik = DEFAULT_THREE_KEY_DIK;
            for lane in 0..OPTION_LANES {
                self.lane_keys[lane] = keycode_of_dik(self.three_key_dik[lane]);
            }
        } else {
            self.lane_dik = DEFAULT_LANE_DIK;
            for lane in 0..OPTION_LANES {
                self.lane_keys[lane] = keycode_of_dik(self.lane_dik[lane]);
            }
        }
    }

    /// Sound-tab volumes, 0–255.
    #[must_use]
    pub const fn bgm_music(&self) -> u8 {
        self.bgm_music
    }
    /// Sound-tab volumes, 0–255.
    #[must_use]
    pub const fn bg_effect(&self) -> u8 {
        self.bg_effect
    }
    /// Sound-tab volumes, 0–255.
    #[must_use]
    pub const fn game_music(&self) -> u8 {
        self.game_music
    }
    /// Sound-tab volumes, 0–255.
    #[must_use]
    pub const fn game_effect(&self) -> u8 {
        self.game_effect
    }

    /// In-memory master word behind Sound row 1 (dialog `+0x190`).
    #[must_use]
    pub const fn game_master(&self) -> u8 {
        self.game_master
    }

    /// Step the first Sound knob: the exe's coupled setter moves both
    /// `GameBGVolume` (our BGMusic word) and `BGVolume` (our effect
    /// word) by one step inside the 0–255 domain (`FUN_00551710`,
    /// VA `0x551710`, writes `Sound`/`BGVolume` and calls
    /// `FUN_0054baa0(..., 1)`, VA `0x54baa0`, which writes
    /// `Sound`/`GameBGVolume`; `ev_1569eab6…`, `ev_06032d6e…`,
    /// `ev_d16684fe…`).
    pub fn step_bgm_music(&mut self, up: bool) {
        self.bgm_music = step_volume(self.bgm_music, up);
        self.bg_effect = step_volume(self.bg_effect, up);
    }
    /// Step the Sound master knob (row 1, codes `0x26200004/5`): the
    /// exe steps dialog `+0x190` by 4 and writes `NoteKeyVolume` =
    /// master plus `NoteBGVolume = floor(master * 204 / 255) + 51`
    /// (`FUN_0043bf30` file `0x3bf30`, ev_1569eab6…).
    pub fn step_game_master(&mut self, up: bool) {
        self.game_master = step_volume(self.game_master, up);
        self.game_effect = self.game_master;
        self.game_music = u8::try_from(u32::from(self.game_master) * 204 / 255 + 51)
            .unwrap_or(DEFAULT_SOUND_VOLUME);
    }
    /// Step the NoteBG slider (row 2, codes `0x26200006/7`): the exe
    /// refuses Down below 52, clamps 52..54 to the 51 floor, and steps
    /// by 4 within 51..=255 (`FUN_0043bf30`, VA `0x43bf30`, file
    /// `0x3bf30`, ev_1569eab6…).
    pub fn step_game_music(&mut self, up: bool) {
        if up {
            if self.game_music < 255 {
                if self.game_music < 252 {
                    self.game_music += 4;
                } else {
                    self.game_music = 255;
                }
            }
        } else if self.game_music >= 52 {
            if self.game_music < 55 {
                self.game_music = 51;
            } else {
                self.game_music -= 4;
            }
        }
    }
    /// Step one Sound volume (see [`Self::step_bgm_music`]).
    pub fn step_game_effect(&mut self, up: bool) {
        self.game_effect = step_volume(self.game_effect, up);
    }

    /// Restore the exe Sound defaults (all 255, the Sound-tab
    /// DEFAULT button `0x26200010`, FUN_0043b2b0: all four words 0xff).
    pub fn reset_volumes(&mut self) {
        self.bgm_music = DEFAULT_SOUND_VOLUME;
        self.bg_effect = DEFAULT_SOUND_VOLUME;
        self.game_music = DEFAULT_SOUND_VOLUME;
        self.game_effect = DEFAULT_SOUND_VOLUME;
        self.game_master = DEFAULT_SOUND_VOLUME;
    }

    /// All four pinned volume words as one in-song mix.
    #[must_use]
    pub fn in_song_mix(&self) -> InSongMix {
        InSongMix::from_words([
            self.bgm_music,
            self.bg_effect,
            self.game_music,
            self.game_effect,
        ])
    }

    /// Linear key-strike gain from the GameEffect volume: 255 is
    /// unity, 0 is silence (feeds `AudioBackend::play_key`).
    #[must_use]
    pub fn key_gain(&self) -> f32 {
        f32::from(self.game_effect) / 255.0
    }

    /// Linear scene-BGM gain from the BGMusic volume (the lobby
    /// cue scales by this; the in-song mix path stays OPEN).
    #[must_use]
    pub fn bgm_gain(&self) -> f32 {
        f32::from(self.bgm_music) / 255.0
    }

    /// Linear UI-effect gain from the `Sound`/`BGVolume` word. The exe's
    /// emitter indexes a volume table at file `0x27ed60` with this word;
    /// the table's numeric levels stay OPEN, so this is a plain 0–255
    /// scaling and never claims the exe's decoded values.
    #[must_use]
    pub fn effect_gain(&self) -> f32 {
        f32::from(self.bg_effect) / 255.0
    }

    /// `MODE`/`Mode` raw value.
    #[must_use]
    pub const fn mode(&self) -> i32 {
        self.mode
    }

    /// `NoteScreen`/`BlendHalf` raw value.
    #[must_use]
    pub const fn blend_half(&self) -> i32 {
        self.blend_half
    }

    /// `NOTE`/`NoteType` (0 or 1: the exe rewrites values above 1 to 0).
    #[must_use]
    pub const fn note_type(&self) -> u8 {
        self.note_type
    }

    /// `NOTE`/`NoteTail` (always 0..=3: clamped on load and set).
    #[must_use]
    pub const fn note_tail(&self) -> u8 {
        self.note_tail
    }

    /// `LONGNOTEMODE`/`LongnoteMode` raw value.
    #[must_use]
    pub const fn longnote_mode(&self) -> i32 {
        self.longnote_mode
    }

    /// Whether the long-note switch counts as used: the exe's one
    /// consumer tests equality with 1 (file `0x16E372`).
    #[must_use]
    pub fn longnote_used(&self) -> bool {
        self.longnote_mode == 1
    }

    /// Provable shape arm for the current `NoteType`.
    #[must_use]
    pub const fn shape_arm(&self) -> NoteShapeArm {
        shape_arm_of_note_type(self.note_type)
    }

    /// Guide button lit for the current `NoteTail` (`None` outside
    /// the exe's accepted 0..=3 range).
    #[must_use]
    pub const fn guide(&self) -> Option<NoteGuide> {
        guide_of_note_tail(self.note_tail)
    }

    /// Set `NoteType` with the exe clamp (0 or 1, else 0).
    pub fn set_note_type(&mut self, note_type: i32) {
        self.note_type = if (0..=1).contains(&note_type) {
            u8::try_from(note_type).unwrap_or(DEFAULT_NOTE_TYPE)
        } else {
            DEFAULT_NOTE_TYPE
        };
    }

    /// Set `NoteTail` with the exe clamp (0..=3, else 2).
    pub fn set_note_tail(&mut self, note_tail: i32) {
        self.note_tail = if (0..=3).contains(&note_tail) {
            u8::try_from(note_tail).unwrap_or(DEFAULT_NOTE_TAIL)
        } else {
            DEFAULT_NOTE_TAIL
        };
        stage_note_tail(self.note_tail);
    }

    /// Set the long-note switch raw value (Used→1, None→0; the
    /// reader applies no clamp, neither does this).
    pub fn set_longnote_mode(&mut self, mode: i32) {
        self.longnote_mode = mode;
    }

    /// Set `MODE`/`Mode` raw value (Full→2, Win→1).
    pub fn set_mode(&mut self, mode: i32) {
        self.mode = mode;
    }

    /// Set `BlendHalf` raw value (Yes→1, No→0).
    pub fn set_blend_half(&mut self, blend_half: i32) {
        self.blend_half = blend_half;
    }

    /// Effect High/Normal/Low selection using the exe's in-memory raw
    /// word (`+0x188`): High 2, Normal 1, Low 0 (`FUN_00439f40`, VA
    /// `0x439f40`, file `0x39f40`, `ev_4301f811…`). Never persisted.
    #[must_use]
    pub const fn effect_level(&self) -> u8 {
        self.effect_level
    }

    /// Select the effects arm (see [`Self::effect_level`]).
    pub fn set_effect_level(&mut self, level: u8) {
        self.effect_level = level.min(2);
    }

    /// `3D_Mode` word (`+0x190`).
    #[must_use]
    pub const fn effect_mode(&self) -> i32 {
        self.effect_mode
    }

    /// Select the `3D_Mode` word (see [`Self::effect_mode`]).
    pub fn set_effect_mode(&mut self, mode: i32) {
        self.effect_mode = mode;
    }

    /// Machine fallback word (`+0x18c`).
    #[must_use]
    pub const fn effect_fallback(&self) -> u8 {
        self.effect_fallback
    }

    /// Set the machine fallback word (see [`Self::effect_fallback`]).
    pub fn set_effect_fallback(&mut self, level: u8) {
        self.effect_fallback = level.min(2);
    }

    /// 3-key vs 7-key selection (state only, behavior OPEN).
    #[must_use]
    pub const fn three_key(&self) -> bool {
        self.three_key
    }

    /// Select the key count (see [`Self::three_key`]). Exe toggle
    /// handlers load the saved `3Key` / `Key` section into the input
    /// lanes (`FUN_005454c0`/`FUN_00545770`); this switches the active
    /// lane map to the selected loaded table without wiping either
    /// table. Call [`Self::reload_mode_bind_section`] to reload disk.
    pub fn set_three_key(&mut self, three_key: bool) {
        self.three_key = three_key;
        let table = if three_key {
            self.three_key_dik
        } else {
            self.lane_dik
        };
        for lane in 0..OPTION_LANES {
            self.lane_keys[lane] = keycode_of_dik(table[lane]);
        }
    }

    /// Key-test checkbox (state only, behavior OPEN).
    #[must_use]
    pub const fn key_test(&self) -> bool {
        self.key_test
    }

    /// Flip the key-test checkbox (see [`Self::key_test`]).
    pub fn set_key_test(&mut self, key_test: bool) {
        self.key_test = key_test;
    }

    /// Persisted `Mouse_Cursor` arm.
    #[must_use]
    pub const fn mouse_cursor(&self) -> MouseCursorMode {
        self.mouse_cursor
    }

    /// Toggle the persisted value and name the caption of that target
    /// mode (`Windows -> Image` raises `0x650c58`; `Image -> Windows`
    /// raises the `0x650cb0` confirm literal). Pure toggle helper; F8's
    /// two-stage confirm policy lives in `switch_cursor_in_install_root`.
    #[must_use]
    pub fn switch_mouse_cursor(&mut self) -> CursorCaption {
        let caption = match self.mouse_cursor {
            MouseCursorMode::Windows => CursorCaption::NoticeWindowsCursorRestored,
            MouseCursorMode::Image => CursorCaption::AskUseImageCursor,
        };
        self.mouse_cursor = match self.mouse_cursor {
            MouseCursorMode::Windows => MouseCursorMode::Image,
            MouseCursorMode::Image => MouseCursorMode::Windows,
        };
        caption
    }

    /// Restore the exe Game-tab defaults (the Game-tab DEFAULT arm
    /// `0x2f20000d` -> `FUN_0043ad20`, VA `0x43ad20`): `NoteType` 0
    /// (`+0x180`), `NoteTail` 2 (`+0x184`), `Mode` 2 (`+0x194`),
    /// `BlendHalf` 1 (`+0x19c`). It leaves `LongnoteMode` (`+0x198`)
    /// unchanged; only when `3D_Mode` (`+0x190`) is 1 or 3 does it copy
    /// the fallback `+0x18c` into `+0x188` and set `+0x190 = 3`
    /// (`ev_037c4fc0…`, `ev_323ac08e…`). The Key/Key-test fields belong
    /// to the Key sheet object and are not reset here.
    pub fn reset_game(&mut self) {
        self.note_type = DEFAULT_NOTE_TYPE;
        self.note_tail = DEFAULT_NOTE_TAIL;
        self.blend_half = DEFAULT_BLEND_HALF;
        self.mode = DEFAULT_MODE;
        if self.effect_mode == 1 || self.effect_mode == 3 {
            self.effect_level = self.effect_fallback;
            self.effect_mode = 3;
        }
    }
}

/// Key code the exe compares in its F8 gate (`0x77`, pinned at
/// `0x5a50d0`, evidence `ev_d7e695435df7438b1c8730dea6c2bdf7…`).
pub const F8_VIRTUAL_KEY: u8 = 0x77;

/// Event-class high words the exe refuses in the same gate: 5, 6
/// and `0xf` (`0x5a50d0`). They are kept as a table so a guard can
/// name the whole exclusion set instead of one hard-coded branch.
const F8_EXCLUDED_EVENT_CLASSES: [u32; 3] = [5, 6, 0xf];

/// Whether the exe's F8 gate reaches the cursor option. It requires
/// the exact key, a scene below 10 that is not scene 6, and an event
/// class outside the pinned exclusion table (`0x5a50d0`).
#[must_use]
pub const fn f8_cursor_request_allowed(scene_id: u32, event_class: u32, virtual_key: u8) -> bool {
    let mut index = 0;
    while index < F8_EXCLUDED_EVENT_CLASSES.len() {
        if event_class == F8_EXCLUDED_EVENT_CLASSES[index] {
            return false;
        }
        index += 1;
    }
    virtual_key == F8_VIRTUAL_KEY && scene_id < 10 && scene_id != 6
}

/// Exe scene id behind one of our screen names. Only ids pinned in
/// repo docs are listed: Room 2, Planet 12, MyRoom 13, Loading 10,
/// Playing 11. Other screens return `None` and the F8 arm stays
/// silent; their exact ids stay OPEN with a `0x478a00` state sweep
/// as the next evidence step.
#[must_use]
pub fn f8_scene_id_of(screen_name: &str) -> Option<u32> {
    match screen_name {
        "room" => Some(2),
        "planet" => Some(12),
        "myroom" => Some(13),
        "loading" => Some(10),
        "playing" => Some(11),
        _ => None,
    }
}

/// Caption chosen by the last F8 write arm (`None` before the first
/// request). It is an event latch for the window/headless caller,
/// not a second settings store: the persisted value is in
/// `option.ini` beside the install root.
static LAST_CURSOR_CAPTION: AtomicU8 = AtomicU8::new(0);

fn caption_code(caption: CursorCaption) -> u8 {
    match caption {
        CursorCaption::AskUseImageCursor => 1,
        CursorCaption::NoticeWindowsCursorRestored => 2,
    }
}

/// Caption chosen by the last F8 request, if any.
#[must_use]
pub fn last_cursor_caption() -> Option<CursorCaption> {
    match LAST_CURSOR_CAPTION.load(Ordering::Acquire) {
        1 => Some(CursorCaption::AskUseImageCursor),
        2 => Some(CursorCaption::NoticeWindowsCursorRestored),
        _ => None,
    }
}

/// Toggle `Mouse_Cursor` in the profile the client already loads at
/// boot and return the caption arm. Uses `option.ini`, the one store
/// this client has for the exe's persisted option values.
#[must_use]
pub fn switch_cursor_in_install_root() -> Option<CursorCaption> {
    let root = o2jam_file::data_root::install_root();
    let mut settings = OptionsSettings::load_from_dir(&root);
    // Exe `0x5a49d0(1)`: from Windows mode write image cursor + `0x650c58`;
    // from image mode raise `0xffb` confirm (`0x650cb0`) without writing.
    let caption = match settings.mouse_cursor() {
        MouseCursorMode::Windows => {
            let _ = settings.switch_mouse_cursor();
            settings.save_to_dir(&root).ok()?;
            CursorCaption::NoticeWindowsCursorRestored
        }
        MouseCursorMode::Image => CursorCaption::AskUseImageCursor,
    };
    LAST_CURSOR_CAPTION.store(caption_code(caption), Ordering::Release);
    Some(caption)
}

/// Step a 0–255 volume by the ours-by-design slider step without
/// wrapping (never `as`-cast).
fn step_volume(current: u8, up: bool) -> u8 {
    if up {
        current.saturating_add(SOUND_SLIDER_STEP)
    } else {
        current.saturating_sub(SOUND_SLIDER_STEP)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Exe `0x43a630` rewrites NoteType >1 to 0 on load; the consumer branch compares 0 vs
    /// nonzero (`0x171480`, ev_037c4fc0f6f33cbdaaf6a2d93d16a4c5c2a28dd3890c3ee86522d0395bc5c956).
    /// seam: pure fold math.
    #[test]
    fn note_type_two_folds_onto_the_one_arm() {
        assert_eq!(shape_arm_of_note_type(0), NoteShapeArm::Arm0);
        assert_eq!(shape_arm_of_note_type(1), NoteShapeArm::ArmOneTwo);
        assert_eq!(
            shape_arm_of_note_type(2),
            NoteShapeArm::ArmOneTwo,
            "value 2 is a dead alias of 1: no third shape"
        );
    }

    /// `FUN_0043a630` (VA `0x43a630`, file `0x3a630`, ev_037c4fc0…): NOTE/NoteTail
    /// default 2, >3 rewritten to 2; seam: pure profile parser clamp.
    #[test]
    fn ini_load_rewrites_note_tail_above_three_to_two() {
        let settings = OptionsSettings::load_text("[NOTE]\nNoteTail=4\n");
        assert_eq!(settings.note_tail(), 2);
        let settings = OptionsSettings::load_text("[NOTE]\nNoteTail=9\n");
        assert_eq!(settings.note_tail(), 2);
        let settings = OptionsSettings::load_text("[NOTE]\n");
        assert_eq!(settings.note_tail(), 2);
    }

    /// `FUN_0043a630` (VA `0x43a630`, ev_037c4fc0f6f33cbdaaf6a2d93d16a4c5c2a28dd3890c3ee86522d0395bc5c956):
    /// NOTE/NoteType default 0, >1 rewritten to 0; seam: pure profile parser clamp.
    #[test]
    fn ini_load_rewrites_note_type_above_one_to_zero() {
        let settings = OptionsSettings::load_text("[NOTE]\nNoteType=2\n");
        assert_eq!(settings.note_type(), 0, "the exe folds 2 to 0 on load");
        let settings = OptionsSettings::load_text("[NOTE]\nNoteType=7\n");
        assert_eq!(settings.note_type(), 0);
        let settings = OptionsSettings::load_text("[NOTE]\nNoteType=1\n");
        assert_eq!(settings.note_type(), 1);
    }

    /// `FUN_0043a630` rewrites NoteTail >3 to 2; the 0..=3 clamp itself is
    /// `FUN_0056bf40` (ev_59d51f51…); seam: pure option clamp.
    #[test]
    fn set_note_tail_keeps_only_the_four_exe_supported_values() {
        // seam: pure option clamp (0x56bf40 / 0x56bfb0 accept 0..=3).
        let mut settings = OptionsSettings::default();
        settings.set_note_tail(3);
        assert_eq!(settings.note_tail(), 3);
        settings.set_note_tail(4);
        assert_eq!(
            settings.note_tail(),
            DEFAULT_NOTE_TAIL,
            "value 4 is not a tail style"
        );
        settings.set_note_tail(-1);
        assert_eq!(settings.note_tail(), DEFAULT_NOTE_TAIL);
        settings.set_note_tail(i32::from(DEFAULT_NOTE_TAIL));
    }

    // ev_1c52f27d69e25d6b48296d5f9d3193f7db8ff24fcdf9479d44bdc9b6ffb5c905
    // (0x56bf40 accepts only NoteTail 0..=3; docs/pins/result-playing.md).
    /// `FUN_0043a7c0` guide switch has cases 0..3 only, no arm for 4 (VA `0x43a7c0`,
    /// ev_4301f8110608e1133b050a9f3a3c88ed3a16354d3decc7dd6c5a7af42859b502); seam: guide map is pure.
    #[test]
    fn fifth_tail_value_lights_no_guide_button() {
        assert_eq!(guide_of_note_tail(0), Some(NoteGuide::NoUse));
        assert_eq!(guide_of_note_tail(3), Some(NoteGuide::Long));
        assert_eq!(
            guide_of_note_tail(4),
            None,
            "the fifth slot has no button: the rig names it, not the code"
        );
    }

    /// `FUN_0043a630` (VA `0x43a630`, file `0x3a630`, ev_037c4fc0…, ev_323ac08e…):
    /// Mode 0 -> 2, LongnoteMode 3 -> 1, BlendHalf 3 -> 1. The separate
    /// song-setup read keeps raw default 3 (ev_621327cb…). Seam: parser.
    #[test]
    fn ini_load_rewrites_the_raw_defaults_of_mode_and_blend_half() {
        let settings = OptionsSettings::load_text("");
        assert_eq!(settings.mode(), 2, "raw Mode 0 is rewritten to 2");
        assert_eq!(
            settings.longnote_mode(),
            1,
            "raw LongnoteMode 3 is rewritten to 1 by FUN_0043a630"
        );
        assert_eq!(settings.blend_half(), 1, "raw 3 is rewritten to 1");
        let settings = OptionsSettings::load_text(
            "[MODE]\nMode=0\n[LONGNOTEMODE]\nLongnoteMode=3\n[NoteScreen]\nBlendHalf=3\n",
        );
        assert_eq!(
            (
                settings.mode(),
                settings.longnote_mode(),
                settings.blend_half()
            ),
            (2, 1, 1)
        );
        assert_eq!(
            song_setup_longnote_mode_text(""),
            SONG_SETUP_LONGNOTE_DEFAULT,
            "song-setup FUN_0056f900 keeps raw default 3"
        );
        assert_eq!(
            song_setup_longnote_mode_text("[LONGNOTEMODE]\nLongnoteMode=1\n"),
            1
        );
    }

    /// `FUN_0056e170` case 6 compares play `+0x17d8` with 1 (va `0x56e170`, file `0x16e372`);
    /// seam: the equality test is the whole model behavior.
    #[test]
    fn longnote_switch_counts_only_value_one_as_used() {
        let mut settings = OptionsSettings::load_text("[LONGNOTEMODE]\nLongnoteMode=0\n");
        assert!(!settings.longnote_used(), "raw 0 stays off");
        settings.set_longnote_mode(1);
        assert!(settings.longnote_used());
        settings.set_longnote_mode(0);
        assert!(!settings.longnote_used());
    }

    // Exe pin: `FUN_00551b20` (file `0x151b20`) shapes the payload
    // pan step (bits 16-19, default 8) as `(100 - step * 12.5) * -30`
    // hundredths of a decibel into `SetPan` (`FUN_0054cd20`, file
    // `0x14cd20`); `FUN_005703f0` (file `0x1703f0`) forces step 8
    // on the high-bank arm. Assembly
    // ev_74bbaa2d21da1fd0bc8e6d9db9f206abd58b8ffe0ecbb6e706df68af4c52698a,
    // batch ev_7bda32e1b7699863e3f8922eae5ab415ec8ca87a3fb93c2c659fddc30a25e180.
    /// `FUN_0051b20` pan formula (file `0x151b20`, ev_74bbaa2d…);
    /// seam: pure pan formula, the Playing audit owns its live callers.
    #[test]
    fn cue_pan_reads_the_payload_pan_step_with_the_center_default() {
        assert_eq!(
            InSongMix::cue_pan_hundredths_db(0),
            0,
            "zero field defaults to step 8 (centered)"
        );
        assert_eq!(
            InSongMix::cue_pan_hundredths_db(0x0008),
            0,
            "explicit step 8"
        );
        assert_eq!(
            InSongMix::cue_pan_hundredths_db(0x0001),
            -2625,
            "step 1 is (100 - 12.5) * -30"
        );
        assert_eq!(
            InSongMix::cue_pan_hundredths_db(0x000f),
            2625,
            "step 15 is (100 - 187.5) * -30"
        );
        assert_eq!(
            InSongMix::cue_pan_hundredths_db(0x0004),
            -1500,
            "each step moves the pan by 375 hundredths"
        );
        assert_eq!(
            InSongMix::cue_pan_hundredths_db(0x0401),
            0,
            "the high-bank arm (bit 26) forces the centered step 8"
        );
        assert_eq!(
            InSongMix::cue_pan_hundredths_db(0x04f1),
            0,
            "high-bank forcing ignores the payload pan and volume fields"
        );
    }

    // Exe pin: the high-bank arm of `FUN_005703f0` (file `0x1703f0`)
    // calls `FUN_00551b20(id, 0x10, 8, channel)` outright, so a
    // bit-26 cue reads volume step 16 whatever bits 20-23 carry,
    // while a bit-26-clear cue keeps its payload step. Evidence
    // ev_7bda32e1b7699863e3f8922eae5ab415ec8ca87a3fb93c2c659fddc30a25e180.
    /// `FUN_005703f0` high-bank arm forces volume step 16 (file `0x1703f0`,
    /// ev_7bda32e1b7699863e3f8922eae5ab415ec8ca87a3fb93c2c659fddc30a25e180);
    /// seam: pure gain formula.
    #[test]
    fn cue_gain_high_bank_forces_the_default_volume_step() {
        let mix = OptionsSettings::default().in_song_mix();
        // Word 255 with payload volume step 8 would be -1500
        // hundredths dB (10^-0.75); the forced step 16 is unity.
        let high_bank = mix.cue_gain(5, 0x0400 | 0x0080);
        assert!(
            (high_bank - 1.0).abs() < 1e-6,
            "bit-26 cue ignores the payload volume step: {high_bank}"
        );
        let plain = mix.cue_gain(5, 0x0080);
        assert!(
            (plain - 10f32.powf(-0.75)).abs() < 1e-6,
            "bit-26-clear cue keeps its payload volume step: {plain}"
        );
    }

    /// Sound readers default 255 (`FUN_005517a0` / `FUN_005516d0` / `FUN_00551580`,
    /// ev_1569eab6558c4c2939f0fc3df6e916aeff6f14ec8aeb1d322c8c1946c956605c); seam: defaults are pure.
    #[test]
    fn sound_volumes_default_to_full_on() {
        let settings = OptionsSettings::load_text("");
        assert_eq!(settings.bgm_music(), 255);
        assert_eq!(settings.bg_effect(), 255);
        assert_eq!(settings.game_music(), 255);
        assert_eq!(settings.game_effect(), 255);
        assert_eq!(settings.key_gain(), 1.0);
        assert_eq!(settings.bgm_gain(), 1.0);
    }

    /// `FUN_00551710` writes Sound/BGVolume and calls `FUN_0054baa0(...,1)` which writes
    /// Sound/GameBGVolume (VA `0x551710`/`0x54baa0`, file `0x151710`/`0x14baa0`,
    /// ev_1569eab6…, ev_06032d6e0a56c23f9f72324120f2d1ca64bfaed2f8bb87685f9ea0cd31bd119a,
    /// ev_d16684fe…); seam: the coupled setter is the whole behavior.
    #[test]
    fn first_sound_knob_moves_game_music_and_effect_words_together() {
        // #712 static pin: the first Sound knob's setter writes both
        // BGVolume and GameBGVolume (file `0x16bfd0`-era setter family,
        // getter `0x5517a0`, coupled setter `0x551710(..., 1)`).
        let mut settings = OptionsSettings::default();
        settings.step_bgm_music(false);
        assert_eq!(settings.bgm_music(), 255 - SOUND_SLIDER_STEP);
        assert_eq!(
            settings.bg_effect(),
            255 - SOUND_SLIDER_STEP,
            "the first knob moves the coupled word too"
        );
        assert_eq!(settings.game_music(), 255, "other words stay put");
        assert_eq!(settings.game_effect(), 255, "other words stay put");
    }

    /// `FUN_0043bf30` row 3 (`0x26200008/9`) step 4 clamp 0..255 (VA `0x43bf30`,
    /// ev_1569eab6558c4c2939f0fc3df6e916aeff6f14ec8aeb1d322c8c1946c956605c); seam: step math.
    #[test]
    fn slider_steps_stay_inside_the_byte_domain() {
        let mut settings = OptionsSettings::default();
        settings.step_game_effect(false);
        assert_eq!(settings.game_effect(), 255 - SOUND_SLIDER_STEP);
        for _ in 0..64 {
            settings.step_game_effect(false);
        }
        assert_eq!(settings.game_effect(), 0);
        assert_eq!(settings.key_gain(), 0.0);
        settings.step_game_effect(true);
        assert_eq!(settings.game_effect(), SOUND_SLIDER_STEP);
    }

    /// `FUN_0043ab00` writes NOTE, MODE, LONGNOTEMODE, NoteScreen in order;
    /// `FUN_005437f0` (Key) and the Sound setters are separate writers.
    /// Seam: order is the whole write contract.
    #[test]
    fn ini_write_order_matches_exe_save_path() {
        let settings = OptionsSettings::default();
        let text = settings.to_ini_text();
        let note = text.find("[NOTE]").unwrap();
        let mode = text.find("[MODE]").unwrap();
        let long = text.find("[LONGNOTEMODE]").unwrap();
        let screen = text.find("[NoteScreen]").unwrap();
        let key = text.find("[Key]").unwrap();
        let sound = text.find("[Sound]").unwrap();
        assert!(note < mode && mode < long && long < screen && screen < key && key < sound);
        let game = settings.section_ini_text(OptionSaveSection::Game);
        assert!(
            game.find("[NOTE]").unwrap() < game.find("[MODE]").unwrap()
                && game.find("[MODE]").unwrap() < game.find("[LONGNOTEMODE]").unwrap()
                && game.find("[LONGNOTEMODE]").unwrap() < game.find("[NoteScreen]").unwrap()
        );
    }

    /// Exe writers are per-section: `FUN_0043ab00` writes only
    /// NOTE/MODE/LONGNOTEMODE/NoteScreen; `FUN_005437f0` only Key/KEY_1..7;
    /// `FUN_00543510` only 3Key/KEY_1,3,4; Sound setters only Sound keys
    /// (ev_323ac08e…, ev_66c52150…, ev_b4e7a087…). Seam: file writer.
    #[test]
    fn option_ini_round_trip_keeps_every_section() {
        let mut settings = OptionsSettings::default();
        settings.set_three_key(false);
        assert!(settings.rebind_lane(0, KeyCode::KeyA));
        assert!(!settings.rebind_lane(7, KeyCode::KeyA));
        assert!(!settings.rebind_lane(1, KeyCode::F1));
        settings.step_bgm_music(false);
        settings.set_note_type(1);
        settings.set_note_tail(3);
        settings.set_longnote_mode(1);
        settings.set_mode(1);
        settings.set_blend_half(0);
        let text = settings.to_ini_text();
        let mut reloaded = OptionsSettings::load_text(&text);
        reloaded.set_three_key(false);
        assert_eq!(reloaded, settings);
    }

    /// Per-section SAVE preserves other sections and writes only its group.
    #[test]
    fn per_section_save_keeps_other_sections() {
        use std::fs;
        let root = std::env::temp_dir().join(format!(
            "recomp2jam-options-sections-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("option.ini"), "[Custom]\nKeepMe=7\n").unwrap();
        let mut settings = OptionsSettings::default();
        settings.rebind_lane(0, KeyCode::KeyQ);
        settings.set_note_type(1);
        settings.step_bgm_music(false);

        settings
            .save_section_to_dir(&root, OptionSaveSection::Key7)
            .unwrap();
        let text = fs::read_to_string(root.join("option.ini")).unwrap();
        assert!(text.contains("[Key]") && text.contains("KEY_1=16"));
        assert!(!text.contains("[Sound]") && !text.contains("[NOTE]"));
        assert!(text.contains("[Custom]\nKeepMe=7\n"), "{text}");

        settings
            .save_section_to_dir(&root, OptionSaveSection::Sound)
            .unwrap();
        let text = fs::read_to_string(root.join("option.ini")).unwrap();
        assert!(
            text.contains("[Key]") && text.contains("[Sound]\nGameBGVolume=251"),
            "{text}"
        );

        settings
            .save_section_to_dir(&root, OptionSaveSection::Game)
            .unwrap();
        let text = fs::read_to_string(root.join("option.ini")).unwrap();
        assert!(text.contains("[NOTE]\nNoteType=1"), "{text}");
        assert!(text.contains("[Sound]") && text.contains("[Key]"));

        settings.set_three_key_dik(0, 0x2C);
        settings.set_three_key_dik(2, 0x2D);
        settings.set_three_key_dik(3, 0x2E);
        settings
            .save_section_to_dir(&root, OptionSaveSection::Key3)
            .unwrap();
        let text = fs::read_to_string(root.join("option.ini")).unwrap();
        assert!(
            text.contains("[3Key]\nKEY_1=44\nKEY_3=45\nKEY_4=46\n"),
            "{text}"
        );
        assert!(
            text.contains("[Sound]") && text.contains("[NOTE]") && text.contains("[Key]"),
            "3Key save preserved the other sections: {text}"
        );
        assert!(
            text.contains("[Custom]\nKeepMe=7\n"),
            "unknown sections survive every section save: {text}"
        );
        let reloaded = OptionsSettings::load_from_dir(&root);
        assert_eq!(reloaded.three_key_dik()[0], 44);
        assert_eq!(reloaded.three_key_dik()[2], 45);
        assert_eq!(reloaded.three_key_dik()[3], 46);
        let _ = fs::remove_dir_all(&root);
    }

    /// `FUN_004383d0` 3KEY/7KEY switches the active input lanes
    /// (`FUN_005454c0`/`FUN_00545770`, ev_66c52150…); switching does
    /// not wipe the loaded 7K or 3K table. Seam: mode map switch.
    #[test]
    fn mode_toggle_switches_the_active_map_without_wiping_tables() {
        let mut settings = OptionsSettings::default();
        assert!(settings.rebind_lane(0, KeyCode::KeyA));
        assert_ne!(settings.lane_dik(), DEFAULT_LANE_DIK);
        settings.set_three_key(false);
        assert_eq!(settings.lane_keys()[0], Some(KeyCode::KeyA));
        settings.set_three_key(true);
        assert_eq!(settings.lane_keys()[0], Some(KeyCode::ShiftLeft));
        assert_eq!(settings.three_key_dik(), DEFAULT_THREE_KEY_DIK);
        assert_eq!(
            settings.lane_dik()[0],
            0x1E,
            "the 7K table keeps its bind across a toggle"
        );
    }

    /// `FUN_005454c0` reloads the saved `3Key` section and turns
    /// missing or explicit 0 KEY_1/3/4 into defaults 0x2a/0x36/0x1c;
    /// `FUN_00545770` reloads `Key` with defaults only on missing keys
    /// (explicit 0 stays 0). Evidence ev_9dbb3a1f…, ev_66c52150….
    /// Seam: profile reload.
    #[test]
    fn mode_toggle_reloads_saved_sections_and_applies_profile_defaults() {
        use std::fs;
        let root = std::env::temp_dir().join(format!(
            "recomp2jam-options-toggle-sections-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(
            root.join("option.ini"),
            "[3Key]\nKEY_1=300\nKEY_3=0\nKEY_4=28\n[Key]\nKEY_1=0\nKEY_2=273\n",
        )
        .unwrap();
        let mut settings = OptionsSettings::default();
        settings.reload_mode_bind_section(Some(&root), true);
        assert_eq!(settings.three_key_dik()[0], 44, "300 casts to byte 44");
        assert_eq!(
            settings.three_key_dik()[2],
            0x36,
            "explicit 3Key 0 becomes the default"
        );
        assert_eq!(settings.three_key_dik()[3], 28);
        assert_eq!(settings.lane_keys()[0], Some(KeyCode::KeyZ));
        assert_eq!(settings.lane_keys()[2], Some(KeyCode::ShiftRight));
        let written = fs::read_to_string(root.join("option.ini")).unwrap();
        assert!(
            written.contains("KEY_3=54"),
            "FUN_005454c0 writes the default back: {written}"
        );

        settings.reload_mode_bind_section(Some(&root), false);
        assert_eq!(settings.lane_dik()[0], 0, "Key explicit 0 stays 0");
        assert_eq!(settings.lane_dik()[1], 17, "273 casts to byte 17");
        assert_eq!(settings.lane_keys()[0], None);
        assert_eq!(settings.lane_keys()[1], Some(KeyCode::KeyW));

        // A saved custom 7K bind reloads on the next 7KEY toggle.
        settings.set_three_key(false);
        assert!(settings.rebind_lane(0, KeyCode::KeyQ));
        settings
            .save_section_to_dir(&root, OptionSaveSection::Key7)
            .unwrap();
        let mut toggled = OptionsSettings::default();
        toggled.reload_mode_bind_section(Some(&root), false);
        assert_eq!(toggled.lane_keys()[0], Some(KeyCode::KeyQ));
        let _ = fs::remove_dir_all(&root);
    }

    /// `FUN_004383d0` case `0x25200015` calls `FUN_00547cf0(0)`/`FUN_00547d10(0)`
    /// (`FUN_005437f0`/`FUN_00543510`) writing 7K/3K defaults (ev_0fd8cbe7…, ev_9e89badf…);
    /// seam: default set per mode is the whole behavior.
    #[test]
    fn default_button_restores_the_active_mode_defaults() {
        let mut settings = OptionsSettings::default();
        settings.set_three_key(true);
        assert!(settings.set_three_key_dik(0, 0x2C));
        settings.reset_binds();
        assert_eq!(settings.three_key_dik(), DEFAULT_THREE_KEY_DIK);
        settings.set_three_key(false);
        assert!(settings.rebind_lane(0, KeyCode::KeyA));
        settings.reset_binds();
        assert_eq!(settings.lane_dik(), DEFAULT_LANE_DIK);
    }

    /// `FUN_0043a630` / `FUN_00547d50` / `FUN_00547d70` defaults on missing keys
    /// (ev_037c4fc0…, ev_4301f811…); seam: missing-file fallback is pure.
    #[test]
    fn missing_option_ini_falls_back_to_the_exe_defaults() {
        let settings = OptionsSettings::load_text("[MODE]\nMode=abc\n");
        assert_eq!(settings.mode(), DEFAULT_MODE);
        assert_eq!(settings.lane_keys(), DEFAULT_LANE_KEYS.map(Some));
        assert_eq!(settings.lane_dik(), DEFAULT_LANE_DIK);
    }

    /// `FUN_005437f0` stores the raw `KEY_n` byte in the input lane and
    /// `FUN_005441b0` indexes the 256-byte key-state array by that byte
    /// (ev_66c52150…, ev_94742893…). There is no default-key substitution.
    /// Seam: profile load.
    #[test]
    fn unknown_dik_keeps_the_lane_default_but_preserves_the_raw() {
        let mut settings = OptionsSettings::load_text("[Key]\nKEY_1=222\n");
        settings.set_three_key(false);
        assert_eq!(
            settings.lane_keys()[0],
            None,
            "an unmapped DIK has no KeyCode; the exe keeps raw 222"
        );
        assert_eq!(settings.lane_dik()[0], 222);
        let text = settings.to_ini_text();
        assert!(
            text.contains("KEY_1=222"),
            "raw codes round-trip instead of corrupting"
        );
    }

    /// `FUN_0043ad20` copies `+0x18c` into `+0x188` only when `+0x190`
    /// is 1 or 3 (ev_037c4fc0…, ev_323ac08e…); seam: default arm.
    #[test]
    fn game_default_copies_effect_fallback_only_in_active_3d_mode() {
        let mut settings = OptionsSettings::default();
        settings.set_effect_mode(0);
        settings.set_effect_level(0);
        settings.set_effect_fallback(2);
        settings.reset_game();
        assert_eq!(settings.effect_level(), 0, "mode 0 leaves +0x188");
        assert_eq!(settings.effect_mode(), 0);

        settings.set_effect_mode(1);
        settings.set_effect_level(0);
        settings.set_effect_fallback(2);
        settings.reset_game();
        assert_eq!(settings.effect_level(), 2, "mode 1 copies +0x18c");
        assert_eq!(settings.effect_mode(), 3, "and sets +0x190 = 3");
    }

    /// seam: GetPrivateProfileIntA section/key lookup is case-insensitive (Win32 API).
    #[test]
    fn profile_lookup_ignores_case_like_the_win32_api() {
        let settings = OptionsSettings::load_text("[sound]\ngamebgvolume=100\n");
        assert_eq!(settings.bgm_music(), 100);
    }

    /// `FUN_005437f0` 7K defaults S D F Space J K L (VA `0x5437f0`, ev_0fd8cbe7…);
    /// seam: two-way DIK map is pure.
    #[test]
    fn dik_map_covers_the_seven_exe_defaults_both_ways() {
        for (lane, dik) in DEFAULT_LANE_DIK.iter().enumerate() {
            assert_eq!(keycode_of_dik(*dik), Some(DEFAULT_LANE_KEYS[lane]));
            assert_eq!(dik_of_keycode(DEFAULT_LANE_KEYS[lane]), Some(*dik));
        }
    }

    #[test]
    // seam: the two mode-vftable arms are the pinned contract; this client keeps no cursor vftable
    fn cursor_mode_switch_names_both_vftable_arms() {
        assert_eq!(cursor_mode_face(2, false), (2, ImageFaceBranch::ModeTwo));
        assert_eq!(cursor_mode_face(1, false), (1, ImageFaceBranch::ModeOne));
        assert_eq!(
            cursor_mode_face(1, true),
            (2, ImageFaceBranch::NoFaceArm),
            "a global-mode promotion stores 2 and calls no face arm"
        );
    }

    #[test]
    // seam: OS-cursor arm decision is the whole behavior until a live handle is installed; the pointer capture stays OPEN
    fn custom_cursor_arm_hides_or_selects_one_of_two_handles() {
        // Exe 0x431f70 (ev_fe536f87d582ad172b4bcc3dea5da1607209865c34a21a6de3cb7ec677cb3e9f,
        // ev_90c58a3318f5346b0d760e4c8c836b527ad84aa9b77d54757a5981d8cefe1987):
        // +0x24 == 0 (Image) -> SetCursor(NULL); +0x24 != 0 (Windows) -> handle 1/2 or NULL.
        assert_eq!(
            custom_cursor_arm(MouseCursorMode::Image, 1),
            CustomCursorArm::Hide
        );
        assert_eq!(
            custom_cursor_arm(MouseCursorMode::Image, 2),
            CustomCursorArm::Hide
        );
        assert_eq!(
            custom_cursor_arm(MouseCursorMode::Windows, 1),
            CustomCursorArm::FirstHandle
        );
        assert_eq!(
            custom_cursor_arm(MouseCursorMode::Windows, 2),
            CustomCursorArm::SecondHandle
        );
        assert_eq!(
            custom_cursor_arm(MouseCursorMode::Windows, 7),
            CustomCursorArm::Hide
        );
    }

    #[test]
    // seam: flag-reset contract has no live writer hook; the pointer leg stays OPEN
    fn custom_cursor_flag_change_resets_the_pointer_to_the_origin() {
        assert_eq!(
            pointer_reset_on_cursor_flag_change(
                MouseCursorMode::Windows,
                MouseCursorMode::Image,
                true
            ),
            Some((0, 0))
        );
        assert_eq!(
            pointer_reset_on_cursor_flag_change(
                MouseCursorMode::Image,
                MouseCursorMode::Image,
                true
            ),
            None,
            "an unchanged flag does not move the pointer"
        );
        assert_eq!(
            pointer_reset_on_cursor_flag_change(
                MouseCursorMode::Windows,
                MouseCursorMode::Image,
                false
            ),
            None,
            "no tracking object means no pointer to reset"
        );
    }

    #[test]
    // Live chain (Tier 0 logic; Tier 3 twin in
    // `live_room_input_legs.rs`): `main.rs::run_play` ->
    // `Shell::run` -> `WindowHandler::route_key_with_text` ->
    // `route_key_event` -> `options::switch_cursor_in_install_root`
    // Exe `0x431f70`/`0x5a5710` polarity: raw `Mouse_Cursor=0` is image
    // cursor, raw `1` is Windows cursor. Pure toggle helper captions are
    // pinned to the literal at `CursorCaption::address()`.
    fn f8_switch_persists_both_mouse_cursor_branches() {
        let mut settings = OptionsSettings::load_text("[CURSOR]\nMouse_Cursor=0\n");
        assert_eq!(settings.mouse_cursor(), MouseCursorMode::Image);
        assert_eq!(
            settings.switch_mouse_cursor(),
            CursorCaption::AskUseImageCursor,
            "Image toggled to Windows carries the Windows-switch 0x650cb0 literal"
        );
        assert_eq!(settings.mouse_cursor(), MouseCursorMode::Windows);
        assert!(settings.to_ini_text().contains("Mouse_Cursor=1"));
        let mut reloaded = OptionsSettings::load_text(&settings.to_ini_text());
        assert_eq!(
            reloaded.mouse_cursor(),
            MouseCursorMode::Windows,
            "raw 1 persists as Windows cursor"
        );
        assert_eq!(
            reloaded.switch_mouse_cursor(),
            CursorCaption::NoticeWindowsCursorRestored,
            "Windows toggled to Image carries the 0x650c58 image-cursor literal"
        );
        assert_eq!(reloaded.mouse_cursor(), MouseCursorMode::Image);
    }

    #[test]
    // Live chain (Tier 1): `WindowHandler::window_event` key-down ->
    // `route_key_event` -> `options::f8_cursor_request_allowed`.
    // The scene-id table is the exe's own gate (`0x5a50d0`): a song
    // scene and the pinned excluded ids can never reach the write.
    fn f8_gate_accepts_room_only_outside_the_excluded_scene_and_event_table() {
        assert!(f8_cursor_request_allowed(2, 0, F8_VIRTUAL_KEY), "Room");
        for excluded_scene in [6, 10, 11, 12, 0xff] {
            assert!(
                !f8_cursor_request_allowed(excluded_scene, 0, F8_VIRTUAL_KEY),
                "scene {excluded_scene} must not switch the cursor"
            );
        }
        for excluded_class in F8_EXCLUDED_EVENT_CLASSES {
            assert!(!f8_cursor_request_allowed(
                2,
                excluded_class,
                F8_VIRTUAL_KEY
            ));
        }
        assert!(!f8_cursor_request_allowed(2, 0, 0x77 + 1));
    }

    /// OPEN DEVIATION: F8 scene lookup pins room 2 and playing 11; waiting has no pinned id. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: trace the state factory id for the waiting scene (#916); seam: pure table helper.
    #[test]
    fn f8_scene_id_lookup_uses_only_pinned_scene_ids() {
        assert_eq!(f8_scene_id_of("room"), Some(2));
        assert_eq!(f8_scene_id_of("playing"), Some(11));
        assert_eq!(f8_scene_id_of("waiting"), None, "unpinned scene stays OPEN");
    }

    /// CONFIRMED: apply_cursor_mode face/arm/caption rules incl. global promotion stashing 2 with no face arm; `+0x24 == 0` (`Image`) selects image-cursor handle arm and `+0x24 != 0` (`Windows`) uses Windows cursor. Evidence: ev_f4aa461fdc7b72cc723697ab123435a89eddeb810136375e76532705006b857c; seam: no winit cursor handle; decision helper is whole pointer behavior.
    #[test]
    fn requested_cursor_mode_applies_to_the_face_and_pointer_arm() {
        // Exe 0x431f70: raw 0 -> +0x24 == 0 image branch (SetCursor NULL);
        // raw 1 -> +0x24 != 0 Windows branch selecting handle 1 or 2.
        let image = apply_cursor_mode(0, false, 1, MouseCursorMode::Windows);
        assert_eq!(image.face, (0, ImageFaceBranch::NoFaceArm));
        assert_eq!(image.arm, CustomCursorArm::Hide);
        assert_eq!(image.caption, CursorCaption::NoticeWindowsCursorRestored);
        assert_eq!(
            apply_cursor_mode(1, true, 2, MouseCursorMode::Windows).face,
            (2, ImageFaceBranch::NoFaceArm),
            "global promotion stores 2 and calls no face arm"
        );
        assert_eq!(
            apply_cursor_mode(1, false, 1, MouseCursorMode::Image).arm,
            CustomCursorArm::FirstHandle
        );
        assert_eq!(
            apply_cursor_mode(1, false, 2, MouseCursorMode::Image).arm,
            CustomCursorArm::SecondHandle
        );
        assert_eq!(
            apply_cursor_mode(1, false, 7, MouseCursorMode::Image).arm,
            CustomCursorArm::Hide,
            "an unmapped handle word on the Windows arm sets SetCursor(NULL)"
        );
        assert_eq!(image.caption, CursorCaption::NoticeWindowsCursorRestored);
        let windows = apply_cursor_mode(1, false, 1, MouseCursorMode::Image);
        assert_eq!(windows.caption, CursorCaption::AskUseImageCursor);
    }

    /// CONFIRMED: WindowCursorStage loads once and reuses the stored surface. Evidence: ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35; seam: 0x432090 loads Window_Cursor.ojs and stores one handle; no OS handle headless.
    #[test]
    fn window_cursor_sprite_stages_only_on_the_first_use() {
        // Live chain (Tier 0 logic; Tier 3 twin in
        // `recomp2jam/src/live_formats_legs.rs`): `main.rs::run_play` ->
        // `stage_online_identity` -> first pointer use ->
        // `options::WindowCursorStage::stage_on_first_use`.
        // The exe sets its two first-use flags, loads the one sprite,
        // and stores one handle (`0x432090`, file `0x32090`).
        let mut stage = WindowCursorStage::default();
        let first = WindowCursorSurface::from_dimensions(32, 32).expect("32x32 fits");
        let later = WindowCursorSurface::from_dimensions(64, 64).expect("64x64 fits");

        assert_eq!(stage.load_attempts(), 0, "boot stages no pointer art");
        assert_eq!(stage.stage_on_first_use(Some(first)), Some(first));
        assert_eq!(
            stage.stage_on_first_use(Some(later)),
            Some(first),
            "a second pointer use reuses the stored surface"
        );
        assert_eq!(stage.load_attempts(), 1, "the load happens only once");
    }

    // 7.55 exe pin: `0x432090` / file `0x32090`, REA ev
    // 18ee.0400.f390.fbdd.1283.9b20.267f.6e89.cc3f.ecde.a490.da7b.db50.a7fa.57d6.7360.
    // seam: no OS handle exists headless; one attempt and its stored
    // surface are the whole first-use contract a live pointer capture
    // can confirm (Tier 4 is OPEN).
    /// CONFIRMED: a missing cursor sprite is attempted once and never retried. Evidence: ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35; seam: 0x432090 first-use guard; no OS handle headless.
    #[test]
    fn window_cursor_missing_sprite_stays_unstaged_after_one_attempt() {
        let mut stage = WindowCursorStage::default();
        let later = WindowCursorSurface::from_dimensions(32, 32).expect("32x32 fits");

        assert_eq!(stage.stage_on_first_use(None), None);
        assert_eq!(stage.stage_on_first_use(Some(later)), None);
        assert_eq!(stage.load_attempts(), 1, "a miss is not retried");
    }

    /// CONFIRMED: WindowCursorSurface rejects dimensions above u16. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure width conversion guard.
    #[test]
    fn window_cursor_surface_rejects_dimensions_wider_than_a_word() {
        assert!(WindowCursorSurface::from_dimensions(usize::from(u16::MAX) + 1, 1).is_none());
    }
    /// `FUN_00438080` builds the 37-byte table and `FUN_00439230` searches it
    /// (VA `0x438080`/`0x439230`, ev_9e89badf0ba342ecc06bb64645702ae17c569aa10b77972777828c30eda55283);
    /// seam: two-way DIK map is pure.
    #[test]
    fn dik_map_covers_the_exe_37_key_table_both_ways() {
        // The exe's 37-byte DIK-order table at +0x198 (filled by
        // 0x438080, searched by 0x439230): Q..P, [ ], A..L, ; ', Z..M,
        // , . /, R Shift, L Shift, Space, Enter.
        let table: [u8; 37] = [
            0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x1E, 0x1F,
            0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x2C, 0x2D, 0x2E, 0x2F, 0x30,
            0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x2A, 0x39, 0x1C,
        ];
        for dik in table {
            let code = keycode_of_dik(dik)
                .unwrap_or_else(|| panic!("DIK 0x{dik:02X} must map to a KeyCode"));
            assert_eq!(
                dik_of_keycode(code),
                Some(dik),
                "round trip for DIK 0x{dik:02X}"
            );
        }
        // Keys outside the table are refused, as 0x439230's not-found
        // sentinel refuses them (digits and Escape included).
        assert_eq!(dik_of_keycode(KeyCode::Digit1), None);
        assert_eq!(dik_of_keycode(KeyCode::Escape), None);
        assert_eq!(keycode_of_dik(0x02), None);
        assert_eq!(keycode_of_dik(0x01), None);
    }

    /// `FUN_00543510`/`FUN_005454c0` 3Key defaults KEY_1 0x2a, KEY_3 0x36, KEY_4 0x1c
    /// (ev_0fd8cbe7…, ev_4301f811…); seam: 3K default table is pure.
    /// CONFIRMED: 3K defaults bind ShiftLeft/ShiftRight/Enter on lanes 0,2,3. Evidence: ev_affd1868ed567ba41d10ca2e4e2820aeede53f0735a1d0e074752e87cef42ad0; seam: FUN_00543510/FUN_005454c0 3Key table, pure default map.
    #[test]
    fn three_key_defaults_bind_lshift_rshift_and_enter() {
        // The 3K defaults are L Shift / R Shift / Enter on the active
        // 3K lanes 0, 2, 3, and the lane map the game reads must name
        // those keys (the painted captions and the live keys agree).
        let mut settings = OptionsSettings::default();
        settings.set_three_key(true);
        assert_eq!(settings.lane_dik_for_mode(true), DEFAULT_THREE_KEY_DIK);
        let keys = settings.lane_keys();
        assert_eq!(keys[0], Some(KeyCode::ShiftLeft));
        assert_eq!(keys[2], Some(KeyCode::ShiftRight));
        assert_eq!(keys[3], Some(KeyCode::Enter));
    }
}
