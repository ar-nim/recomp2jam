//! Waiting-room paint generation: seats, staged covers, captions,
//! badge, role-owned confirm face, and the flat fallback.
//!
//! Kept behind re-exports in `super::paint`, so callers and the
//! existing scenario guards stay unchanged (#139 paint split).

use super::*;
use o2jam_net::relay::{gender_control_id, stored_team_from_wire, MEMBER_GENDER_CONTROL_IDS};

/// Whether one raw member gender byte picks the nonzero-gender seat
/// control id (and therefore the male worn figure). The exe branches
/// zero against nonzero only (`0x540c90`, file `0x140c90`; REA
/// `ev b85e.5113…`), so bytes such as 2 and 0xFF take the same paired
/// id as byte 1. The codec names the pair; this is the painter's use
/// of that choice (#951).
#[must_use]
pub fn seat_figure_is_male(gender: u8) -> bool {
    gender_control_id(gender) == MEMBER_GENDER_CONTROL_IDS[1]
}

/// Team byte the local seat paints from a raw wire team. The exe's
/// direct team setter (`0x5400d0`, file `0x1400d0`; REA
/// `ev 4e62.b1ac…`) stores the derived byte at `+0x31`; the wire
/// reader increments the same slot (`0x540d40`, file `0x140d40`).
/// This keeps the wire byte on the staged member while the local
/// mark consumes its derived value (#955).
#[must_use]
pub fn staged_derived_team(wire_team: u8) -> u8 {
    stored_team_from_wire(wire_team)
}

/// Seats shown on the waiting screen: self plus the seven wire slots.
pub(crate) const WAITING_SEATS: usize = 8;
/// Waiting rows share the lobby row height.
const WAITING_ROW_H: i32 = 8;

/// One waiting-room seat view: display name plus team/ready state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WaitingSeat {
    team: u8,
    name: String,
    pub(crate) kind: SeatKind,
}

/// Seat occupancy: only occupied seats carry a name and ready flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SeatKind {
    Occupied { ready: bool },
    Empty,
    Locked,
}

impl WaitingSeat {
    /// Display name (`None` for vacant/locked seats).
    #[must_use]
    pub(crate) fn display_name(&self) -> Option<&str> {
        match self.kind {
            SeatKind::Occupied { .. } => Some(&self.name),
            SeatKind::Empty | SeatKind::Locked => None,
        }
    }

    /// Ready flag (vacant/locked seats are never ready).
    #[must_use]
    pub(crate) fn is_ready(&self) -> bool {
        matches!(self.kind, SeatKind::Occupied { ready: true })
    }
}

/// Team button letter (`0` -> `A` .. `7` -> `H`); `?` when out of range.
fn team_letter(team: u8) -> char {
    if team < 8 {
        (b'A' + team) as char
    } else {
        '?'
    }
}

/// Our own seat: name is local-only (the wire sends no self nickname).
fn self_seat(room: &JoinedRoom) -> WaitingSeat {
    // Own readiness rides the member slot like every peer (the ready
    // toggle folds there); unknown seats keep the unready look.
    let ready = room
        .slots
        .iter()
        .find(|slot| slot.index == room.member_id)
        .and_then(|slot| slot.member.as_ref())
        .is_some_and(|member| member.ready);
    WaitingSeat {
        team: room.team,
        name: "YOU".to_owned(),
        kind: SeatKind::Occupied { ready },
    }
}

/// Vacant seat placeholder.
fn empty_seat() -> WaitingSeat {
    WaitingSeat {
        team: 0,
        name: String::new(),
        kind: SeatKind::Empty,
    }
}

/// View for one wire slot: named when occupied, locked/empty otherwise.
fn peer_seat(slot: &RoomSlot) -> WaitingSeat {
    match &slot.member {
        Some(member) => WaitingSeat {
            team: member.team,
            name: member.nickname.clone(),
            kind: SeatKind::Occupied {
                ready: member.ready,
            },
        },
        None if slot.state_code == RoomSlotState::Locked as i32 => WaitingSeat {
            team: 0,
            name: String::new(),
            kind: SeatKind::Locked,
        },
        None => empty_seat(),
    }
}

/// Eight seat views: our seat first, then the wire slots, padded empty.
///
/// Wire slot `i` owns cover `i`; the local member owns cover
/// `member_id` when the 3003 snapshot has no row for it. Peers keep
/// their raw wire team; the local seat takes the derived team byte the
/// direct setter stores (#955). Peers are no longer shifted by one,
/// and self is no longer forced to cover 0.
#[must_use]
pub(crate) fn waiting_seats(room: &JoinedRoom) -> Vec<WaitingSeat> {
    let mut seats: Vec<WaitingSeat> = (0..WAITING_SEATS).map(|_| empty_seat()).collect();
    for slot in room.slots.iter() {
        if let Some(seat) = seats.get_mut(usize::from(slot.index)) {
            *seat = peer_seat(slot);
        }
    }
    let own = usize::from(room.member_id);
    if let Some(seat) = seats.get_mut(own) {
        if matches!(seat.kind, SeatKind::Occupied { .. }) {
            seat.team = staged_derived_team(seat.team);
        }
    }
    if seats
        .get(own)
        .is_some_and(|seat| matches!(seat.kind, SeatKind::Empty))
    {
        seats[own] = self_seat(room);
    }
    seats
}

/// One seat row: seat, team, name, flag (`R` ready, `-` waiting).
/// Vacant seats keep their index with a `---`/`LOCK` placeholder.
pub(crate) fn waiting_row_text(index: usize, seat: &WaitingSeat) -> String {
    match seat.kind {
        SeatKind::Occupied { ready } => {
            let flag = if ready { 'R' } else { '-' };
            format!(
                "{} {} {} {}",
                index,
                team_letter(seat.team),
                seat.name,
                flag
            )
        }
        SeatKind::Empty => format!("{index} - ---"),
        SeatKind::Locked => format!("{index} - LOCK"),
    }
}

/// Ready-dot ink: green when ready, dim otherwise.
pub(crate) fn ready_dot_color(ready: bool) -> u32 {
    if ready {
        pack_xrgb(0x30, 0xE0, 0x30)
    } else {
        pack_xrgb(0x50, 0x50, 0x50)
    }
}

/// Top-left of seat `index`: four columns by two rows, relative to frame
/// (Wine `ab-wait.png` + siblings: four seats across the top row,
/// four across the bottom — seat 4 opens the second row under seat 0).
#[must_use]
pub(crate) fn seat_origin(index: usize, w: usize, h: usize) -> (i32, i32) {
    let col = (index % 4) as i32;
    let row = (index / 4) as i32;
    (
        w as i32 / 16 + col * (w as i32 / 4),
        h as i32 / 4 + row * WAITING_ROW_H,
    )
}

/// Seat rows plus ready dots (no background fill: shared by the flat
/// fallback and the art scene).
fn paint_waiting_rows(frame: &mut Frame<'_>, room: &JoinedRoom) {
    for (index, seat) in waiting_seats(room).iter().enumerate() {
        paint_waiting_seat(frame, index, seat);
    }
}

/// Paint the eight waiting-room seats with names and ready flags.
pub(crate) fn paint_waiting_members(frame: &mut Frame<'_>, room: &JoinedRoom) {
    fill_background(frame, Screen::Waiting);
    paint_title(frame, "WAITING");
    paint_waiting_rows(frame, room);
}

/// Song behind the `MUSICNAME` caption (`IDC_TEXT_SWAIT_MUSICNAME`,
/// code `0X16400017`): the id the caption falls back to, plus the
/// staged catalog title when one names that id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaitingSong<'a> {
    /// Song id the caption names.
    pub music_id: u16,
    /// Staged catalog title of that id, if the catalog names it.
    pub title: Option<&'a str>,
}

/// One of the three lit Planet families that back the waiting category
/// plate. A newtype would still allow an out-of-range record; the enum
/// makes an invalid frame unrepresentable. The record order follows
/// the authored control codes `0x19201002..04` (HARD/NORMAL/EASY).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitingChannelFamily {
    /// HARD (`0x19201002`), record 0.
    Hard,
    /// NORMAL (`0x19201003`), record 1.
    Normal,
    /// EASY (`0x19201004`), record 2. The v13 pair clicks this plate.
    Easy,
}

impl WaitingChannelFamily {
    /// Check the authored control index at the seam. Any other index
    /// stages nothing, so the field never holds an invalid record.
    #[must_use]
    pub const fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::Hard),
            1 => Some(Self::Normal),
            2 => Some(Self::Easy),
            _ => None,
        }
    }

    /// Zero-based `Wait_CH_Category.ojs` record for one family.
    #[must_use]
    pub const fn record(self) -> usize {
        match self {
            Self::Hard => 0,
            Self::Normal => 1,
            Self::Easy => 2,
        }
    }
}

impl<'a> WaitingCaptions<'a> {
    /// Stage a category family by its authored control index. The
    /// checked constructor keeps out-of-range records unrepresentable
    /// in [`Self::channel_family`].
    #[must_use]
    pub fn with_channel_family_index(mut self, index: Option<usize>) -> Self {
        self.channel_family = index.and_then(WaitingChannelFamily::from_index);
        self
    }
}

/// Live caption sources for the staged waiting rects. Every field
/// has a pinned shell source (`docs/caption-sources.md`): the map
/// name rides the room word, the BPM rides the staged catalog
/// column for the room's song, and the counts ride the staged
/// inventory. `Default` is the no-source state (mismatch `-0-`,
/// zeroed counts, no title) — the exe paints exactly this without
/// a staged record.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WaitingCaptions<'a> {
    /// Song behind the `MUSICNAME` caption: the master's staged pick
    /// when one stands, else the joined room's song.
    pub song: Option<WaitingSong<'a>>,
    /// Staged catalog BPM of the room's song, if it names one.
    pub song_bpm: Option<f32>,
    /// Staged inventory counts, one per skill slot.
    pub skill_counts: [u32; 3],
    /// Locally staged owned-item selectors, when a source named them.
    /// `None` keeps the ring ids from `JoinedRoom.skills` and the
    /// counts from `skill_counts` (OPEN 4: no wire fill is pinned).
    pub skill_slots: Option<&'a WaitingSkillSlots>,
    /// The 4024 readiness word the exe stores at `0x778a5c` ("a
    /// super-manager item is already applied"). The guest skill-cover
    /// arm reads it: nonzero keeps the no-selection covers
    /// (`FUN_004b4d30`, file `0xb4d30`; REA `ev_87a8bffa…`).
    pub waiting_skill_word: u32,
    /// Difficulty and speed behind the `LEVEL` badge, from the same
    /// pick-or-room source as `song`.
    pub level: Option<WaitingLevel>,
    /// Whether the staged song id carries the exe's variant flag
    /// (`0x7789d8 & 0xf0000000`): yellow random caption plus AX badge
    /// family (`FUN_004b2e30`).
    pub random: bool,
    /// High half of the exe's local selection word `0x7789dc`. The
    /// entry seeds it (`FUN_004bb2c0`, file `0xbb2c0`) and the song
    /// applier (`FUN_004ad350`, file `0xad350`) reads it for the
    /// `Random` map caption and the two `?` card bodies. It is not
    /// the room-song variant above: a plain 4001 song keeps this word
    /// random without turning the top-bar caption yellow.
    pub local_random_selection: bool,
    /// Pinned notice standing over the top-bar room line (the exe's
    /// notice box above the START control,
    /// `docs/music-availability.md` §4); `None` paints the room title.
    pub notice: Option<&'static str>,
    /// One-based channel number behind the two `CHNUM` digit wells:
    /// the resident 1003 `channel_id` plus one, staged on login.
    pub channel_number: Option<u16>,
    /// Picked Planet family behind `Wait_CH_Category.ojs`
    /// (`FUN_004bcaa0` sets frame index + 1). The validated enum has
    /// no out-of-range record. `None` keeps the staged stack, which
    /// is only safe before a family pick exists.
    pub channel_family: Option<WaitingChannelFamily>,
    /// Room number behind the three `RMNUM` digit wells: the number
    /// from the accepted 3002 join request, staged on join.
    pub room_number: Option<i32>,
    /// Selected decorative effect layer (exe global `0x7789e0`).
    pub effect: WaitingEffect,
    /// Outgoing chat mode picked by the Waiting tab group (`0x1620100E..11`).
    pub chat_send_mode: ChatSendMode,
    /// Whether either authored messenger lamp shows its alert frame.
    pub messenger_lamp_lit: bool,
    /// Whether the two WAITING stamp controls show their armed frame.
    pub wait_stamp_lit: bool,
    /// Local nickname from 2001, used on the self cover when the 3003
    /// slot list does not carry the guest's own member.
    pub local_name: Option<&'a str>,
    /// Whether S2C `4035` named the local member with a non-Ready
    /// download state (#838). This is the only paint arm for the two
    /// seat-template download bodies; `4037`/`4039` stay wire-only.
    pub local_download_badge_armed: bool,
}

/// Difficulty, speed and EX chart level behind the `LEVEL` badge:
/// the two bytes the exe's frame formula reads (`0x7789e7` difficulty,
/// `0x7789e9` speed, struct `0x7789d8`) plus the catalog word its MX
/// branch tests (record `+0x14`, `FUN_004b2e30`).
/// Captions whose exe source is still OPEN (7.55 sha256
/// `83a04541…72c823b`, `docs/caption-sources.md` OPEN 1/2). Keeping
/// the codes and next evidence steps next to the painter records the
/// negative: no shell value reaches these rects, so they stay silent
/// instead of growing an invented caption.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitingOpenCaption {
    /// `IDC_TEXT_SWAIT_INSTNAME`, no code immediate in the whole image.
    InstrumentName,
    /// `IDC_IMAGE_SWAIT_NOTICE_TEXT`, imageless; its content comes from
    /// the untraced dialog `+0x46c` fill.
    Notice,
}

impl WaitingOpenCaption {
    /// Control code the caption would need a source for.
    #[must_use]
    pub const fn code(self) -> u32 {
        match self {
            Self::InstrumentName => 0x1640_0019,
            Self::Notice => 0x1650_0062,
        }
    }

    /// Next evidence step that can lift this caption out of OPEN.
    #[must_use]
    pub const fn next_evidence_step(self) -> &'static str {
        match self {
            Self::InstrumentName => concat!(
                "full-image scan finds zero immediates for 0x16400019; trace the cached ",
                "pointer/array reader or record the negative, then pin 4006 SetInstrument"
            ),
            Self::Notice => concat!(
                "read the content behind the 0x50b320 call on dialog +0x46c, file 0xbca0f, ",
                "and pin the writer that fills it"
            ),
        }
    }
}

/// Which decorative effect layer the exe's Waiting toggle selects.
/// The 7.55 init sets global `0x7789e0` to 1 (`FUN_00495110`, file
/// `0x914b`), so BOTTOM is the default. The two staged buttons
/// `WAIT_TOP_EFFECT_CODE`/`WAIT_BOTTOM_EFFECT_CODE` write 0/1
/// (`FUN_004b7c60`, files `0xb7e4e`/`0xb7e5a`) and the toggle mapper
/// lights exactly the pressed control (`FUN_0048c810`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WaitingEffect {
    /// `IDC_BUTTON_SWAIT_TOPEFFECT`: flag 0, Playing layer 1.
    Top,
    /// `IDC_BUTTON_SWAIT_BOTTOMEFFECT`: flag 1, Playing layer 2.
    #[default]
    Bottom,
}

impl WaitingEffect {
    /// Effect selected by a staged Waiting button code (`None` for
    /// every other control). Mirrors the exe's two-code comparison.
    #[must_use]
    pub const fn from_code(code: u32) -> Option<Self> {
        match code {
            WAIT_TOP_EFFECT_CODE => Some(Self::Top),
            WAIT_BOTTOM_EFFECT_CODE => Some(Self::Bottom),
            _ => None,
        }
    }

    /// Staged control code of this effect.
    #[must_use]
    pub const fn code(self) -> u32 {
        match self {
            Self::Top => WAIT_TOP_EFFECT_CODE,
            Self::Bottom => WAIT_BOTTOM_EFFECT_CODE,
        }
    }

    /// Note-effect layer in the Playing renderers (`flag + 1`, files
    /// `0x4e792b`/`0x4ee6db`/`0x4f2a9b`). The layer is a pure pin; no
    /// Playing pixel path consumes it yet.
    #[must_use]
    pub const fn note_layer(self) -> u8 {
        match self {
            Self::Top => 1,
            Self::Bottom => 2,
        }
    }
}

/// Top/bottom effect button codes from `STATE_WAITING` (`ControlList`
/// names `Wait_Btn_EffectTop/Bottom`).
pub const WAIT_TOP_EFFECT_CODE: u32 = 0x1620_1020;
pub const WAIT_BOTTOM_EFFECT_CODE: u32 = 0x1620_1021;

/// Staged control ids of the two effect toggles.
const WAIT_EFFECT_IDS: [&str; 2] = [
    "IDC_BUTTON_SWAIT_TOPEFFECT",
    "IDC_BUTTON_SWAIT_BOTTOMEFFECT",
];

/// Destination of the next outgoing Waiting chat send, picked by the
/// four `STATE_WAITING` buttons `IDC_BUTTON_SWAIT_CHAT_ALL/FRIEND/GUILD/
/// WHISPER` (`0x1620100E..11`). `FUN_004b7c60` lights exactly one tab
/// through `FUN_0048c810`; ALL/FRIEND/GUILD zero the outgoing-mode word
/// `+0x298`, and WHISPER clears the 256-byte draft at `+0x18c` and posts
/// a local nickname prompt (files `0xb7d73`-`0xb7e24`). The send path
/// `FUN_004b8d00` reads `+0x298` and uses the whisper target only for
/// mode 3. No incoming row class is filtered (`FUN_004bb6c0`).
///
/// OPEN: the exact `+0x298` values written for FRIEND and GUILD are not
/// pinned. They stay distinct modes here; the room-chat send is their
/// stand-in until a tapped send body names their addressee.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChatSendMode {
    /// Room chat (`0x1620100E`), also the Waiting setup default.
    #[default]
    Room,
    /// Friend chat (`0x1620100F`); exact mode word OPEN.
    Friend,
    /// Guild chat (`0x16201010`); exact mode word OPEN.
    Guild,
    /// Whisper chat (`0x16201011`); clears the draft and opens the
    /// local nickname prompt.
    Whisper,
}

impl ChatSendMode {
    /// Send mode selected by one staged tab code (`None` otherwise).
    #[must_use]
    pub const fn from_code(code: u32) -> Option<Self> {
        match code {
            0x1620_100E => Some(Self::Room),
            0x1620_100F => Some(Self::Friend),
            0x1620_1010 => Some(Self::Guild),
            0x1620_1011 => Some(Self::Whisper),
            _ => None,
        }
    }

    /// Staged tab code of this send mode.
    #[must_use]
    pub const fn code(self) -> u32 {
        match self {
            Self::Room => 0x1620_100E,
            Self::Friend => 0x1620_100F,
            Self::Guild => 0x1620_1010,
            Self::Whisper => 0x1620_1011,
        }
    }
}

/// Difficulty and speed behind the `LEVEL` badge: the two bytes the
/// exe's frame formula reads (`0x7789e7` difficulty, `0x7789e9`
/// speed, struct `0x7789d8`).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaitingLevel {
    /// Difficulty code (`Difficulty::from_code`).
    pub difficulty: u8,
    /// Speed code (`GameSpeed::from_code`).
    pub speed: u8,
    /// EX chart level of the named song, when the catalog stages one.
    pub ex_chart_level: Option<u16>,
}

impl WaitingLevel {
    /// Whether the named chart selects the MX family: the exe adds
    /// `0x30` only for difficulty 0 (EX) with a level word above 3
    /// (files `0x4b3372`-`0x4b33b7`). Other charts keep their family.
    #[must_use]
    pub fn uses_mx_family(self) -> bool {
        self.difficulty == 0 && self.ex_chart_level.is_some_and(|level| level > 3)
    }
}

/// Full-canvas sheet behind the Waiting seats. `State_Waiting.ojs`
/// carries two 800x600 records: record 0 is the eight-card grid, record
/// 1 the two-card VS sheet (decoded from the pinned Interface archive).
/// The exe's image control sets one record; stacking both is what paints
/// the VS sheet over the top cards in the 0.749 A/B.
const WAITING_BACKDROP_SPRITE: &str = "State_Waiting.ojs";
const WAITING_PLAIN_RECORD: usize = 0;
const WAITING_VERSUS_RECORD: usize = 1;

/// Waiting select-overlay controls from `State_Waiting` (`ControlList`
/// codes, paired to `State_Waiting.bnd` by ordinal). The exe resets all
/// of them to frame 0 at base-ready: popup `0x16500074`, other-show
/// `0x16500073`, wait-text `0x16500067`, its animation `0x16500068`, and
/// the orange select arrow `0x16500070` (waiting setup `0x4aac80`,
/// state update `0x4ae350`, MUSELECT handler `0x4ac280`). Only the
/// role-2 (Challenger) branch arms the popup.
const WAITING_SELECT_OVERLAY_CODES: [u32; 5] = [
    0x1650_0074,
    0x1650_0073,
    0x1650_0067,
    0x1650_0068,
    0x1650_0070,
];

/// Paint the one backdrop record the exe's image control selected.
/// Bound staging puts the full-canvas placement first, so this paints
/// before the remaining scene figures; the generic pass below skips it.
fn paint_waiting_backdrop(frame: &mut Frame<'_>, art: &SceneArt, role: MemberRole) {
    let Some(placed) = art
        .placements
        .iter()
        .find(|placed| placed.sprite.as_deref() == Some(WAITING_BACKDROP_SPRITE))
    else {
        return;
    };
    let record = if matches!(role, MemberRole::Champion | MemberRole::Challenger) {
        WAITING_VERSUS_RECORD
    } else {
        WAITING_PLAIN_RECORD
    };
    let shares_body = shared_sprite_names(&art.placements).contains(WAITING_BACKDROP_SPRITE);
    paint_placement_layer(frame, placed, &art.figures, record, shares_body, None);
}

/// Paint staged waiting art (team buttons, avatar covers) with the
/// live seats, ready dots, and pinned captions on top: staged
/// placements anchor every region (covers, team grid, READY, skills,
/// counts, map, BPM, speed, music, wins), while the flat fallback
/// below keeps the invented grid. Without staged cover placements
/// the legacy rows keep their slot so the bare scene still reads.
///
/// `confirm_armed` is the local player's ready/start request standing:
/// the role-owned confirm body then paints its armed record instead of
/// its rest record (see [`paint_waiting_confirm_face`]).
/// `worn_figures_staged` suppresses the baked sketch of
/// `Wait_Cover_Avatar.ojs`; the 7.55 capture shows item-composed
/// figures instead of that placeholder (issue #336).
///
/// `member_role` mirrors the exe's word at VA `0x77ee86` (D10). At a
/// normal base-ready room the word is 3 (Spectator — live winedbg read
/// 2026-11-18, `~/scratch/p343-wine-role4`), so the image control paints
/// only record 0 of `State_Waiting.ojs` (the eight light-blue cards)
/// and none of the Challenger-only select overlay. Champion/Challenger
/// (1/2) select record 1, the VS sheet; only Challenger arms the popup.
pub fn paint_waiting_scene(
    frame: &mut Frame<'_>,
    room: &JoinedRoom,
    art: &SceneArt,
    captions: &WaitingCaptions<'_>,
    confirm_armed: bool,
    worn_figures_staged: bool,
    member_role: MemberRole,
) {
    paint_waiting_scene_with_confirm(
        frame,
        room,
        art,
        captions,
        WaitingConfirmState::new(None, confirm_armed),
        worn_figures_staged,
        member_role,
    );
}

/// Role and press state of the local seat's Waiting confirm control.
///
/// `announced_master_id` is the 3007 handoff seat, when one stands;
/// `None` leaves the `+0x30` role word to the snapshot's local master
/// flag (docs/relay.md §10). `armed` is the request standing behind the
/// pressed record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaitingConfirmState {
    announced_master_id: Option<u8>,
    armed: bool,
}

impl WaitingConfirmState {
    /// Pair the 3007 handoff (if one stands) with the local request's
    /// face. `None` makes the painter read the snapshot's master flag.
    #[must_use]
    pub const fn new(announced_master_id: Option<u8>, armed: bool) -> Self {
        Self {
            announced_master_id,
            armed,
        }
    }
}

/// The exe's local master word (`0x77cd30`) selects START, the enabled
/// skill arrows and the master seat emblem; the guest arm selects
/// READY and the gray covers (`FUN_004ae350`, file `0xe38e`;
/// `FUN_004b4a00`, file `0xb4a00`; `FUN_004b4d30`, file `0xb4d30`).
/// A joined-room snapshot carries that word as the local seat's
/// `RoomMember.master`; a 3007 promotion names the announced seat in
/// `FUN_004b4d30`'s handoff arm (files `0x15d888`-`0x15d8d3`). The
/// handoff id wins over stale member rows; without one, the local
/// snapshot's master flag wins. When no seat claims master, keep the
/// seat-0 default for rooms staged without member rows.
#[must_use]
pub(crate) fn waiting_local_is_master(room: &JoinedRoom, announced_seat_id: Option<u8>) -> bool {
    if let Some(master_id) = announced_seat_id {
        return room.member_id == master_id;
    }
    let master_claimed = room
        .slots
        .iter()
        .any(|slot| slot.member.as_ref().is_some_and(|member| member.master));
    let Some(local) = room
        .slots
        .iter()
        .find(|slot| slot.index == room.member_id)
        .and_then(|slot| slot.member.as_ref())
    else {
        return room.member_id == 0;
    };
    if master_claimed {
        local.master
    } else {
        room.member_id == 0
    }
}

/// Paint one Waiting frame with the exe's announced master seat.
/// Callers without a live room use [`paint_waiting_scene`] and its
/// seat-0 default.
pub fn paint_waiting_scene_with_confirm(
    frame: &mut Frame<'_>,
    room: &JoinedRoom,
    art: &SceneArt,
    captions: &WaitingCaptions<'_>,
    confirm: WaitingConfirmState,
    worn_figures_staged: bool,
    member_role: MemberRole,
) {
    let seats = staged_seats(
        room,
        captions.local_name,
        captions.local_download_badge_armed,
    );
    let is_room_master = waiting_local_is_master(room, confirm.announced_master_id);
    paint_waiting_backdrop(frame, art, member_role);
    // The Waiting role arms make kept controls visible with one
    // record (frame arg 1 -> record 0; `FUN_004ae350` /
    // `FUN_004b4a00` / `FUN_004b4d30`). OPEN: the per-control frame
    // setter for every remaining kept body (for example the seat cover
    // placeholder and `Wait_Map.ojs`) is not all statically pinned;
    // the matched Waiting captures pin their visible rest art, so the
    // scene owner keeps the pre-change record 0 for admitted controls.
    // Every withheld control stays out.
    art.paint_backdrop_live_selected(
        frame,
        Screen::Waiting,
        |placed| {
            placed.sprite.as_deref() != Some(WAITING_BACKDROP_SPRITE)
            && waiting_seat_clone_live(placed, &seats)
            // The team plate's frame owner is the marks pass below:
            // the exe image control paints one team frame, never the
            // layer-0 base under it (team A's red band would leak
            // above every other team's plate).
            && placed.sprite.as_deref() != Some(SeatIndicator::TeamPlate.sprite())
            // Team buttons likewise paint only in the marks pass:
            // entry frame-resets all eight (`FUN_004ae350` calls
            // `FUN_0042f870(0, 0)`, a no-op record publish), so the
            // seven unlit tiles keep the backdrop sheet's baked faces
            // and only the lit tile paints (`FUN_004b06a0` entry
            // highlight, `FUN_0048c810` press mapper) — see
            // `paint_waiting_team_highlight`.
            && !WAITING_TEAM_IDS.contains(&placed.id.as_str())
            && waiting_control_armed_for_role(&placed.id, is_room_master)
            && !waiting_paints_one_record(&placed.id)
            && !(captions.channel_family.is_some() && placed.id == WAITING_CHANNEL_CATEGORY_ID)
            && !waiting_inactive_overlay_hidden_by_role(&placed.id, member_role)
            && !waiting_header_chip_hidden(&placed.id)
            && !(placed.sprite.as_deref() == Some(WAIT_COVER_SPRITE)
                && (worn_figures_staged
                    || WAITING_COVER_IDS
                        .iter()
                        .position(|id| *id == placed.id)
                        .and_then(|i| seats.get(i))
                        .is_none_or(|seat| !seat.present)))
            && !(member_role != MemberRole::Challenger
                && WAITING_SELECT_OVERLAY_CODES.contains(&placed.code))
        },
        |_| Some(0),
    );
    // The confirm face keeps the backdrop's stacking slot: it painted in
    // the backdrop pass before it selected its own record.
    paint_waiting_confirm_face(frame, art, is_room_master, confirm.armed);
    paint_waiting_seat_marks(frame, &seats, art);
    paint_waiting_stamp(frame, art, captions.wait_stamp_lit);
    if waiting_has_staged_covers(&art.placements) {
        paint_waiting_staged(frame, room, art, captions, is_room_master);
    } else {
        paint_waiting_rows(frame, room);
    }
    paint_waiting_guest_skill_covers(frame, art, is_room_master, guest_skill_selected(captions));
    paint_waiting_back_rest(frame, art);
    // The quiesced pair pins the border records for an arena-0 room;
    // a named arena keeps the toggle records (next evidence step:
    // capture the animation in a named-arena room).
    paint_waiting_random_effect_borders(
        frame,
        art,
        captions.local_random_selection && room.arena == 0,
    );
}

/// Whether a Waiting control paints one selected record instead of its
/// staged layer stack, so the rest stack leaves it out: the `LEVEL`
/// badge ([`paint_waiting_level_badge`]), the role-owned confirm
/// body ([`paint_waiting_confirm_face`]), and the five top-bar number
/// wells ([`paint_waiting_header_numbers`]). The exe's image control
/// draws the one frame its setter staged (`docs/ui-draw.md` steps 3-6;
/// a frame swap never stacks frames), so stacking the badge's 60
/// frames would paint the last one (`MXR`), stacking the confirm body's
/// 3 frames would paint its armed face forever, and stacking
/// `Wait_RoomNumber`'s ten glyphs would show `99`/`999`.
fn waiting_paints_one_record(id: &str) -> bool {
    id == WAITING_LEVEL_ID
        || id == WAITING_SPEED_NUM_ID
        || id == WAITING_RANDMAP_ID
        || WAITING_SPEED_ARROW_IDS.contains(&id)
        || id == waiting_confirm_control_id(true)
        || id == waiting_confirm_control_id(false)
        || WAITING_CHANNEL_NUMBER_IDS.contains(&id)
        || WAITING_ROOM_NUMBER_IDS.contains(&id)
        || WAIT_EFFECT_IDS.contains(&id)
        || id == WAITING_MUSELECT_ID
        || WAIT_CHAT_TAB_IDS.contains(&id)
        || WAIT_MESSENGER_LAMP_IDS.contains(&id)
        || WAIT_STAMP_IDS.contains(&id)
        || WAITING_SKILL_COVER_IDS.contains(&id)
        || id == WAITING_BACK_ID
}

/// Header class chips have no staged wire source. The p343 matched exe
/// base frame leaves both wells at the sheet's baked art; stacking the
/// `Wait_Premium.ojs` and `Wait_FreeUser.ojs` layers paints captions
/// the exe does not show. No field arms them in the 3003 snapshot, so
/// they stay out until a pinned source stages one.
fn waiting_header_chip_hidden(id: &str) -> bool {
    matches!(id, "IDC_IMAGE_SWAIT_SKILLSHOW" | "IDC_IMAGE_SWAIT_FREEUSER")
}

/// Record index of the armed confirm face: the third record of
/// `Wait_Start.ojs`/`Wait_Ready.ojs` (both carry 3 raw 142x37 records).
/// The exe's kind-`0x2000` dispatch arm (file `0x4f6b7c`, reached from
/// the press setter `0x4f72b0`) sets absolute frame 3 when the control's
/// press state word is non-zero, and frames are 1-based
/// (`docs/room-enums.md:145`: frame n paints record n-1).
const WAITING_CONFIRM_ARMED_RECORD: usize = 2;

/// Paint the role-owned Waiting confirm body: exactly one record, its
/// rest record (index 0, the dim face) or the armed record
/// ([`WAITING_CONFIRM_ARMED_RECORD`]) while the local request stands.
///
/// The exe arms this face through the control's press state word
/// `[ctrl+0x60]`: the START click handler sets it (VA `0x4b22d0`, file
/// `0xb237d`) and the read-back arm of the same handler only re-arms a
/// cleared control (file `0xb242f`); the seat-ready update arms it while
/// the local ready byte stands and clears it with an explicit rest frame
/// (VA `0x4b5850`, file `0xb590b`-`0xb594f`). A body without a third
/// record (no pressed art staged) keeps its rest record, never a
/// stand-in paint.
fn paint_waiting_confirm_face(
    frame: &mut Frame<'_>,
    art: &SceneArt,
    is_room_master: bool,
    armed: bool,
) {
    let confirm_id = waiting_confirm_control_id(is_room_master);
    let Some(placement) = art.placements.iter().find(|placed| placed.id == confirm_id) else {
        return;
    };
    let shared = shared_sprite_names(&art.placements);
    let shares_body = placement
        .sprite
        .as_deref()
        .is_some_and(|sprite| shared.contains(sprite));
    let pressed_record_staged = placement
        .sprite
        .as_ref()
        .and_then(|sprite| art.figures.get(sprite))
        .is_some_and(|figure| figure.layer(WAITING_CONFIRM_ARMED_RECORD).is_some());
    let record = if armed && pressed_record_staged {
        WAITING_CONFIRM_ARMED_RECORD
    } else {
        0
    };
    paint_placement_layer(frame, placement, &art.figures, record, shares_body, None);
}

/// The Waiting confirm control the local role owns
/// (`docs/room-enums.md` "Waiting master gate"): the master arm enables
/// `START 0x16202012` (file `0xae3d3`) and the non-master arm enables
/// `READY 0x16202013` (file `0xae835`), so the same staged rect fires a
/// different request per role (`ScreenGame::press_kind_at`).
#[must_use]
pub const fn waiting_confirm_control_id(is_room_master: bool) -> &'static str {
    if is_room_master {
        "IDC_BUTTON_SWAIT_START"
    } else {
        "IDC_BUTTON_SWAIT_READY"
    }
}

/// Whether the Waiting setup arms one staged control for this role.
///
/// The exe swaps role-paired controls in its Waiting dialog setup (func
/// file `0xae350`; the `+0x30` local flag read at file `0xae38e` picks
/// the arm):
///
/// - master arm — enables `START 0x16202012` (file `0xae3d3`), disables
///   `READY 0x16202013` (file `0xae3ff` plus the frame reset through VA
///   `0x42f870`), and frame-resets both inactive-dress overlays
///   (`READYBUTTEONINACTIVE 0x1650006e` fetch file `0xae796`,
///   `SPEEDBUTTEONINACTIVE 0x1650006f` fetch file `0xae7cb`; reset at
///   file `0xae7c6`/`0xae7fb`);
/// - non-master arm (file `0xae805`) — enables READY (file `0xae835`),
///   disables START (file `0xae859`), and leaves the inactive overlays
///   untouched.
///
/// `MASTER_SKILLSEL`/`SKILLSEL` carry the same pairing (ControlList
/// comments name them "when master" / "when not master"). Disable-vs-hide
/// stays OPEN (a frame reset paints nothing, so this shell hides); when a
/// guest shows the inactive overlays is OPEN too — the state-driven update
/// shows both while `[0x77ee86] == 3` (file `0xaec29`), and the word's
/// meaning has no pin yet. Next evidence step: pin `[0x77ee86]` (the room
/// or player state the guest overlay waits on) against a live capture.
///
/// The song rect at `.bnd` rect 2 `(540,493)-(594,542)` is the third
/// role-swapped region: `IDC_BUTTON_SWAIT_MUSELECT 0x16200003`
/// (`Wait_MusicSelect.ojs`, the blue 곡선택 button) sits under its
/// `BPM` cover `IDC_IMAGE_SWAIT_COVERMUSIC 0x1650001d`
/// (`Wait_Cover_Music.ojs`, `.bnd` rect 28, authored over the button).
/// The owner decision (2026-11-16, ticket #278) sets this shell rule:
/// the host sees the button with no cover, a peer sees the cover with no
/// button. The exe display rule is OPEN — no qualified capture pins it
/// (`docs/room-enums.md` "The waiting song rect"; next evidence step is
/// a Wine/exe capture with a provenance manifest, gated by #240), so
/// this rule is the owner's call, not an exe reading.
/// `IDC_IMAGE_SWAIT_ALBUMMODE 0x1650001c` paints for no role; whether
/// an album-mode room arms it is OPEN. Click routing is untouched: the
/// host still opens the song dialog from this rect (dispatch case file
/// `0xb2622`), which is exe behavior, not a shell gap.
///
/// #765 extends the gate with the rest of the statically pinned set
/// (`FUN_004b4a00` evidence `ev_c5b7cdce…`, `FUN_004b4d30` evidence
/// `ev_1365b919…`): master arms MAPLEFT/RIGHT `0x1620000C/0D` and the
/// six `1/2/3SKILLLEFT/RIGHT 0x16200050..55`, and clears the three
/// skill-cover images `0x1650005B..5D`. The guest arm is conditional:
/// with no skill selection it disables the arrows and sets every cover
/// frame to 1; with a skill selected it arms the first two arrows and
/// uses cover frames 2 (first two) and 0 (third). The owned-item fill
/// stays OPEN (caption-sources OPEN 4), as does the exact display rule
/// for the song rect above. The disabled/hidden distinction stays a
/// shell rule: the exe writes an arm word and a frame, this painter
/// omits the body.
#[must_use]
pub(crate) fn waiting_control_armed_for_role(id: &str, is_room_master: bool) -> bool {
    match id {
        "IDC_BUTTON_SWAIT_START"
        | "IDC_BUTTON_SWAIT_MASTER_SKILLSEL"
        | "IDC_BUTTON_SWAIT_MAPLEFT"
        | "IDC_BUTTON_SWAIT_MAPRIGHT"
        | "IDC_BUTTON_SWAIT_1SKILLLEFT"
        | "IDC_BUTTON_SWAIT_1SKILLRIGHT"
        | "IDC_BUTTON_SWAIT_2SKILLLEFT"
        | "IDC_BUTTON_SWAIT_2SKILLRIGHT"
        | "IDC_BUTTON_SWAIT_3SKILLLEFT"
        | "IDC_BUTTON_SWAIT_3SKILLRIGHT" => is_room_master,
        "IDC_BUTTON_SWAIT_READY"
        | "IDC_BUTTON_SWAIT_SKILLSEL"
        | "IDC_IMAGE_SWAIT_READYBUTTEONINACTIVE"
        | "IDC_IMAGE_SWAIT_SPEEDBUTTEONINACTIVE"
        | "IDC_IMAGE_SWAIT_COVERMUSIC"
        | "IDC_IMAGE_SWAIT_COVERSKILLLEFT"
        | "IDC_IMAGE_SWAIT_COVERSKILLRIGHT"
        | "IDC_IMAGE_SWAIT_COVERSKILLSEL" => !is_room_master,
        "IDC_BUTTON_SWAIT_MUSELECT" => is_room_master,
        "IDC_IMAGE_SWAIT_ALBUMMODE" => false,
        _ => true,
    }
}

/// Seat avatar slot (`IDC_IMAGE_SWAIT_AVATAR`, code `0x1670002E`): a
/// spriteless `SET 0x0C` member whose rect is seat-relative (the seat
/// template's own origin), so the painter adds the seat parent's rect
/// origin — the same write-back the clone expansion applies to the
/// members that carry art.
pub(crate) const WAITING_AVATAR_SLOT_ID: &str = "IDC_IMAGE_SWAIT_AVATAR";

/// Native avatar slot of one seat: the spriteless template rect added
/// onto the seat parent's origin (the clone write-back rule), `None`
/// while either placement is unstaged — the slot then stays empty,
/// never a raw-rect paint at the frame corner.
#[must_use]
fn waiting_seat_slot_rect(placements: &[ScenePlacement], seat: usize) -> Option<Rect> {
    let slot = placements
        .iter()
        .find(|placed| placed.id == WAITING_AVATAR_SLOT_ID)
        .map(|placed| placed.rect)?;
    let parent = WAITING_SEAT_PARENT_IDS
        .get(seat)
        .and_then(|id| placements.iter().find(|placed| placed.id == *id))
        .map(|placed| placed.rect)?;
    Some(Rect {
        x: parent.x.saturating_add(slot.x),
        y: parent.y.saturating_add(slot.y),
        w: slot.w,
        h: slot.h,
    })
}

/// CAvatar origin offset under the seat avatar child
/// (`IDC_IMAGE_SWAIT_AVATAR`, child 2 of the seat control): the exe
/// origin writer `FUN_0052a6a0` (VA `0x52a6a0`, file `0x12a6a0`, REA
/// `ev_96ca1f226c6a451ce90b55c926ab735209c78a6e6e2e27e7377a957fbb918f18`)
/// stores `child_rect_origin - (0x5a, 0x3c)` into the origin words
/// `+0x1e4/+0x1e8` when the mode byte `0x7789e6` (`JoinedRoom.game_mode`)
/// is 0, and the same pair by default when it is 1. The mode-1
/// member-byte arms (`+4 == 0` → `(0x50, 0x32)`, `+4 == 3` →
/// `(0x60, 0x32)`) stay OPEN: the member-struct `+4` field source is
/// unpinned (next step: pin it from the 4007/3003 member decode into
/// the `0x77ee90` table). The paint (`FUN_0052b9b0`) blits each
/// selected part at this origin plus its record anchor, the `+1` x
/// term riding inside [`AvatarFigure::paint_at_stored_origin`].
/// Check: seat 1's slot `(179,55)` puts the default kit's first ink
/// (anchor `(128,81)`) at `(218,76)`, the 7.55 paired frame's pixel.
const WAITING_AVATAR_ORIGIN_OFFSET: (u32, u32) = (0x5a, 0x3c);

/// Paint one worn figure into one seat slot at the exe's stored
/// CAvatar origin ([`WAITING_AVATAR_ORIGIN_OFFSET`]): the shared
/// seat-slot path for the self and peer figures alike. There is no
/// centring in the exe path — the slot rect contributes its origin
/// minus the pinned offset, exactly as the playing seats store the
/// Map rect origin (`docs/playing-slot-chrome.md`).
fn paint_figure_in_seat_slot(
    frame: &mut Frame<'_>,
    figure: &AvatarFigure,
    slot: &Rect,
    now_ms: u64,
) {
    let scaled = scale_rect_to_frame(slot, frame.w, frame.h);
    let offset = scale_rect_to_frame(
        &Rect {
            x: 0,
            y: 0,
            w: WAITING_AVATAR_ORIGIN_OFFSET.0,
            h: WAITING_AVATAR_ORIGIN_OFFSET.1,
        },
        frame.w,
        frame.h,
    );
    let origin = (
        scaled
            .x
            .saturating_sub(i32::try_from(offset.w).unwrap_or(0)),
        scaled
            .y
            .saturating_sub(i32::try_from(offset.h).unwrap_or(0)),
    );
    figure.paint_at_stored_origin(frame, origin, frame.w, frame.h, now_ms);
}

/// Paint the local player's worn figure into their own seat's avatar
/// slot (seat 0, the `IDC_BUTTON_SWAIT_EXTEND1` instance the exe seats
/// the room host on). Thin wrapper over the shared seat-slot path.
pub fn paint_waiting_seat_avatar(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figure: Option<&AvatarFigure>,
    now_ms: u64,
) {
    paint_waiting_seat_avatar_at(frame, placements, figure, now_ms, 0);
}

/// Same self-figure fallback as [`paint_waiting_seat_avatar`], but at
/// the wire `member_id` cover (a guest is not necessarily seat 0).
pub fn paint_waiting_seat_avatar_at(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figure: Option<&AvatarFigure>,
    now_ms: u64,
    seat_index: usize,
) {
    let Some(figure) = figure else {
        return;
    };
    if let Some(slot) = waiting_seat_slot_rect(placements, seat_index) {
        paint_figure_in_seat_slot(frame, figure, &slot, now_ms);
    }
}

/// Paint each occupied seat's staged figure into its own avatar slot
/// through the same slot path as the local seat (seat-relative rect
/// plus the seat parent's origin). Vacant and locked seats keep their
/// bare plate even when a figure is staged; unstaged seats stay empty.
/// No template child ever paints at the raw rect: every figure goes
/// through its seat's parent offset.
pub fn paint_waiting_seat_avatars(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    room: &JoinedRoom,
    figures: &[Option<AvatarFigure>],
    now_ms: u64,
) {
    let seats = staged_seats(room, None, false);
    for (index, staged_figure) in figures.iter().enumerate() {
        if seats.get(index).is_none_or(|seat| !seat.present) {
            continue;
        }
        let (Some(figure), Some(slot)) = (
            staged_figure.as_ref(),
            waiting_seat_slot_rect(placements, index),
        ) else {
            continue;
        };
        paint_figure_in_seat_slot(frame, figure, &slot, now_ms);
    }
}

/// Seat-cover control ids in seat order (`COVERAVATAR1..8`, codes
/// `0x1650003D..44` → `.bnd` rects 60..67): each cover rect positions
/// its own seat, anchor-free bodies included (the placement lesson).
/// Seat-template TEXT child holding the member line (`0x1640002D`,
/// rect `(1,157,121,15)` in template space). The 7.55 pair inks it in
/// the team plate near the bottom of each seat; the cover-art rect is
/// the avatar body, not this caption's origin (#883).
pub(crate) const WAITING_AVATARINFO_ID: &str = "IDC_TEXT_SWAIT_AVATARINFO";

const WAITING_COVER_IDS: [&str; 8] = [
    "IDC_IMAGE_SWAIT_COVERAVATAR1",
    "IDC_IMAGE_SWAIT_COVERAVATAR2",
    "IDC_IMAGE_SWAIT_COVERAVATAR3",
    "IDC_IMAGE_SWAIT_COVERAVATAR4",
    "IDC_IMAGE_SWAIT_COVERAVATAR5",
    "IDC_IMAGE_SWAIT_COVERAVATAR6",
    "IDC_IMAGE_SWAIT_COVERAVATAR7",
    "IDC_IMAGE_SWAIT_COVERAVATAR8",
];
/// Team-button control ids in team order (`TEAMA..H`, codes
/// `0x16201004..0B` → `.bnd` rects 3..10).
pub(crate) const WAITING_TEAM_IDS: [&str; 8] = [
    "IDC_BUTTON_SWAIT_TEAMA",
    "IDC_BUTTON_SWAIT_TEAMB",
    "IDC_BUTTON_SWAIT_TEAMC",
    "IDC_BUTTON_SWAIT_TEAMD",
    "IDC_BUTTON_SWAIT_TEAME",
    "IDC_BUTTON_SWAIT_TEAMF",
    "IDC_BUTTON_SWAIT_TEAMG",
    "IDC_BUTTON_SWAIT_TEAMH",
];
/// Room-title text (`TEXT_SWAIT_ROOMNAME`, code `0x16400016` → rect 21).
pub(crate) const WAITING_ROOMNAME_ID: &str = "IDC_TEXT_SWAIT_ROOMNAME";
/// Selected-song text (`TEXT_SWAIT_MUSICNAME`, code `0x16400017` →
/// rect 22, top bar beside the title).
pub(crate) const WAITING_MUSICNAME_ID: &str = "IDC_TEXT_SWAIT_MUSICNAME";
/// First ink pixel inside a bound Waiting caption rect, in native
/// pixels. 7.55 Wine capture `~/scratch/ab-wait.png`: the `MUSICNAME`
/// rect starts `(573,15)` and its `디젤오 (O2Ver.1)[3K]` ink starts
/// `(579,22)`. The rect is still the `.bnd` pin; this is only the
/// GDI cell bearing our rasterizer must add so bare caption ink lands
/// where the exe's glyphs do (no shell scrim).
const WAITING_CAPTION_INK_BEARING: (i32, i32) = (6, 7);
/// Difficulty/speed badge art (`LEVEL`, code `0x1650001B` → rect 26
/// `(218,12)-(273,40)`, immediately left of the room title).
pub(crate) const WAITING_LEVEL_ID: &str = "IDC_IMAGE_SWAIT_LEVEL";
/// Champion win-count text (`TEXT_SWAIT_WINNERSCROE`, code `0x1640006D`
/// → rect 108, the Wins box inside the champion card).
pub(crate) const WAITING_WINNERSCORE_ID: &str = "IDC_TEXT_SWAIT_WINNERSCROE";
/// Scroll-speed value art (`SPEED_NUM`, code `0x16500066` → rect 101).
pub(crate) const WAITING_SPEED_NUM_ID: &str = "IDC_IMAGE_SWAIT_SPEED_NUM";
/// Big Random card (`RANDMAP`, code `0x1650004F` → rect 78). The exe's
/// rest frame is the `?` card; stacking every record shows a song cover
/// in its place (#884).
const WAITING_RANDMAP_ID: &str = "IDC_IMAGE_SWAIT_RANDMAP";
/// Scroll-speed arrow bodies (codes `0x16200064/65`): each holds a
/// bright rest record and a dark pressed record. The 7.55 oracle keeps
/// the bright one while idle (#883).
const WAITING_SPEED_ARROW_IDS: [&str; 2] = [
    "IDC_BUTTON_SWAIT_SPEED_LEFT",
    "IDC_BUTTON_SWAIT_SPEED_RIGHT",
];
/// Waiting BACK button (`0x16200002`, bind rect 1): the quiesced exe
/// paints its rest record, never the stacked pressed face.
const WAITING_BACK_ID: &str = "IDC_BUTTON_SWAIT_BACK";

/// Master-owned song-select button at `.bnd` rect 2. The exe's role
/// arms enable it in `FUN_004b4a00` (file `0xb4a00`); its quiesced
/// face is baked in the full-canvas sheet, like BACK's.
const WAITING_MUSELECT_ID: &str = "IDC_BUTTON_SWAIT_MUSELECT";

/// The guest's three gray skill covers (`0x1650005B..5D`, bind rects
/// 90..92). The guest arm of `FUN_004ae350` stages frame 1 on each.
const WAITING_SKILL_COVER_IDS: [&str; 3] = [
    "IDC_IMAGE_SWAIT_COVERSKILLLEFT",
    "IDC_IMAGE_SWAIT_COVERSKILLRIGHT",
    "IDC_IMAGE_SWAIT_COVERSKILLSEL",
];

/// The two inactive-dress overlays (`0x1650006E/6F`). The state-3
/// branch of the Waiting updater shows both; state 2 and the master
/// setup reset them to frame 0 (`docs/room-enums.md` §"Waiting master
/// gate", REA batch `ev_fb099d23…`).
const WAITING_INACTIVE_OVERLAY_IDS: [&str; 2] = [
    "IDC_IMAGE_SWAIT_READYBUTTEONINACTIVE",
    "IDC_IMAGE_SWAIT_SPEEDBUTTEONINACTIVE",
];

/// High-word caption of the local selection word (`FUN_004ad350`,
/// rdata `Random` string at file `0x2498a4`).
const WAITING_RANDOM_MAP_NAME: &str = "Random";

/// Skill-slot art ids top to bottom (`1/2/3SKILL`, codes
/// `0x16500058..5A` → rects 87..89, the X boxes of the SKILL panel).
pub(crate) const WAITING_SKILL_IDS: [&str; 3] = [
    "IDC_IMAGE_SWAIT_1SKILL",
    "IDC_IMAGE_SWAIT_2SKILL",
    "IDC_IMAGE_SWAIT_3SKILL",
];
/// Map-name text (`TEXT_SWAIT_MAPNAME`, code `0x16400018` →
/// rect 23: `(code & 0xFFF) − 1`, beside the title).
pub(crate) const WAITING_MAPNAME_ID: &str = "IDC_TEXT_SWAIT_MAPNAME";
/// BPM text (`TEXT_SWAIT_BPM`, code `0x16400069` → rect 104).
pub(crate) const WAITING_BPM_ID: &str = "IDC_TEXT_SWAIT_BPM";
/// Skill-count texts (`TEXT_SWAIT_1/2/3SKILLCOUNT`, codes
/// `0x1640005E..60` → rects 93..95, beside the X boxes).
pub(crate) const WAITING_SKILLCOUNT_IDS: [&str; 3] = [
    "IDC_TEXT_SWAIT_1SKILLCOUNT",
    "IDC_TEXT_SWAIT_2SKILLCOUNT",
    "IDC_TEXT_SWAIT_3SKILLCOUNT",
];

/// One staged seat view: the wire member plus the live flags that arm
/// its template bodies; the self seat carries no level (the wire sends
/// no self nickname or level — `self_seat` documents the local-only name).
pub(crate) struct StagedSeat {
    pub(crate) name: String,
    pub(crate) level: Option<i32>,
    pub(crate) team: u8,
    pub(crate) ready: bool,
    pub(crate) present: bool,
    pub(crate) locked: bool,
    /// `RoomMember.master`: the room creator's seat.
    pub(crate) master: bool,
    /// `RoomMember.playing_state` nonzero (the member is playing).
    pub(crate) playing: bool,
    /// The room names a song (`JoinedRoom.music_id` nonzero).
    /// The member reports `MusicState::Ready` (or the room names a song
    /// for a locally staged seat). An empty per-member music list alone
    /// must not paint the NoMusic body (#883).
    pub(crate) has_song: bool,
    /// S2C `4035` named this seat's member as downloading (#838). The
    /// boot-wave3 exe frames leave it dark on `4037`/`4039` progress.
    pub(crate) download_badge_armed: bool,
    /// Music-state 2 (`NoAccess`) arms the seat's NoGem plate
    /// (exe seat `+0x217c`, refresh slot 7).
    pub(crate) no_gem: bool,
    /// A nonzero free-pass word arms the PC-room badge
    /// (exe seat `+0x212c`, refresh slot 8).
    pub(crate) pc_room: bool,
    /// Mode byte `0x7789e6 == 1` (a Live room) hides the team plate:
    /// the applier writes frame arg 0 there (`FUN_0052a2b0`, file
    /// `0x12a2b0`). Carried as staged data so the painter's frame
    /// lookup stays a table read, not a mode branch.
    pub(crate) team_plate_hidden: bool,
}

/// Seat parents of the `SET 0x0C 0x00015000` seat template, in seat
/// order: `IDC_BUTTON_SWAIT_EXTEND1..8` (`0x16015022..29`) carry the
/// eight seat rects, and each one hosts one clone of the template's
/// 12 members (`docs/ui-loader.md` step 8: the group key is
/// `code & 0xFF000` = `0x15000`).
pub(crate) const WAITING_SEAT_PARENT_IDS: [&str; WAITING_SEATS] = [
    "IDC_BUTTON_SWAIT_EXTEND1",
    "IDC_BUTTON_SWAIT_EXTEND2",
    "IDC_BUTTON_SWAIT_EXTEND3",
    "IDC_BUTTON_SWAIT_EXTEND4",
    "IDC_BUTTON_SWAIT_EXTEND5",
    "IDC_BUTTON_SWAIT_EXTEND6",
    "IDC_BUTTON_SWAIT_EXTEND7",
    "IDC_BUTTON_SWAIT_EXTEND8",
];

/// A seat indicator body of the seat template and the live flag that
/// arms it. Bodies with no pinned flag stay dark (see
/// [`seat_indicator`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SeatIndicator {
    /// `Wait_ReadyWindow.ojs`: the seat's name plate, one frame per
    /// team colour (eight layers = teams A–H).
    TeamPlate,
    /// `Wait_BossMark.ojs`: the master's star.
    MasterStar,
    /// `Wait_ReadyText.ojs`: the ready plate.
    ReadyPlate,
    /// `Wait_NoMusicImage.ojs`: the room names no song yet.
    NoSong,
    /// `Wait_NoGemImage.ojs`: music-state 2, the song needs a gem.
    NoGem,
    /// `Wait_PCRoomMark.ojs`: a nonzero free-pass word.
    PCRoom,
    /// `Wait_Playing.ojs`: the member is playing.
    Playing,
    /// `Wait_Downloding.ojs`: the member is downloading the room song.
    DownloadingBadge,
    /// `Wait_Downloding_Bar.ojs`: the same member's download bar.
    DownloadingBar,
}

impl SeatIndicator {
    /// Body name of this indicator.
    const fn sprite(self) -> &'static str {
        match self {
            SeatIndicator::TeamPlate => "Wait_ReadyWindow.ojs",
            SeatIndicator::MasterStar => "Wait_BossMark.ojs",
            SeatIndicator::ReadyPlate => "Wait_ReadyText.ojs",
            SeatIndicator::NoSong => "Wait_NoMusicImage.ojs",
            SeatIndicator::NoGem => "Wait_NoGemImage.ojs",
            SeatIndicator::PCRoom => "Wait_PCRoomMark.ojs",
            SeatIndicator::Playing => "Wait_Playing.ojs",
            SeatIndicator::DownloadingBadge => "Wait_Downloding.ojs",
            SeatIndicator::DownloadingBar => "Wait_Downloding_Bar.ojs",
        }
    }

    /// Icon-control frame for this seat (frame *n* paints layer *n−1*;
    /// the setter clamps, see [`icon_frame_layer`]). The team plate's
    /// frame word is writer-pinned: the seat setter `FUN_0052abd0`
    /// (VA `0x52abd0`, file `0x12abd0`; REA `ev_1e2a3ce1…`) copies
    /// the stored team byte (wire value + 1, self word `0x77cd31` /
    /// peer seat `+0x31`, written by `FUN_004b5850` file `0xb5850` /
    /// `FUN_004af1e0`) into the seat control at `+0x88`, and the
    /// applier `FUN_0052a2b0` (file `0x12a2b0`; REA `ev_ee564ef6…`)
    /// writes that word as the child-0 frame arg while the mode
    /// byte `0x7789e6` is zero, else frame arg 0 (hidden). Every
    /// staged seat therefore carries the raw wire team and this
    /// lookup derives the stored byte once (`staged_derived_team`),
    /// for the own seat exactly as for peers.
    fn frame(self, seat: &StagedSeat) -> Option<u8> {
        if !seat.present {
            return None;
        }
        match self {
            SeatIndicator::TeamPlate => {
                (!seat.team_plate_hidden).then(|| staged_derived_team(seat.team))
            }
            SeatIndicator::MasterStar => seat.master.then_some(1),
            SeatIndicator::ReadyPlate => seat.ready.then_some(1),
            SeatIndicator::NoSong => (!seat.has_song).then_some(1),
            SeatIndicator::NoGem => seat.no_gem.then_some(1),
            SeatIndicator::PCRoom => seat.pc_room.then_some(1),
            SeatIndicator::Playing => seat.playing.then_some(1),
            SeatIndicator::DownloadingBadge | SeatIndicator::DownloadingBar => {
                seat.download_badge_armed.then_some(1)
            }
        }
    }
}

/// Indicator body behind one seat-template sprite name. The exe's
/// seat refresh (`FUN_004b2e30` -> `FUN_0052a2b0`, dossier
/// `ev_ee564ef6...`) stages the twelve authored children by index; the
/// child vector includes the two text/avatar children, so slots 7/8/11
/// are `Wait_NoGemImage.ojs`, `Wait_PCRoomMark.ojs` and
/// `Wait_Playing.ojs`. Slot 7 arms on `music_state == 2` (NoAccess),
/// slot 8 on a nonzero free-pass word, slot 11 on playing-state 1.
/// Bodies with no pinned flag return `None` and stay dark:
///
/// - `Waiting_P2P_Image.ojs` — P2P versus banner; needs the room's
///   venue class (OPEN).
/// - `Wait_ReadyWindow.ojs` team frames come from the authored team
///   plate (already staged by the cover painter), not this flag pass.
fn seat_indicator(sprite: &str) -> Option<SeatIndicator> {
    [
        SeatIndicator::TeamPlate,
        SeatIndicator::MasterStar,
        SeatIndicator::ReadyPlate,
        SeatIndicator::NoSong,
        SeatIndicator::NoGem,
        SeatIndicator::PCRoom,
        SeatIndicator::Playing,
        SeatIndicator::DownloadingBadge,
        SeatIndicator::DownloadingBar,
    ]
    .into_iter()
    .find(|indicator| indicator.sprite() == sprite)
}

/// Seat index owning one staged clone (`None` for other placements).
fn seat_clone_index(placed: &ScenePlacement) -> Option<usize> {
    if placed.role != PlacementRole::Clone {
        return None;
    }
    WAITING_SEAT_PARENT_IDS
        .iter()
        .position(|id| *id == placed.id)
}

/// Whether one seat-template clone reaches the frame: occupied seats
/// show the armed indicators, vacant and locked seats keep their bare
/// cover plate (the exe clones the template per seated player only).
fn waiting_seat_clone_live(placed: &ScenePlacement, seats: &[StagedSeat]) -> bool {
    let Some(index) = seat_clone_index(placed) else {
        return true;
    };
    let Some(seat) = seats.get(index) else {
        return false;
    };
    if !seat.present {
        return false;
    }
    let Some(indicator) = placed.sprite.as_deref().and_then(seat_indicator) else {
        return false;
    };
    indicator.frame(seat).is_some()
}

/// Exe anchor of the seat team/name plate, relative to its staged clone
/// rect. The paired frame `p559-badge-ab4/exe/.../member-downloading.png`
/// paints the plate at x=179..301, y=211..226; the `Interface1.opi`
/// clone `(179,55)+(0,134)` paints it at y=189, so the exe is 22 px
/// lower against the same body. No other seat indicator carries this
/// correction (ticket #842).
const SEAT_TEAM_PLATE_Y_OFFSET: i32 = 22;

/// Exe-corrected y offset of one indicator in the current frame: the
/// native pin scales with the frame like every other staged anchor.
#[must_use]
fn seat_mark_y_offset(indicator: SeatIndicator, frame: &Frame<'_>) -> i32 {
    match indicator {
        SeatIndicator::TeamPlate => {
            anchor_in_frame(0, SEAT_TEAM_PLATE_Y_OFFSET, frame.w, frame.h).1
        }
        _ => 0,
    }
}

/// Blit origin of one seat indicator: the staged clone rect plus its
/// sprite record anchor, with the exe's team-plate correction.
fn seat_mark_origin(
    indicator: SeatIndicator,
    dest: Rect,
    layer: &FigureLayer,
    frame: &Frame<'_>,
) -> (i32, i32) {
    (
        dest.x.saturating_add(layer.dx),
        dest.y
            .saturating_add(layer.dy)
            .saturating_add(seat_mark_y_offset(indicator, frame)),
    )
}

/// Paint every armed seat indicator at its clone rect with the seat's
/// frame. The clone base pass already painted frame 0 there, so this
/// pass owns the live frame; unarmed bodies were filtered out above.
pub(crate) fn paint_waiting_seat_marks(
    frame: &mut Frame<'_>,
    seats: &[StagedSeat],
    art: &SceneArt,
) {
    for placed in &art.placements {
        let Some(index) = seat_clone_index(placed) else {
            continue;
        };
        let Some(seat) = seats.get(index) else {
            continue;
        };
        let Some(indicator) = placed.sprite.as_deref().and_then(seat_indicator) else {
            continue;
        };
        let (Some(figure_name), Some(icon_frame)) =
            (placed.sprite.as_deref(), indicator.frame(seat))
        else {
            continue;
        };
        let Some(figure) = art.figures.get(figure_name) else {
            continue;
        };
        let Some(layer) = icon_frame_layer(icon_frame, figure.len()).and_then(|i| figure.layer(i))
        else {
            continue;
        };
        let dest = scale_rect_to_frame(&placed.rect, frame.w, frame.h);
        let (x, y) = seat_mark_origin(indicator, dest, layer, frame);
        blit_rgb555(frame, &layer.image.view(), x, y, Some(layer.colorkey));
    }
}

/// A seated member counts as having the room song when their music
/// state reports `Ready`. The 7.55 pair shows a clean blue card for a
/// member with `music_state=0` and an empty per-member music list; the
/// old `music_ids` test painted the NoMusic overlay over the figure.
/// The exact NoMusic writer stays OPEN (`docs/waiting-chrome.md`).
fn member_has_room_song(member: &o2jam_net::RoomMember) -> bool {
    member.music_state == o2jam_net::MusicState::Ready.code()
}

/// Wire `music-state=2` is the exe's NoGem marker (`FUN_004b2e30`
/// refresh slot 7, seat `+0x217c`).
fn is_no_gem(member: &o2jam_net::RoomMember) -> bool {
    member.music_state == o2jam_net::MusicState::NoAccess.code()
}

/// Staged seats in cover order: wire slot `i` owns cover `i`, and our
/// own seat owns cover `member_id` when the 3003 snapshot does not
/// list it. Every seat stages the raw wire team byte; the team
/// plate's stored byte is derived once, in `SeatIndicator::frame`
/// (writer `FUN_0052abd0`/`FUN_0052a2b0`), including for the own
/// seat — staging the derived byte there double-incremented it.
/// The p343 matched capture pins both covers: the slot-0 master
/// (star, PC, READY) on the left cover, the guest on the next one.
/// `local_download_badge_armed` is the S2C `4035` paint arm (#838):
/// only the local seat may show the two download bodies. Pass `false`
/// for painters that do not read that arm.
pub(crate) fn staged_seats(
    room: &JoinedRoom,
    local_name: Option<&str>,
    local_download_badge_armed: bool,
) -> Vec<StagedSeat> {
    let own = usize::from(room.member_id);
    // Mode byte `0x7789e6` (`JoinedRoom.game_mode`): `1` (Live) hides
    // every seat's team plate in the applier `FUN_0052a2b0`.
    let team_plate_hidden = room.game_mode == o2jam_net::GameMode::Live.as_u8();
    let mut seats: Vec<StagedSeat> = (0..WAITING_SEATS).map(|_| empty_staged_seat()).collect();
    for slot in room.slots.iter() {
        let index = usize::from(slot.index);
        let Some(seat) = seats.get_mut(index) else {
            continue;
        };
        *seat = staged_slot_seat(slot);
        seat.team_plate_hidden = team_plate_hidden;
    }
    if seats.get(own).is_some_and(|seat| !seat.present) {
        let own_slot = room
            .slots
            .iter()
            .find(|slot| slot.index == room.member_id)
            .and_then(|slot| slot.member.as_ref());
        seats[own] = StagedSeat {
            name: local_name.unwrap_or("YOU").to_owned(),
            level: own_slot.map(|member| member.level),
            team: own_slot.map_or(room.team, |member| member.team),
            ready: own_slot.is_some_and(|member| member.ready),
            present: true,
            locked: false,
            master: own_slot.is_some_and(|member| member.master),
            playing: own_slot.is_some_and(|member| member.playing_state != 0),
            has_song: own_slot.is_some_and(member_has_room_song)
                || (own_slot.is_none() && room.music_id != 0),
            download_badge_armed: false,
            no_gem: own_slot.is_some_and(is_no_gem),
            pc_room: own_slot.is_some_and(|member| member.free_pass != 0),
            team_plate_hidden,
        };
    }
    if local_download_badge_armed {
        if let Some(local_seat) = seats.get_mut(own) {
            local_seat.download_badge_armed = true;
        }
    }
    seats
}

/// Staged view of one wire slot, including its own master flag.
fn staged_slot_seat(slot: &RoomSlot) -> StagedSeat {
    match &slot.member {
        Some(member) => StagedSeat {
            name: member.nickname.clone(),
            level: Some(member.level),
            team: member.team,
            ready: member.ready,
            present: true,
            locked: false,
            master: member.master,
            playing: member.playing_state != 0,
            has_song: member_has_room_song(member),
            download_badge_armed: false,
            no_gem: is_no_gem(member),
            pc_room: member.free_pass != 0,
            team_plate_hidden: false,
        },
        None if slot.state_code == RoomSlotState::Locked as i32 => StagedSeat {
            name: String::new(),
            level: None,
            team: 0,
            ready: false,
            present: false,
            locked: true,
            master: false,
            playing: false,
            has_song: false,
            download_badge_armed: false,
            no_gem: false,
            pc_room: false,
            team_plate_hidden: false,
        },
        None => empty_staged_seat(),
    }
}

/// Vacant staged seat.
fn empty_staged_seat() -> StagedSeat {
    StagedSeat {
        name: String::new(),
        level: None,
        team: 0,
        ready: false,
        present: false,
        locked: false,
        master: false,
        playing: false,
        has_song: false,
        download_badge_armed: false,
        no_gem: false,
        pc_room: false,
        team_plate_hidden: false,
    }
}

/// Member line the exe prints in one occupied seat's team plate.
/// `FUN_0052a7d0` (VA `0x52a7d0`, file `0x12a7d0`) formats
/// `"Lv:%2d %s"` (literal VA `0x64c764`) into the seat child, so the
/// exe text is `Lv: 9 name` with a width-2 level and no team letter,
/// role word or ready flag (fresh REA
/// `ev_4c6cda9a85e0fe7521017a6c75e1e8487de29e38f67ce794c3380de3c967646e`,
/// `ev_466e2530cb404e03299bae5315e00f394d79cfe1fc6dac9c33424f812b8ca937`).
/// A missing level keeps the shell's `-` placeholder.
#[must_use]
pub(crate) fn waiting_seat_caption(seat: &StagedSeat) -> String {
    let level = seat
        .level
        .map_or_else(|| " -".to_owned(), |level| format!("{level:>2}"));
    format!("Lv:{level} {}", seat.name)
}

/// Ink origin of one seat's `AVATARINFO` TEXT child: the template rect
/// plus its seat parent's origin. The measured GDI bearing of this cell
/// is `(+1,+4)` in the 7.55 pair (oracle crop: ink starts at `(39,216)`
/// for template `(1,157)` on parent `(37,55)`).
fn waiting_seat_text_origin(
    placements: &[ScenePlacement],
    seat: usize,
    frame: &Frame<'_>,
) -> Option<(i32, i32)> {
    let text = placements
        .iter()
        .find(|placed| placed.id == WAITING_AVATARINFO_ID)?;
    let parent_id = WAITING_SEAT_PARENT_IDS.get(seat)?;
    let parent = placements.iter().find(|placed| placed.id == *parent_id)?;
    let scaled = scale_rect_to_frame(
        &Rect {
            x: parent.rect.x.saturating_add(text.rect.x),
            y: parent.rect.y.saturating_add(text.rect.y),
            w: text.rect.w,
            h: text.rect.h,
        },
        frame.w,
        frame.h,
    );
    let bearing = anchor_in_frame(1, 4, frame.w, frame.h);
    Some((
        scaled.x.saturating_add(bearing.0),
        scaled.y.saturating_add(bearing.1),
    ))
}

/// Scaled frame origin of one waiting control (`None` while the staged
/// art names no such control — the exe leaves untouched icons alone).
pub(crate) fn waiting_bnd_origin(
    placements: &[ScenePlacement],
    id: &str,
    frame: &Frame<'_>,
) -> Option<(i32, i32)> {
    let placement = placements.iter().find(|placed| placed.id == id)?;
    let scaled = scale_rect_to_frame(&placement.rect, frame.w, frame.h);
    Some((scaled.x, scaled.y))
}

/// Scaled origin of a caption's first ink pixel: its bound rect origin
/// plus the reference-measured GDI cell bearing
/// ([`WAITING_CAPTION_INK_BEARING`]), both in frame pixels.
fn waiting_caption_ink_origin(
    placements: &[ScenePlacement],
    id: &str,
    frame: &Frame<'_>,
) -> Option<(i32, i32)> {
    let (rect_x, rect_y) = waiting_bnd_origin(placements, id, frame)?;
    let bearing = scale_rect_to_frame(
        &Rect {
            x: 0,
            y: 0,
            w: u32::try_from(WAITING_CAPTION_INK_BEARING.0).unwrap_or(0),
            h: u32::try_from(WAITING_CAPTION_INK_BEARING.1).unwrap_or(0),
        },
        frame.w,
        frame.h,
    );
    Some((
        rect_x.saturating_add(i32::try_from(bearing.w).unwrap_or(0)),
        rect_y.saturating_add(i32::try_from(bearing.h).unwrap_or(0)),
    ))
}

/// Ink one staged caption without any shell plate: the exe's captions
/// are transparent TEXT controls over their own art, so only glyphs
/// land in the rect ([`waiting_caption_ink_origin`]).
fn paint_waiting_bare_caption(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    id: &str,
    text: &str,
) {
    paint_waiting_bare_caption_ink(frame, placements, id, text, art_title_ink());
}

/// Ink one staged caption in an explicit tone (the random flag's
/// yellow), with no shell plate or other glyph decoration.
fn paint_waiting_bare_caption_ink(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    id: &str,
    text: &str,
    ink: u32,
) {
    if let Some((x, y)) = waiting_caption_ink_origin(placements, id, frame) {
        draw_text(frame, x, y, text, ink);
    }
}

/// True while one cover binds the staged cover body (or a
/// sprite-less slot, as in synthetic probes): any other body on the
/// cover id stays untouched, like the exe's unmatched icons.
fn cover_stages_body(placements: &[ScenePlacement], cover_id: &str) -> bool {
    placements
        .iter()
        .find(|placed| placed.id == cover_id)
        .is_none_or(|placed| {
            placed
                .sprite
                .as_deref()
                .is_none_or(|sprite| sprite == WAIT_COVER_SPRITE)
        })
}

/// True while staged art binds at least one seat cover: the staged
/// path anchors to verbatim `.bnd` rects, otherwise the legacy grid
/// keeps the bare scene readable.
fn waiting_has_staged_covers(placements: &[ScenePlacement]) -> bool {
    WAITING_COVER_IDS
        .iter()
        .any(|id| placements.iter().any(|placed| &placed.id == id))
}

/// Staged waiting regions, each at its verbatim `.bnd` rect: title,
/// the difficulty/speed badge, seat covers, team highlight, wins,
/// speed, skills, skill counts, map name, BPM, and song (the song
/// caption resolves through the staged catalog, `M{id}` while it
/// names no such song; the BPM caption resolves through its BPM
/// column, `-0-` on mismatch).
/// `INSTNAME` (`TEXT_SWAIT_INSTNAME`, `0x16400019`) stays unpainted:
/// zero code immediates name it (OPEN 1), so no shell source reaches
/// its rect. `NOTICE_TEXT`/`NOTICEBOARD` (`0x16500062/63`) stay
/// unpainted: the text body is imageless and its dialog `+0x46c`
/// fill is untraced (OPEN 2).
pub(crate) fn paint_waiting_staged(
    frame: &mut Frame<'_>,
    room: &JoinedRoom,
    art: &SceneArt,
    captions: &WaitingCaptions<'_>,
    is_room_master: bool,
) {
    let placements = &art.placements;
    match captions.notice {
        Some(notice) => paint_waiting_top_line(frame, notice, placements),
        None => paint_waiting_title(frame, room, placements),
    }
    paint_waiting_header_numbers(frame, art, captions.channel_number, captions.room_number);
    paint_waiting_channel_category(frame, art, captions.channel_family);
    paint_waiting_level_badge(frame, captions.level, captions.random, art);
    paint_waiting_covers(frame, room, placements, captions.local_name);
    paint_waiting_team_highlight(frame, room, art);
    // The quiesced arena-0 Random frame owns the two effect cards:
    // the exclusive toggle would paint the bottom card's magenta
    // rest record over the dim backdrop border the exe shows.
    if !(captions.local_random_selection && room.arena == 0) {
        paint_waiting_effect_toggle(frame, art, captions.effect);
    }
    paint_waiting_chat_tabs(frame, art, captions.chat_send_mode);
    paint_waiting_messenger_lamps(frame, art, captions.messenger_lamp_lit);
    paint_waiting_wins(frame, room, placements);
    let speed = captions.level.map_or(room.speed, |level| level.speed);
    paint_waiting_speed_art(frame, speed, art);
    paint_waiting_random_card(frame, art);
    if is_room_master {
        // The master owns MUSELECT (`FUN_004b4a00`, file `0xb4a00`),
        // but the quiesced exe frame shows its rest face: the body
        // stacks to the lit face when left in the generic pass.
        paint_waiting_baked_rest(frame, art, WAITING_MUSELECT_ID);
    }
    paint_waiting_random_effect_cards(frame, art, captions.local_random_selection);
    paint_waiting_speed_arrows(frame, art);
    paint_waiting_skills(frame, room, captions.skill_slots, placements);
    paint_waiting_skillcounts(
        frame,
        &captions.skill_counts,
        captions.skill_slots,
        placements,
    );
    paint_waiting_mapname(frame, room, placements, captions.local_random_selection);
    paint_waiting_bpm(frame, captions.song_bpm, placements);
    paint_waiting_music(frame, placements, captions.song, captions.random);
}

/// Top-left category plate (`IDC_IMAGE_SWAIT_CHCATEGORY`, code
/// `0x16500049`): one record, never the whole six-record stack.
/// `FUN_004bcaa0` (file `0xbcaa0`) sets frame `DAT_0076fc38 + 1`;
/// the global is the five-emblem family index written at file
/// `0x48e2fb`. The v13 pair clicks the EASY/H plate (family 2) and
/// the exe inks `사람손` (record 2), while the stack ended on the
/// last body. With no pick staged nothing is invented.
const WAITING_CHANNEL_CATEGORY_ID: &str = "IDC_IMAGE_SWAIT_CHCATEGORY";

fn paint_waiting_channel_category(
    frame: &mut Frame<'_>,
    art: &SceneArt,
    family: Option<WaitingChannelFamily>,
) {
    let Some(family) = family else {
        return;
    };
    paint_waiting_one_record(frame, art, WAITING_CHANNEL_CATEGORY_ID, family.record());
}

/// Top-bar digit wells: `IDC_IMAGE_SWAIT_CHNUM_10/01` show the one-
/// based channel number and `IDC_IMAGE_SWAIT_RMNUM_100/010/001` show
/// the joined room number. `Wait_RoomNumber.ojs` decodes ten glyph
/// layers in digit order, so each well paints exactly its own layer.
/// The values come from the accepted wire rows: 1003 `channel_id + 1`
/// (the same rule as the Channel dialog digits) and the 3002 room
/// number. An unstaged value leaves its well untouched.
const WAITING_CHANNEL_NUMBER_IDS: [&str; 2] =
    ["IDC_IMAGE_SWAIT_CHNUM_10", "IDC_IMAGE_SWAIT_CHNUM_01"];
const WAITING_ROOM_NUMBER_IDS: [&str; 3] = [
    "IDC_IMAGE_SWAIT_RMNUM_100",
    "IDC_IMAGE_SWAIT_RMNUM_010",
    "IDC_IMAGE_SWAIT_RMNUM_001",
];

/// Decimal digit of `value` at one weight (100, 10, or 1).
fn waiting_number_digit(value: u32, weight: u32) -> usize {
    usize::try_from(value / weight % 10).unwrap_or(0)
}

/// Paint one selected digit layer at its bound well.
fn paint_waiting_number_well(
    frame: &mut Frame<'_>,
    art: &SceneArt,
    id: &str,
    digit: usize,
    shares_body: bool,
) {
    let Some(placed) = art.placements.iter().find(|placed| placed.id == id) else {
        return;
    };
    paint_placement_layer(frame, placed, &art.figures, digit, shares_body, None);
}

/// Paint the five top-bar wells from the staged wire values. The body
/// is shared across the wells, so its rects (not its record anchors)
/// position each glyph ([`shared_sprite_names`]).
fn paint_waiting_header_numbers(
    frame: &mut Frame<'_>,
    art: &SceneArt,
    channel_number: Option<u16>,
    room_number: Option<i32>,
) {
    let shares_body = shared_sprite_names(&art.placements).contains("Wait_RoomNumber.ojs");
    if let Some(channel) = channel_number {
        let shown = u32::from(channel).saturating_add(1);
        for (id, weight) in WAITING_CHANNEL_NUMBER_IDS.iter().zip([10, 1]) {
            paint_waiting_number_well(
                frame,
                art,
                id,
                waiting_number_digit(shown, weight),
                shares_body,
            );
        }
    }
    if let Some(room) = room_number {
        let shown = u32::try_from(room.max(0)).unwrap_or(0);
        for (id, weight) in WAITING_ROOM_NUMBER_IDS.iter().zip([100, 10, 1]) {
            paint_waiting_number_well(
                frame,
                art,
                id,
                waiting_number_digit(shown, weight),
                shares_body,
            );
        }
    }
}

/// Room title at the `ROOMNAME` rect (top bar, rect 21).
pub(crate) fn paint_waiting_title(
    frame: &mut Frame<'_>,
    room: &JoinedRoom,
    placements: &[ScenePlacement],
) {
    paint_waiting_top_line(frame, &room.title, placements);
}

/// Text on the `ROOMNAME` line: the room title, or the standing notice
/// (the START gate's refusal, `docs/music-availability.md` §4a). The
/// exe sets that notice on its own box above the START control; the box
/// sheet is not pinned, so the pinned top-bar line stands in — the same
/// stand-in shape the song dialog's notice uses for its status line.
fn paint_waiting_top_line(frame: &mut Frame<'_>, text: &str, placements: &[ScenePlacement]) {
    // Bare glyphs at the shared caption bearing, like `MUSICNAME`
    // (#274): the exe TEXT control is transparent over the grey
    // title bar. The old room-detail line scrimmed a black plate
    // `(x-4, y-2, text_w+8, 9)` over it and inked at the raw origin.
    paint_waiting_bare_caption(frame, placements, WAITING_ROOMNAME_ID, text);
}

/// Speed cells per difficulty family in `Wait_Level.ojs` — the
/// `GameSpeed` chain 0..11 (`0.5`, `1`, `1.5`, ..., `6`, `R`), pinned
/// by the exe's `12*difficulty` term (file `0x4b33f4`) and by the
/// 60-frame body (5 families x 12 cells).
const WAITING_LEVEL_SPEEDS: usize = 12;

/// `Wait_Level.ojs` frame the badge paints: `12*difficulty + speed`,
/// plus the `0x30` MX family shift for an EX chart above level 3.
/// The exe stages `index + 1` and setter VA `0x42f870` subtracts the
/// one before its image lookup, so the staged layer is the plain
/// sum (files `0x4b33f4`-`0x4b3442`, `0x4b805a`-`0x4b80a0`).
/// A speed code past the 12 cells names no cell: `None` paints
/// nothing rather than a neighbouring speed, and a family past the
/// staged body stays empty for the same reason.
#[must_use]
pub(crate) fn waiting_level_layer(level: WaitingLevel) -> Option<usize> {
    let cell = usize::from(level.speed);
    (cell < WAITING_LEVEL_SPEEDS).then(|| {
        let family = usize::from(level.difficulty) * WAITING_LEVEL_SPEEDS;
        let mx_shift = if level.uses_mx_family() { 0x30 } else { 0 };
        family + cell + mx_shift
    })
}

/// `Wait_Level.ojs` AX-family base layer: `FUN_004b2e30` sets the
/// frame arg to `speed + 0x25` (files `0x4b33d4`-`0x4b33e9`), and the
/// setter `FUN_0042f870` draws record `frame - 1`, so the layer is
/// `speed + 0x24` (fresh REA
/// `ev_eae6f2283941df39fe44eac132aeee0102a4501c4013ab33332e1a974d34fc94`,
/// `ev_cc639d0f6c8ae855d7051a57eddd561a0858f445dc6a8082d8936be48d47d731`).
/// A variant-flagged song drops the difficulty family entirely: even
/// the MX shift is reset to zero when the flag stands.
const WAITING_LEVEL_AX_BASE: usize = 0x24;

/// Layer the badge paints for one level plus the song's random flag.
#[must_use]
pub(crate) fn waiting_badge_layer(level: WaitingLevel, random: bool) -> Option<usize> {
    if random {
        usize::from(level.speed)
            .checked_add(WAITING_LEVEL_AX_BASE)
            .filter(|cell| *cell < WAITING_LEVEL_AX_BASE + WAITING_LEVEL_SPEEDS)
    } else {
        waiting_level_layer(level)
    }
}

/// Difficulty/speed badge at the `LEVEL` rect (rect 26
/// `(218,12)-(273,40)`, immediately left of the room title): one
/// `Wait_Level.ojs` frame carrying the family letter and the speed
/// suffix (`EX1`, `NX2`, `HX5`; EX green, NX orange-yellow, HX red —
/// the body's own colours). The exe resets the control to no image
/// when no song stands (file `0x4ba88d`, setter arg 0), so a missing
/// level source paints nothing; `INSTNAME`-style stand-ins never
/// reach this rect.
///
/// The MX family shift for an EX chart above level 3 rides the catalog
/// word (`0x4b3372`-`0x4b33b7`, `+0x30`; #761). The AX family for a
/// flagged song id (`0x7789d8 & 0xf0000000`; #759) shifts by `+0x25`
/// with the yellow random caption. Both shifts live in
/// `waiting_badge_layer`; unresolved writers stay recorded in
/// `docs/caption-sources.md`.
fn paint_waiting_level_badge(
    frame: &mut Frame<'_>,
    level: Option<WaitingLevel>,
    random: bool,
    art: &SceneArt,
) {
    let Some(level) = level else {
        return;
    };
    let Some(layer) = waiting_badge_layer(level, random) else {
        return;
    };
    let Some(placed) = art
        .placements
        .iter()
        .find(|placed| placed.id == WAITING_LEVEL_ID)
    else {
        return;
    };
    let shared = shared_sprite_names(&art.placements);
    let shares_body = placed
        .sprite
        .as_deref()
        .is_some_and(|sprite| shared.contains(sprite));
    paint_placement_layer(frame, placed, &art.figures, layer, shares_body, None);
}

/// Seat lines at the cover rects (rects 60..67): champion names its
/// role and wins box, the challenger its role; empty covers stay
/// untouched so the staged empty panels show (reference bottom row).
/// Locked covers name `LOCK` (their art carries no lock body).
pub(crate) fn paint_waiting_covers(
    frame: &mut Frame<'_>,
    room: &JoinedRoom,
    placements: &[ScenePlacement],
    local_name: Option<&str>,
) {
    for (index, (cover_id, seat)) in WAITING_COVER_IDS
        .iter()
        .zip(staged_seats(room, local_name, false))
        .enumerate()
    {
        if !cover_stages_body(placements, cover_id) {
            continue;
        }
        let Some((x, y)) = waiting_bnd_origin(placements, cover_id, frame) else {
            continue;
        };
        let Some((text_x, text_y)) = waiting_seat_text_origin(placements, index, frame) else {
            continue;
        };
        if seat.locked {
            paint_room_detail_line(frame, text_x, text_y, "LOCK", art_title_ink());
        } else if seat.present {
            paint_room_detail_line(
                frame,
                text_x,
                text_y,
                &waiting_seat_caption(&seat),
                art_title_ink(),
            );
            paint_cover_ready_dot(frame, x, y, seat.ready);
        }
    }
}

/// Ready dot beside one cover line (the `Wait_ReadyText.ojs` plate is
/// staged art; the dot is the live flag, same inks as the lobby).
fn paint_cover_ready_dot(frame: &mut Frame<'_>, x: i32, y: i32, ready: bool) {
    fill_rect(
        frame,
        &Rect {
            x: x - 6,
            y,
            w: 3,
            h: 5,
        },
        ready_dot_color(ready),
    );
}

/// Record of `Wait_Team?.ojs` the lit team button paints. Entry
/// reset (`FUN_0042f870(0, 0)`) publishes no record, so unlit tiles
/// paint nothing; the entry highlight (`FUN_004b06a0` →
/// `FUN_0048c890(code, 1)` → `FUN_004f72b0(1)`) and the press mapper
/// (`FUN_0048c810`) light exactly one button, whose face is record 1
/// (the paired captures pin tile B pixel-exact to `Wait_TeamB.ojs`
/// record 1 and every unlit tile pixel-exact to the backdrop sheet).
const WAITING_TEAM_LIT_RECORD: usize = 1;

/// Paint the lit team button's face at its staged rect (rects 3..10):
/// exactly the room's own wire team, record
/// [`WAITING_TEAM_LIT_RECORD`] — entry lights it
/// (`FUN_004b06a0`, stored byte `DAT_0077cd31` = wire + 1) and a press
/// moves the light (`FUN_004b22d0` → `FUN_0048c810`, both gated and
/// send paths, either role). Unlit tiles paint nothing here; the
/// backdrop pass excludes every team button, so their baked sheet
/// faces show (both role branches of `FUN_004ae350` frame-reset all
/// eight on entry).
pub(crate) fn paint_waiting_team_highlight(
    frame: &mut Frame<'_>,
    room: &JoinedRoom,
    art: &SceneArt,
) {
    let index = usize::from(room.team);
    let (Some(button), Some(expected)) =
        (WAITING_TEAM_IDS.get(index), WAIT_TEAM_SPRITES.get(index))
    else {
        return;
    };
    let Some(placement) = art.placements.iter().find(|placed| &placed.id == button) else {
        return;
    };
    if placement.sprite.as_deref() != Some(*expected) {
        return;
    }
    let shared = shared_sprite_names(&art.placements);
    let shares_body = placement
        .sprite
        .as_deref()
        .is_some_and(|sprite| shared.contains(sprite));
    paint_placement_layer(
        frame,
        placement,
        &art.figures,
        WAITING_TEAM_LIT_RECORD,
        shares_body,
        None,
    );
}

/// Paint the two effect toggles as an exclusive pair: record 1 on the
/// selected control, record 0 on the other. The exe's toggle mapper
/// (`FUN_0048c810`) walks the two control codes and calls its frame
/// setter with 1 for the pressed one and 0 for the other; the Waiting
/// setup repeats the same selection from global `0x7789e0`
/// (`FUN_004ba6c0`, files `0x4ba929`-`0x4ba94b`).
fn paint_waiting_effect_toggle(frame: &mut Frame<'_>, art: &SceneArt, effect: WaitingEffect) {
    paint_waiting_toggle_group(frame, art, &WAIT_EFFECT_IDS, effect.code());
}

/// Chat-tab ids and messenger-lamp ids from the `STATE_WAITING` block
/// (`ControlList` codes `0x1620100E..11` and `0x1650006B/6C`).
const WAIT_CHAT_TAB_IDS: [&str; 4] = [
    "IDC_BUTTON_SWAIT_CHAT_ALL",
    "IDC_BUTTON_SWAIT_CHAT_FRIEND",
    "IDC_BUTTON_SWAIT_CHAT_GUILD",
    "IDC_BUTTON_SWAIT_CHAT_WHISPER",
];
const WAIT_MESSENGER_LAMP_IDS: [&str; 2] = [
    "IDC_IMAGE_SWAIT_MESSENGER_ALRAM",
    "IDC_IMAGE_SWAIT_MESSENGER_ALRAM1",
];
/// WAITING stamp bodies (`0x16500067/68`) from the `STATE_WAITING` block.
const WAIT_STAMP_IDS: [&str; 2] = ["IDC_IMAGE_SWAIT_WAITTEXTIMG", "IDC_IMAGE_SWAIT_WAITIMG_ANI"];

/// Paint one exclusive toggle group: record 1 on the selected code,
/// record 0 on every sibling. Both the effect pair and the four chat
/// tabs are staged through `FUN_0048c810`.
fn paint_waiting_toggle_group(
    frame: &mut Frame<'_>,
    art: &SceneArt,
    ids: &[&str],
    active_code: u32,
) {
    let shared = shared_sprite_names(&art.placements);
    for id in ids {
        let Some(placed) = art.placements.iter().find(|placed| placed.id == *id) else {
            continue;
        };
        let shares_body = placed
            .sprite
            .as_deref()
            .is_some_and(|sprite| shared.contains(sprite));
        let record = usize::from(placed.code == active_code);
        paint_placement_layer(frame, placed, &art.figures, record, shares_body, None);
    }
}

/// Paint the four chat tabs: the exe's toggle mapper lights only the
/// selected tab (`FUN_0048c810` with base `0x1620100e`, count 4).
fn paint_waiting_chat_tabs(frame: &mut Frame<'_>, art: &SceneArt, mode: ChatSendMode) {
    paint_waiting_toggle_group(frame, art, &WAIT_CHAT_TAB_IDS, mode.code());
}

/// Paint the two messenger lamps from one alert word. The exe starts
/// an 800 ms animation on both controls when the word is nonzero and
/// only calls the animation stopper when it is zero (`FUN_004c0690`,
/// file `0xc0690`, stopper `FUN_0042f4f0`, file `0x2f4f0`); the
/// quiesced pair shows no white popup at rest, so the lamps stay
/// hidden until an alert stands. The ON interval is pinned; the
/// individual animation frames stay OPEN.
fn paint_waiting_messenger_lamps(frame: &mut Frame<'_>, art: &SceneArt, lit: bool) {
    if !lit {
        return;
    }
    let shared = shared_sprite_names(&art.placements);
    for id in WAIT_MESSENGER_LAMP_IDS {
        let Some(placed) = art.placements.iter().find(|placed| placed.id == id) else {
            continue;
        };
        let shares_body = placed
            .sprite
            .as_deref()
            .is_some_and(|sprite| shared.contains(sprite));
        paint_placement_layer(frame, placed, &art.figures, 0, shares_body, None);
    }
}

/// Paint the armed WAITING stamp: the exe shows the wait-text image
/// and its animation control when another seat is playing, then clears
/// both through the 5-second updater (`FUN_004ba6c0` files
/// `0xba7b7`-`0xba89f`, `FUN_004b9dc0` files `0xba60e`-`0xba68a`).
/// Record 0 is a pinned stand-in for the animation's own frames; no
/// new frame sequence is invented.
fn paint_waiting_stamp(frame: &mut Frame<'_>, art: &SceneArt, lit: bool) {
    if !lit {
        return;
    }
    let shared = shared_sprite_names(&art.placements);
    for id in WAIT_STAMP_IDS {
        let Some(placed) = art.placements.iter().find(|placed| placed.id == id) else {
            continue;
        };
        let shares_body = placed
            .sprite
            .as_deref()
            .is_some_and(|sprite| shared.contains(sprite));
        paint_placement_layer(frame, placed, &art.figures, 0, shares_body, None);
    }
}

/// Champion win count at the `WINNERSCORE` rect (rect 108, the Wins
/// box): the wire streak only (`JoinedRoom.champion_streak`); past
/// it nothing paints (per-member tallies stay server-side).
pub(crate) fn paint_waiting_wins(
    frame: &mut Frame<'_>,
    room: &JoinedRoom,
    placements: &[ScenePlacement],
) {
    let Some(streak) = room.champion_streak else {
        return;
    };
    if room.champion.is_none() {
        return;
    }
    if let Some((x, y)) = waiting_bnd_origin(placements, WAITING_WINNERSCORE_ID, frame) {
        paint_room_detail_line(frame, x, y, &streak.to_string(), art_title_ink());
    }
}

/// Scroll-speed label at the `SPEED_NUM` rect (rect 101): the shared
/// `X0.5`..`XR` chain (`room-enums.md`, codes 0..11). The caller
/// supplies the pick-or-room speed so a staged pick survives the 4001
/// room echo (#535); the exe's chip carries its own plate, so the
/// caption inks bare glyphs at the reference bearing — no black box.
pub(crate) fn paint_waiting_speed(frame: &mut Frame<'_>, speed: u8, placements: &[ScenePlacement]) {
    paint_waiting_bare_caption(
        frame,
        placements,
        WAITING_SPEED_NUM_ID,
        &room_speed_label(speed),
    );
}

/// Paint the speed chip the way the exe's image control does: one
/// staged record, not the whole `Wait_Btn_Speed_Num.ojs` stack. The
/// quiesced 7.55 pair shows a single large `X1` (code 1); our stack
/// used to end on a green `?` over a small caption (#883). Without an
/// installed figure the bare GDI caption remains the fallback.
fn paint_waiting_speed_art(frame: &mut Frame<'_>, speed: u8, art: &SceneArt) {
    let Some(placed) = art
        .placements
        .iter()
        .find(|placed| placed.id == WAITING_SPEED_NUM_ID)
    else {
        return;
    };
    let record = usize::from(speed);
    let staged = placed
        .sprite
        .as_deref()
        .and_then(|sprite| art.figures.get(sprite))
        .is_some_and(|figure| figure.layer(record).is_some());
    if staged {
        let shares_body = shared_sprite_names(&art.placements)
            .contains(&placed.sprite.as_deref().unwrap_or_default());
        paint_placement_layer(frame, placed, &art.figures, record, shares_body, None);
    } else {
        paint_waiting_speed(frame, speed, &art.placements);
    }
}

/// The two spriteless mini-card controls and the bodies the exe
/// mounts on them (`FUN_004ad350`, file `0xad350`, strings at files
/// `0x24988c`/`0x249874`). The authored Waiting block names no
/// sprite for the controls; staging loads the bodies by name and
/// this painter inks them at the bound rects.
const WAITING_RANDOM_EFFECT_CARDS: [(&str, &str); 2] = [
    ("IDC_IMAGE_SWAIT_EFFECT_1", "Wait_Effect_Rand1.ojs"),
    ("IDC_IMAGE_SWAIT_EFFECT_2", "Wait_Effect_Rand2.ojs"),
];

/// Ink one `?` mini card per staged effect rect while the room song
/// carries the random flag. Each card uses the body its exe applier
/// mounts, so the second card keeps the dim border the animating
/// effect button cannot supply (#883/#884). With no staged body,
/// nothing is invented.
fn paint_waiting_random_effect_cards(frame: &mut Frame<'_>, art: &SceneArt, random: bool) {
    if !random {
        return;
    }
    for (id, sprite) in WAITING_RANDOM_EFFECT_CARDS {
        let Some(placed) = art.placements.iter().find(|placed| placed.id == id) else {
            continue;
        };
        let Some(donor) = art.figures.get(sprite).and_then(|figure| figure.layer(0)) else {
            continue;
        };
        let dest = scale_rect_to_frame(&placed.rect, frame.w, frame.h);
        blit_rgb555_scaled(frame, &donor.image.view(), &dest, Some(donor.colorkey));
    }
}

/// Paint the Random card's rest record instead of stacking all of its
/// records. The 7.55 oracle inks `?` on both cards; the old stack ended
/// on a song cover (#884).
fn paint_waiting_random_card(frame: &mut Frame<'_>, art: &SceneArt) {
    let Some(placed) = art
        .placements
        .iter()
        .find(|placed| placed.id == WAITING_RANDMAP_ID)
    else {
        return;
    };
    let shares_body = shared_sprite_names(&art.placements)
        .contains(&placed.sprite.as_deref().unwrap_or_default());
    paint_placement_layer(frame, placed, &art.figures, 0, shares_body, None);
}

/// Paint one staged record of a control instead of its whole stack.
/// The exe's image control paints the one frame its setter staged
/// (`docs/ui-draw.md` steps 3-6); a record past the body's end paints
/// nothing.
fn paint_waiting_one_record(frame: &mut Frame<'_>, art: &SceneArt, id: &str, record: usize) {
    let Some(placed) = art.placements.iter().find(|placed| placed.id == id) else {
        return;
    };
    let shares_body = placed
        .sprite
        .as_deref()
        .is_some_and(|sprite| shared_sprite_names(&art.placements).contains(sprite));
    paint_placement_layer(frame, placed, &art.figures, record, shares_body, None);
}

/// Whether one inactive dress overlay is reset for this role: state 2
/// and the master setup use frame 0, while state 3 shows both overlays.
fn waiting_inactive_overlay_hidden_by_role(id: &str, role: MemberRole) -> bool {
    role != MemberRole::Spectator && WAITING_INACTIVE_OVERLAY_IDS.contains(&id)
}

/// Guest skill-cover layers by selection arm, in
/// `WAITING_SKILL_COVER_IDS` order (`0x1650005B..5D`). `None` is the
/// writer's frame arg 0 (hidden). Frames are 1-based through
/// `FUN_0042f870`, so writer arg 1 is layer 0 and arg 2 is layer 1.
const GUEST_SKILL_COVER_LAYERS_WITHOUT_SELECTION: [Option<usize>; 3] = [Some(0), Some(0), Some(0)];
const GUEST_SKILL_COVER_LAYERS_WITH_SELECTION: [Option<usize>; 3] = [Some(1), Some(1), None];

/// Whether the guest arm takes its skill-selected branch. The writer
/// `FUN_004b4d30` (VA `0x4b4d30`, file `0xb4d30`; listing
/// `ev_3c07431c469a2cee76ffa3359bade88efe29c9b32958e866822318c97783e92d`)
/// reaches that branch only while the readiness word `0x778a5c` is
/// zero AND the first owned vector holds a record whose kind byte
/// is `8` (the super-manager ring). The scan (VA `0x4b4fc5` ..
/// `0x4b50b6`: vector header `0x77960c`, records of `0xc` bytes,
/// kind byte at `+0`) stops at the first kind-`8` record
/// (compare VA `0x4b50a8`); reaching the vector end without one
/// (compare VA `0x4b5097`; decision VA `0x4b5157` .. `0x4b5171`)
/// takes the no-selection branch. That branch's extra gate on the
/// dialog dword at object `+0x368` stays OPEN; the skill-selected
/// branch has no such gate.
#[must_use]
fn guest_skill_selected(captions: &WaitingCaptions<'_>) -> bool {
    captions.waiting_skill_word == 0
        && captions
            .skill_slots
            .is_some_and(WaitingSkillSlots::first_slot_has_super_manager_ring)
}

/// Stage the guest's three skill covers after the generic art pass:
/// the guest arm of `FUN_004ae350` sets frame 1 on each (REA batch
/// `ev_fb099d23…`). Writer-confirmed (2026-12-09 audit): the guest
/// arm `FUN_004b4d30` (VA `0x4b4d30`, file `0xb4d30`; REA batch
/// `ev_17aabdd8…`, branch pin `ev_87a8bffa…`) writes frame arg 1
/// through the setter `FUN_0042f870` on covers `0x1650005B..5D` in
/// its no-skill-selection branch, frame args 2 / 2 / 0 in its
/// skill-selected branch (see [`guest_skill_selected`]), and the
/// master arm `FUN_004b4a00` (file `0xb4a00`, same batch) writes
/// frame arg 0 (hidden) on the same three covers. Frames are
/// 1-based, so frame 1 is layer 0 and frame 2 is layer 1 — the
/// installed `Wait_Cover_SkillLeft/Right.ojs` layer 0 spans all
/// three arrow rows (34x114 at dy 204) while layer 1 covers rows
/// 2-3 only (dy 242), and `Wait_Cover_SkillSel.ojs` holds layer 0
/// alone; painting layer 1 in the no-selection arm left the sheet's
/// blue first row and the gold apply stack exposed against the
/// 7.55 pair. The two inactive overlays take frame 1 too, but
/// their bodies have one record only, so
/// `waiting_paints_one_record` leaves them unpainted for both
/// roles. The master arm clears the covers, so nothing is painted
/// there.
fn paint_waiting_guest_skill_covers(
    frame: &mut Frame<'_>,
    art: &SceneArt,
    is_room_master: bool,
    skill_selected: bool,
) {
    if is_room_master {
        return;
    }
    let layers = if skill_selected {
        GUEST_SKILL_COVER_LAYERS_WITH_SELECTION
    } else {
        GUEST_SKILL_COVER_LAYERS_WITHOUT_SELECTION
    };
    for (id, layer) in WAITING_SKILL_COVER_IDS.iter().zip(layers) {
        if let Some(layer) = layer {
            paint_waiting_one_record(frame, art, id, layer);
        }
    }
}

/// Paint the BACK button's quiesced face at bind rect 1 from the
/// sheet's baked record 0. The real `Wait_Back.ojs` records are both
/// bright blue; only the full-canvas sheet bakes the dark plate the exe
/// shows at rest (`~/scratch/paired-shots-v6/states/music-select/exe.png`,
/// crop `(711,569)-(794,593)`, matched to the installed sheet's bytes
/// within Wine's channel tolerance). The hot body's second record stays
/// staged for the click animation; no frame word selects either face.
fn paint_waiting_back_rest(frame: &mut Frame<'_>, art: &SceneArt) {
    paint_waiting_baked_rest(frame, art, WAITING_BACK_ID);
}

/// Paint one control's quiesced face from the full-canvas sheet at its
/// bound rect. The hot bodies of BACK and MUSELECT carry lit records
/// only; the baked sheet keeps the rest plate the exe shows.
fn paint_waiting_baked_rest(frame: &mut Frame<'_>, art: &SceneArt, id: &str) {
    let Some(control) = art.placements.iter().find(|placed| placed.id == id) else {
        return;
    };
    let Some(sheet) = art
        .placements
        .iter()
        .find(|placed| placed.sprite.as_deref() == Some(WAITING_BACKDROP_SPRITE))
    else {
        return;
    };
    let shares_body = shared_sprite_names(&art.placements).contains(WAITING_BACKDROP_SPRITE);
    paint_placement_layer(
        frame,
        sheet,
        &art.figures,
        WAITING_PLAIN_RECORD,
        shares_body,
        Some(control.rect),
    );
}

/// Paint the quiesced bright border on the first mini-card rect only.
/// The applier mounts its two Random bodies on the spriteless
/// `EFFECT_1/2` rects (`FUN_004ad350`, REA `ev_2cb3a3c4…`). Both
/// records of `Wait_Btn_EffectBottom.ojs` carry a magenta border, so
/// no frame of that body can make the exe's dim second border; the
/// dim border is the staged backdrop. The click animation stays OPEN.
fn paint_waiting_random_effect_borders(frame: &mut Frame<'_>, art: &SceneArt, local_random: bool) {
    if !local_random {
        return;
    }
    let Some(first) = WAIT_EFFECT_IDS.first() else {
        return;
    };
    paint_waiting_one_record(frame, art, first, 1);
}

/// Paint the two arrow bodies at their rest record. The generic stack
/// used to end on the dark pressed frame, dimming the whole SPEED
/// plate against the 7.55 pair (#883).
fn paint_waiting_speed_arrows(frame: &mut Frame<'_>, art: &SceneArt) {
    for id in WAITING_SPEED_ARROW_IDS {
        let Some(placed) = art.placements.iter().find(|placed| placed.id == id) else {
            continue;
        };
        let shares_body = shared_sprite_names(&art.placements)
            .contains(&placed.sprite.as_deref().unwrap_or_default());
        paint_placement_layer(frame, placed, &art.figures, 0, shares_body, None);
    }
}

/// One owned skill in a Waiting selector: kind byte at owned-vector
/// `+0`, id at `+4`, count at `+8` (stride `0xc`, handler
/// `FUN_004bb760`, evidence
/// `ev_826be8349ca6a899ad81a9c9c0825f83c0b58c0d5167e1e90b0a511a8a7af56a`).
///
/// The 2001 filler builds the record from the local item catalog, not
/// from the wire: the kind byte is `Itemdata_Korea.dat` row byte `+10`
/// and the record's list is chosen by row byte `+11`
/// (`FUN_0055a350` VA `0x55a350`, file `0x15a350`, evidence
/// `ev_92deb3c524c55a5963b50f188fed61d9591a8e13bf404bb4ff1d25b665f9a1db`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaitingSkillItem {
    /// Owned-item id the exe turns into the ring art (`+4`).
    pub id: i32,
    /// Owned-item count the exe prints at the `SKILLCOUNT` rect (`+8`).
    pub count: u32,
    /// Catalog ring kind the selector's readiness branch tests (`+0`);
    /// `8` is the super-manager ring.
    pub kind: u8,
}

impl WaitingSkillItem {
    /// One owned record as the exe's list holds it.
    #[must_use]
    pub const fn owned(id: i32, count: u32, kind: u8) -> Self {
        Self { id, count, kind }
    }
}

/// Catalog kind byte of the super-manager ring (`+0` of an owned
/// record, `FUN_004b4d30` scan, REA `ev_87a8bffa…`).
pub const SUPER_MANAGER_RING_KIND: u8 = 8;

/// Direction of one `1/2/3SKILLLEFT/RIGHT` press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitingSkillStep {
    /// LEFT: decrement with wrap to the last owned item.
    Previous,
    /// RIGHT: increment with wrap to the first owned item.
    Next,
}

/// Locally staged owned-skill selectors, one list per Waiting slot.
/// The exe fills the three owned vectors from the 2001 attributive
/// item list through the local catalog (`ScreenGame::stage_owned_ring_items`),
/// so an empty list means the player owns no ring of that category --
/// never an invented item.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WaitingSkillSlots {
    items: [Vec<WaitingSkillItem>; 3],
    selected: [usize; 3],
}

impl WaitingSkillSlots {
    /// Stage the owned items of one slot (0..3). A new list starts
    /// from the first item, as the exe's dialog ctor does for `+0x35c`.
    pub fn set_slot(&mut self, slot: usize, items: Vec<WaitingSkillItem>) -> bool {
        let Some(staged) = self.items.get_mut(slot) else {
            return false;
        };
        *staged = items;
        if let Some(selected) = self.selected.get_mut(slot) {
            *selected = 0;
        }
        true
    }

    /// Selected owned item of one slot, when a list names one.
    #[must_use]
    pub fn selected(&self, slot: usize) -> Option<&WaitingSkillItem> {
        let items = self.items.get(slot)?;
        let index = *self.selected.get(slot)?;
        items.get(index)
    }

    /// Whether the first owned vector holds a super-manager ring
    /// record (kind byte `8` at record `+0`). The guest arm of
    /// `FUN_004b4d30` scans that vector (VA `0x4b4fc5` ..
    /// `0x4b50b6`; header `0x77960c`, stride `0xc`) and stops at
    /// the first kind-`8` record (compare VA `0x4b50a8`); finding
    /// one falls through to the skill arm (VA `0x4b5177`), while
    /// reaching the past-the-last pointer (compare VA `0x4b5097`;
    /// decision VA `0x4b5157` .. `0x4b5171`) takes the
    /// all-disabled arm (listing
    /// `ev_3c07431c469a2cee76ffa3359bade88efe29c9b32958e866822318c97783e92d`).
    #[must_use]
    pub fn first_slot_has_super_manager_ring(&self) -> bool {
        self.items.first().is_some_and(|items| {
            items
                .iter()
                .any(|item| item.kind == SUPER_MANAGER_RING_KIND)
        })
    }

    /// Cycle one slot's selection with the exe's wrap rule. Returns
    /// false when no owned item exists (no invented selection).
    pub fn cycle(&mut self, slot: usize, step: WaitingSkillStep) -> bool {
        let Some(items) = self.items.get(slot) else {
            return false;
        };
        if items.is_empty() {
            return false;
        }
        let Some(selected) = self.selected.get_mut(slot) else {
            return false;
        };
        *selected = match step {
            WaitingSkillStep::Previous => {
                if *selected == 0 {
                    items.len() - 1
                } else {
                    *selected - 1
                }
            }
            WaitingSkillStep::Next => {
                if *selected + 1 >= items.len() {
                    0
                } else {
                    *selected + 1
                }
            }
        };
        true
    }
}

/// Skill-ring ids at the `1/2/3SKILL` rects (rects 87..89, the X
/// boxes): empty slots stay untouched so the staged X art shows.
/// The counts paint beside them at the `SKILLCOUNT` rects from the
/// staged inventory ([`paint_waiting_skillcounts`]). With staged
/// owned-item lists, the selected id and count replace those two
/// sources together.
pub(crate) fn paint_waiting_skills(
    frame: &mut Frame<'_>,
    room: &JoinedRoom,
    slots: Option<&WaitingSkillSlots>,
    placements: &[ScenePlacement],
) {
    for (slot, slot_id) in WAITING_SKILL_IDS.iter().enumerate() {
        let text = slots
            .and_then(|slots| slots.selected(slot))
            .map(|item| item.id.to_string())
            .or_else(|| room.skills.get(slot).map(i32::to_string));
        let Some(text) = text else {
            continue;
        };
        if let Some((x, y)) = waiting_bnd_origin(placements, slot_id, frame) {
            paint_room_detail_line(frame, x, y, &text, art_title_ink());
        }
    }
}

/// Direction of one master map-arrow press (`FUN_004bb570`, VA
/// `0x4bb570`, evidence `ev_c9d69d8472c39643a5b3f030978707add16ef0d4682e3a17b965114d71ea3282`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitingMapStep {
    /// `MAPLEFT 0x1620000C`: step -1 (file `0x4b832d`).
    Previous,
    /// `MAPRIGHT 0x1620000D`: step +1 (file `0x4b8384`).
    Next,
}

/// Stage words the exe skips in the normal map cycle (rdata
/// `0x649ac4`, bytes evidence
/// `ev_df240aa2d3d7f8da4d9632a68c2362d71b8d3961170694925efa7976a84b4d1e`).
const WAITING_MAP_SKIP_STAGES: [i32; 4] = [140, 170, 180, 240];

/// Frame count the exe uses when `IDC_IMAGE_SWAIT_MAP 0x1650001A` has
/// no staged image (file `0x4bb575`). Staged Waiting art supplies the
/// real count from `Wait_Map.ojs` instead.
pub const WAITING_MAP_DEFAULT_FRAMES: i32 = 14;

/// Next room word for one map-arrow press.
///
/// Normal branch: add the step, skip the four pinned stage words, and
/// send the result through 0xfa2. `None` is the exe's random-wrap arm
/// (current word at frame 1 with PREVIOUS, or at the frame count with
/// NEXT): it calls `FUN_004bb2c0` to OR in a random flag, whose seed and
/// live wire echo are still OPEN. The high-word branch is pinned and
/// deterministic: PREVIOUS restores the frame count, NEXT restores 1.
#[must_use]
pub fn waiting_map_cycle(arena: i32, step: WaitingMapStep, frame_count: i32) -> Option<i32> {
    if arena & !0xFFFF != 0 {
        return Some(match step {
            WaitingMapStep::Previous => frame_count,
            WaitingMapStep::Next => 1,
        });
    }
    let delta = match step {
        WaitingMapStep::Previous => -1,
        WaitingMapStep::Next => 1,
    };
    if (step == WaitingMapStep::Previous && arena == 1)
        || (step == WaitingMapStep::Next && arena == frame_count)
    {
        return None;
    }
    let mut next = arena.checked_add(delta)?;
    for skipped in WAITING_MAP_SKIP_STAGES {
        if next == skipped {
            next = next.checked_add(delta)?;
        }
    }
    Some(next)
}

/// Map-cycle names behind the `MAPNAME` caption, in room-word order
/// (map-cycle path, rdata file `0x249990`): the exe centers entry
/// `low == 0 ? 3 : low % 4` of (`None`, `한가한대전장의오후`,
/// `패자의역습`, `원하지않은결말`). The CP949-sourced Korean entries
/// paint their real glyphs now that the embedded Noto Sans KR subset
/// carries Hangul (formerly ASCII stand-ins — the micro-font had no
/// CP949 glyphs). The `0x4ad350` applier `Random`/`NoteFactory` arm
/// stays OPEN (`docs/caption-sources.md` OPEN 3) and never paints.
const WAITING_MAP_CYCLE_NAMES: [&str; 4] =
    ["None", "한가한대전장의오후", "패자의역습", "원하지않은결말"];

/// Map-cycle slot for one room word (`FUN_004b3a70`, file `0xb3a70`,
/// VA `0x4b3a70`): unsigned `arena % 3`, with remainder 0 selecting
/// slot 3. The table's slot 0 (`None`) is never selected by this path
/// (fresh REA `ev_d6d87e31570e035d8c9aa87bea9d481ac713a2ed5c1631587e1a083d3e3a8806`).
#[must_use]
fn waiting_map_cycle_slot(arena: i32) -> usize {
    let slot = usize::try_from((arena as u32) % 3).unwrap_or(0);
    if slot == 0 {
        WAITING_MAP_CYCLE_NAMES.len() - 1
    } else {
        slot
    }
}

/// `MAPNAME` caption for one room word: the map-cycle table entry
/// (pinned path only).
#[must_use]
pub fn waiting_map_name(arena: i32) -> &'static str {
    WAITING_MAP_CYCLE_NAMES
        .get(waiting_map_cycle_slot(arena))
        .copied()
        .unwrap_or(WAITING_MAP_CYCLE_NAMES[0])
}

/// Map name at the `MAPNAME` rect: the map-cycle entry of the room
/// word. An unstaged rect stays untouched.
pub(crate) fn paint_waiting_mapname(
    frame: &mut Frame<'_>,
    room: &JoinedRoom,
    placements: &[ScenePlacement],
    local_random: bool,
) {
    // The local selection's high flag selects the applier's `Random`
    // caption. The paired 7.55 frame carries an arena-0 word; that is
    // the only case this pin covers. A named arena keeps its map-cycle
    // caption (the non-zero-arena Random arm stays OPEN: next step is
    // a capture of a Random selection in a named-arena room).
    let name = if local_random && room.arena == 0 {
        WAITING_RANDOM_MAP_NAME
    } else if room.arena == 0 {
        return;
    } else {
        waiting_map_name(room.arena)
    };
    if let Some((x, y)) = waiting_bnd_origin(placements, WAITING_MAPNAME_ID, frame) {
        paint_room_detail_line(frame, x, y, name, art_title_ink());
    }
}

/// Mismatch BPM caption (rdata file `0x24a1d0`): the exe stores
/// `-0-` when no song record matches the room song.
const WAITING_BPM_MISMATCH: &str = "-0-";

/// `BPM` caption for one staged catalog lookup: the `OJNList.dat`
/// row +20 BPM column formatted with `%0.f` (rdata file `0x24a1d4`,
/// store file `0xbe1d5`); a missing or non-finite lookup falls back
/// to the pinned mismatch default, never an invented tempo.
#[must_use]
pub fn waiting_bpm_caption(song_bpm: Option<f32>) -> String {
    match song_bpm {
        Some(bpm) if bpm.is_finite() => format!("{bpm:.0}"),
        _ => WAITING_BPM_MISMATCH.to_owned(),
    }
}

/// BPM at the `BPM` rect: the catalog column or `-0-`. An unstaged
/// rect stays untouched.
pub(crate) fn paint_waiting_bpm(
    frame: &mut Frame<'_>,
    song_bpm: Option<f32>,
    placements: &[ScenePlacement],
) {
    // The oracle inks `124` directly on the staged blue well; the old
    // shared detail line drew an invented black scrim over it (#883).
    paint_waiting_bare_caption(
        frame,
        placements,
        WAITING_BPM_ID,
        &waiting_bpm_caption(song_bpm),
    );
}

/// `SKILLCOUNT` caption for one inventory slot: the count word at
/// owned-item vector `+8` as decimal, space-padded to width 3 when
/// shorter than 3 (helper `0x62c109`, compare file `0x4bbea5`); the
/// second and third rings replace the exact text `999` with
/// `" ∞"` (string VA `0x64a184`, compare file `0x4bbec9`). Wider
/// counts pass through unclamped (fresh REA
/// `ev_d0b3ea73897dcaf5117b6948693ae851b5731c654ad7f146a4e3da7baaef1ac6`,
/// `ev_6f8e9abee5c694e800614b2cdd339bcc8c6c880e8575f978f727211bf7edfe11`).
#[must_use]
pub fn waiting_skillcount_text(count: u32, replace_999: bool) -> String {
    let padded = format!("{count:>3}");
    if replace_999 && padded == "999" {
        " ∞".to_owned()
    } else {
        padded
    }
}

/// Skill counts at the `1/2/3SKILLCOUNT` rects: the staged inventory
/// counts beside the rings (slot 1 plain width-3; slots 2–3 replace
/// the exact text `999` with `" ∞"`). An unstaged rect stays untouched.
pub(crate) fn paint_waiting_skillcounts(
    frame: &mut Frame<'_>,
    counts: &[u32; 3],
    slots: Option<&WaitingSkillSlots>,
    placements: &[ScenePlacement],
) {
    for (slot, (id, count)) in WAITING_SKILLCOUNT_IDS.iter().zip(counts.iter()).enumerate() {
        let count = slots
            .and_then(|slots| slots.selected(slot))
            .map_or(*count, |item| item.count);
        // The 7.55 X plates show no digits at a zero count; our default
        // `[0;3]` used to print three black-on-scrim zeros over them.
        if count == 0 {
            continue;
        }
        if let Some((x, y)) = waiting_bnd_origin(placements, id, frame) {
            paint_room_detail_line(
                frame,
                x,
                y,
                &waiting_skillcount_text(count, slot > 0),
                art_title_ink(),
            );
        }
    }
}

/// Selected-song label at the `MUSICNAME` rect (rect 22, top bar):
/// the staged catalog title for the caption's song when it names one
/// (room-fill string flow, `docs/channel-fill.md`), else the bare
/// song id (the song table lives server-side, as in the lobby). The
/// caption names the master's staged pick at once and the joined
/// room's song otherwise ([`WaitingSong`]); ticket #274 removed the
/// shell-invented readout panel that used to ink this data above the
/// chat rows. Its remaining black scrim is gone too: the title now
/// rides the staged plate as bare glyphs at the reference bearing
/// ([`paint_waiting_bare_caption`]).
/// The `COVERMUSIC` button, the select arrow, the `Random` cards, and
/// BACK stay staged art — recorded negatives, not gaps (chat now has a
/// live source: [`paint_waiting_chat`]):
///
/// - Random cards: the 117-entry `STATE_WAITING` block names no per-card
///   entries; the big `?` card sits on `RANDMAP` (`0x1650004F` → rect 78)
///   while the small `?` cards sit on the spriteless `EFFECT_1/2` rects
///   (68/69) — caption and frames baked into the staged backdrop.
///   `SelectMusic_Random*.ojs` bodies belong to `DAILOG_SELECTMUSIC`
///   filter buttons, not to waiting cards, and no wire struct carries
///   card picks — so the painter stages art only.
///
/// Yellow caption text at VA `0x649848` (EV `ev_46c80b83…`); the
/// exe sets colour `0xffff00` (`0x4b30b2`) and stores this string in
/// place of the catalog title when the song id's top nibble stands.
const WAITING_RANDOM_CAPTION: &str = "<< Random 선택 >>";
const WAITING_RANDOM_INK: u32 = pack_xrgb(0xFF, 0xFF, 0x00);

/// Ink the staged `MUSICNAME` caption: the catalog title for a plain
/// song, or the yellow random caption when the variant flag stands.
pub(crate) fn paint_waiting_music(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    song: Option<WaitingSong<'_>>,
    random: bool,
) {
    let Some(song) = song else {
        return;
    };
    if random {
        paint_waiting_bare_caption_ink(
            frame,
            placements,
            WAITING_MUSICNAME_ID,
            WAITING_RANDOM_CAPTION,
            WAITING_RANDOM_INK,
        );
    } else {
        paint_waiting_bare_caption(
            frame,
            placements,
            WAITING_MUSICNAME_ID,
            &waiting_music_caption(song.music_id, song.title),
        );
    }
}

/// `MUSICNAME` caption for one room song: the staged catalog title
/// when it names the song, else the bare `M{id}` id (never an
/// invented title — `INSTNAME` stays unpainted for the same reason:
/// no staged source names it).
#[must_use]
pub(crate) fn waiting_music_caption(music_id: u16, song_title: Option<&str>) -> String {
    match song_title {
        Some(title) if !title.is_empty() => title.to_owned(),
        _ => room_music_label(music_id),
    }
}

/// Dark strip behind one seat row so seat ink stays readable over
/// staged art (vacant rows get one too: the placeholder must read).
fn paint_seat_scrim(frame: &mut Frame<'_>, x: i32, y: i32, text: &str) {
    let text_w = text_width(text) as i32;
    fill_rect(
        frame,
        &Rect {
            x: x - 8,
            y: y - 1,
            w: (text_w + 12).max(0) as u32,
            h: 7,
        },
        scrim_color(),
    );
}

/// Paint one seat row plus its ready dot (vacant seats have no dot).
fn paint_waiting_seat(frame: &mut Frame<'_>, index: usize, seat: &WaitingSeat) {
    let occupied = seat.display_name().is_some();
    let (x, y) = seat_origin(index, frame.w, frame.h);
    let row = waiting_row_text(index, seat);
    paint_seat_scrim(frame, x, y, &row);
    let ink = if occupied {
        pack_xrgb(0xFF, 0xFF, 0xFF)
    } else {
        pack_xrgb(0x70, 0x70, 0x70)
    };
    draw_text(frame, x, y, &row, ink);
    if occupied {
        fill_rect(
            frame,
            &Rect {
                x: x - 6,
                y,
                w: 3,
                h: 5,
            },
            ready_dot_color(seat.is_ready()),
        );
    }
}

#[cfg(test)]
mod static_waiting_seat_pin {
    use super::WAITING_SEATS;
    /// Seam: pure seat-count constant used by `waiting_seats()`.
    /// Exe: `FUN_004b5560` loops eight seats (`local_8 < 8`, fresh batch
    /// `ev_8e649ef49747f481b9a3f58b195efa87659fdccb0fc4d5ab683de9e8867dbf8c`)
    /// and `FUN_004b7c60` owns seat range `0x16015022..0x16015029`.
    /// Live chain: `main.rs::run_play` -> Waiting -> `paint_waiting` ->
    /// `waiting_seats`.
    #[test]
    fn waiting_seat_count_is_eight() {
        assert_eq!(WAITING_SEATS, 8);
    }
}
