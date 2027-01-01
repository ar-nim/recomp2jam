//! Room list messages: `GetChannelInfo` 2002 (empty) and the
//! `RoomList` 2003 response (Memoryer `RoomListResponse`, sent with
//! one entry per channel slot, `Number` 0 when empty).
//!
//! All mode enums travel as one byte; structs keep raw codes with
//! [`from_code`](RoomState::from_code)-style converters so unknown
//! values never break decoding.

use std::borrow::Cow;

use super::error::Error;
use super::frame::encode_frame;
use super::message::{KeyMode, WireMessage};
use super::reader::Reader;
use super::strings::{decode_null_terminated, encode_null_terminated, MAX_STRING_LEN};
use crate::macros::wire_enum;

/// Title slot width of a 2003 room row: the exe reads the title through
/// `FUN_00555ea0` (strlen + 1) into row `+5`, and the next field is at
/// `+0x85`, so the slot is `0x80` bytes (127 characters plus terminator).
/// Evidence: `FUN_0055b780` (file `0x15b780`), `ev_e15b03e9`. There is no
/// 21-byte cap in the exe.
pub const ROOM_TITLE_LEN: usize = 0x80;

/// Room lifecycle state (`Encore.Metadata.RoomState`: 0 defaults to
/// unavailable).
///
/// The 7.55 client keeps the state byte at row `+0x04` of its 0xb4-stride
/// room table. Consumers: the row fill passes the raw byte as the
/// Room_State.ojs image frame (file `0x1268ae`, set at `0x1268b6` — frames
/// 0/1/2 are distinct icons), the builder gates on 1 (files `0x92405`,
/// `0x924b2`, `0x92568` — cite prefix unverified, see
/// `docs/room-enums.md` OPEN), and the row bind zero-tests it (file
/// `0x1251cc`); see `docs/room-enums.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RoomState {
    /// Slot empty / unavailable.
    Unavailable = 0,
    /// Waiting for players.
    Waiting = 1,
    /// Game in progress.
    Playing = 2,
}

impl RoomState {
    /// Interpret a raw state byte. `None` means unknown.
    #[must_use]
    pub fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Unavailable),
            1 => Some(Self::Waiting),
            2 => Some(Self::Playing),
            _ => None,
        }
    }
}

/// Chart difficulty (`Encore.Metadata.Difficulty`).
///
/// The 7.55 client reads the row `+0x8c` byte as an index into the music
/// record's `u16` level table at `+0x14` (stride 2, files `0x125c52`,
/// `0x125db9`, `0x1261bd`, `0x1265ae`) and into the Room_Speed.ojs icon
/// grid (`byte*12`, file `0x126751`); value 0 has a zero-test with an
/// extra `+0x30` icon-frame term (files `0x126610`, `0x12664e`, reset at
/// `0x12566c`); see `docs/room-enums.md`.
///
/// The selected level word then bands the Room_Om.ojs icon through
/// [`om_icon_frame`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Difficulty {
    /// Easy.
    Ex = 0,
    /// Normal.
    Nx = 1,
    /// Hard.
    Hx = 2,
    /// Remix.
    Rx = 3,
}

impl Difficulty {
    /// Interpret a raw difficulty byte. `None` means unknown.
    #[must_use]
    pub fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Ex),
            1 => Some(Self::Nx),
            2 => Some(Self::Hx),
            3 => Some(Self::Rx),
            _ => None,
        }
    }
}

/// Room-list Om icon frame for a song level: the 1-based
/// `Room_Om.ojs` frame the lobby row paints, whose *n*-th frame
/// depicts *n* pudding mascots.
///
/// The 7.55 client's row fill (file `0x125240`) reads the selected
/// song's level word — the `u16` at `music record + 2*difficulty +
/// 0x14` — and passes it to the band mapper (file `0x126cb0`): a level
/// above 12 defaults to frame 4 (compare at `0x126cc7`), otherwise a
/// 13-entry byte table (file `0x126d18`) walks a jump table (file
/// `0x126d0c`) to frames 1–3. The sprite setter (file `0x2f870`)
/// subtracts 1 before its image lookup, and `Room_Om.ojs`
/// (Interface1.opi, 6168 B) carries exactly four 40×19 frames of 1,
/// 2, 3, and 4 puddings — so frame value `n` paints `n` puddings.
/// See `docs/room-enums.md`.
#[must_use]
pub fn om_icon_frame(level: u16) -> u8 {
    match level {
        0..=4 => 1,
        5..=8 => 2,
        9..=12 => 3,
        13.. => 4,
    }
}

wire_enum! {
    /// Scroll speed (`Mozart.Metadata.GameSpeed` as forked by
    /// Memoryer.Data — ordinal, unlike the Mozart_Client build's
    /// shuffled mapping).
    ///
    /// The 7.55 client maps each value 0–11 to an `X …` label in one
    /// function and to consecutive Room_Speed.ojs icon cells (frame =
    /// `speed + 12*difficulty + extra + 1`, files `0x12674a`–`0x12676f`);
    /// see `docs/room-enums.md`.
    pub enum GameSpeed: u8, resolve from_code, {
        /// Half speed.
        X05 = 0,
        /// Normal speed.
        X10 = 1,
        /// 1.5x.
        X15 = 2,
        /// Double.
        X20 = 3,
        /// 2.5x.
        X25 = 4,
        /// Triple.
        X30 = 5,
        /// 3.5x.
        X35 = 6,
        /// 4x.
        X40 = 7,
        /// 4.5x.
        X45 = 8,
        /// 5x.
        X50 = 9,
        /// 6x.
        X60 = 10,
        /// Random.
        Xr = 11,
    }
}

/// One room row: fixed stats, capped title, counted skill list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomListEntry {
    /// Room number (0 = empty slot).
    pub number: i32,
    /// Lifecycle code; see [`RoomState::from_code`].
    pub state_code: u8,
    /// Room title (bounded by the 0x80-byte exe row slot).
    pub title: String,
    /// Password required.
    pub has_password: bool,
    /// Selected song id.
    pub music_id: u16,
    /// Difficulty code; see [`Difficulty::from_code`].
    pub difficulty: u8,
    /// Key-mode code (`KeyMode::from_u8`).
    pub key_mode: u8,
    /// Game-mode code (`GameMode::from_u8`; fork mapping).
    pub game_mode: u8,
    /// Speed code; see [`GameSpeed::from_code`].
    pub speed: u8,
    /// Seat capacity.
    pub capacity: u8,
    /// Seated players.
    pub user_count: u8,
    /// Minimum level gate.
    pub min_level: u8,
    /// Maximum level gate.
    pub max_level: u8,
    /// Active skill-ring ids.
    pub skills: Vec<i32>,
    /// Premium-only room.
    pub premium: bool,
    /// Room type byte.
    pub room_type: u8,
}

/// Wire fields shared by a joined-room member and a 3004 join event:
/// the two layouts differ only in the master and super-manager flags.
struct MemberProfile {
    equipment: [i32; 17],
    music_ids: Vec<u16>,
    cash_point: i32,
    free_pass: u32,
    playing_state: u8,
    administrator: bool,
}

fn decode_member_profile(reader: &mut Reader<'_>) -> Result<MemberProfile, Error> {
    let mut equipment = [0i32; 17];
    for slot in &mut equipment {
        *slot = reader.read_i32()?;
    }
    let music_count = reader.read_count("member music ids", true)?;
    let mut music_ids = Vec::with_capacity(music_count);
    for _ in 0..music_count {
        music_ids.push(reader.read_u16()?);
    }
    Ok(MemberProfile {
        equipment,
        music_ids,
        cash_point: reader.read_i32()?,
        free_pass: reader.read_u32()?,
        playing_state: reader.read_u8()?,
        administrator: reader.read_flag("member administrator flag")?,
    })
}

fn encode_member_profile(body: &mut Vec<u8>, member: &RoomMember) {
    for slot in member.equipment {
        body.extend_from_slice(&slot.to_le_bytes());
    }
    body.extend_from_slice(&(member.music_ids.len() as i32).to_le_bytes());
    for id in &member.music_ids {
        body.extend_from_slice(&id.to_le_bytes());
    }
    body.extend_from_slice(&member.cash_point.to_le_bytes());
    body.extend_from_slice(&member.free_pass.to_le_bytes());
    body.push(member.playing_state);
    body.push(u8::from(member.administrator));
}

/// Decode one member slot of a joined-room body.
fn decode_room_member(reader: &mut Reader<'_>) -> Result<RoomMember, Error> {
    let nickname = reader.read_string()?;
    let level = reader.read_i32()?;
    let gender = reader.read_u8()?;
    let gem = reader.read_i32()?;
    let master = reader.read_flag("member master flag")?;
    let team = reader.read_u8()?;
    let ready = reader.read_flag("member ready flag")?;
    let music_state = reader.read_u8()?;
    let profile = decode_member_profile(reader)?;
    Ok(RoomMember {
        nickname,
        level,
        gender,
        gem,
        master,
        team,
        ready,
        music_state,
        equipment: profile.equipment,
        music_ids: profile.music_ids,
        cash_point: profile.cash_point,
        free_pass: profile.free_pass,
        playing_state: profile.playing_state,
        administrator: profile.administrator,
        super_manager: reader.read_int_flag("member super-manager flag")?,
    })
}

fn encode_room_member(body: &mut Vec<u8>, member: &RoomMember) {
    body.extend_from_slice(&encode_null_terminated(&member.nickname, MAX_STRING_LEN));
    body.extend_from_slice(&member.level.to_le_bytes());
    body.push(member.gender);
    body.extend_from_slice(&member.gem.to_le_bytes());
    body.push(u8::from(member.master));
    body.push(member.team);
    body.push(u8::from(member.ready));
    body.push(member.music_state);
    encode_member_profile(body, member);
    body.extend_from_slice(&i32::from(member.super_manager).to_le_bytes());
}

fn decode_room_slot(reader: &mut Reader<'_>) -> Result<RoomSlot, Error> {
    let index = reader.read_u8()?;
    let state_code = reader.read_i32()?;
    let member = if state_code == RoomSlotState::Occupied as i32 {
        Some(decode_room_member(reader)?)
    } else {
        None
    };
    Ok(RoomSlot {
        index,
        state_code,
        member,
    })
}

fn encode_room_slot(body: &mut Vec<u8>, slot: &RoomSlot) {
    body.push(slot.index);
    body.extend_from_slice(&slot.state_code.to_le_bytes());
    if let Some(member) = &slot.member {
        encode_room_member(body, member);
    }
}

fn decode_joined_room(body: &[u8]) -> Result<JoinedRoom, Error> {
    let mut reader = Reader::new(body);
    let member_id = reader.read_u8()?;
    let team = reader.read_u8()?;
    let title = reader.read_string()?;
    let music_id = reader.read_u16()?;
    let arena = reader.read_i32()?;
    let key_mode = reader.read_u8()?;
    let game_mode = reader.read_u8()?;
    let difficulty = reader.read_u8()?;
    let speed = reader.read_u8()?;
    let has_super_manager = reader.read_int_flag("room super-manager flag")?;
    let user_count = reader.read_i32()?;
    let mut slots = Vec::with_capacity(7);
    for _ in 0..7 {
        slots.push(decode_room_slot(&mut reader)?);
    }
    let skill_count = reader.read_count("joined-room skills", true)?;
    let mut skills = Vec::with_capacity(skill_count);
    for _ in 0..skill_count {
        skills.push(reader.read_i32()?);
    }
    let premium = reader.read_short_flag("joined-room premium flag")?;
    let champion = if reader.remaining() == 0 {
        None
    } else {
        Some(reader.read_u8()?)
    };
    let champion_streak = if reader.remaining() == 0 {
        None
    } else {
        Some(reader.read_i32()?)
    };
    reader.finish()?;
    Ok(JoinedRoom {
        member_id,
        team,
        title,
        music_id,
        arena,
        key_mode,
        game_mode,
        difficulty,
        speed,
        has_super_manager,
        user_count,
        slots,
        skills,
        premium,
        champion,
        champion_streak,
    })
}

fn encode_joined_room(body: &mut Vec<u8>, room: &JoinedRoom) {
    body.push(room.member_id);
    body.push(room.team);
    body.extend_from_slice(&encode_null_terminated(&room.title, MAX_STRING_LEN));
    body.extend_from_slice(&room.music_id.to_le_bytes());
    body.extend_from_slice(&room.arena.to_le_bytes());
    for byte in [room.key_mode, room.game_mode, room.difficulty, room.speed] {
        body.push(byte);
    }
    body.extend_from_slice(&i32::from(room.has_super_manager).to_le_bytes());
    body.extend_from_slice(&room.user_count.to_le_bytes());
    for slot in &room.slots {
        encode_room_slot(body, slot);
    }
    body.extend_from_slice(&(room.skills.len() as i32).to_le_bytes());
    for skill in &room.skills {
        body.extend_from_slice(&skill.to_le_bytes());
    }
    body.extend_from_slice(&i16::from(room.premium).to_le_bytes());
    if let Some(champion) = room.champion {
        body.push(champion);
    }
    if let Some(streak) = room.champion_streak {
        body.extend_from_slice(&streak.to_le_bytes());
    }
}

fn read_room_entry(reader: &mut Reader<'_>) -> Result<RoomListEntry, Error> {
    let number = reader.read_i32()?;
    let state_code = reader.read_u8()?;
    let title = reader.read_title()?;
    let has_password = reader.read_flag("room password flag")?;
    let music_id = reader.read_u16()?;
    let difficulty = reader.read_u8()?;
    let key_mode = reader.read_u8()?;
    let game_mode = reader.read_u8()?;
    let speed = reader.read_u8()?;
    let capacity = reader.read_u8()?;
    let user_count = reader.read_u8()?;
    let min_level = reader.read_u8()?;
    let max_level = reader.read_u8()?;
    let skill_count = reader.read_count("room skills", true)?;
    let mut skills = Vec::with_capacity(skill_count);
    for _ in 0..skill_count {
        skills.push(reader.read_i32()?);
    }
    let premium = reader.read_short_flag("room premium flag")?;
    let room_type = reader.read_u8()?;
    Ok(RoomListEntry {
        number,
        state_code,
        title,
        has_password,
        music_id,
        difficulty,
        key_mode,
        game_mode,
        speed,
        capacity,
        user_count,
        min_level,
        max_level,
        skills,
        premium,
        room_type,
    })
}

fn push_room_entry(body: &mut Vec<u8>, room: &RoomListEntry) {
    body.extend_from_slice(&room.number.to_le_bytes());
    body.push(room.state_code);
    body.extend_from_slice(&encode_null_terminated(&room.title, ROOM_TITLE_LEN));
    body.push(u8::from(room.has_password));
    body.extend_from_slice(&room.music_id.to_le_bytes());
    for byte in [
        room.difficulty,
        room.key_mode,
        room.game_mode,
        room.speed,
        room.capacity,
        room.user_count,
        room.min_level,
        room.max_level,
    ] {
        body.push(byte);
    }
    body.extend_from_slice(&(room.skills.len() as i32).to_le_bytes());
    for skill in &room.skills {
        body.extend_from_slice(&skill.to_le_bytes());
    }
    body.extend_from_slice(&u16::from(room.premium).to_le_bytes());
    body.push(room.room_type);
}

/// `RoomList` 2003 response: `i32` count + room rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomList {
    /// Rooms in slot order.
    pub rooms: Vec<RoomListEntry>,
}

impl WireMessage for RoomList {
    const COMMAND: u16 = 2003;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::new();
        body.extend_from_slice(&(self.rooms.len() as i32).to_le_bytes());
        for room in &self.rooms {
            push_room_entry(&mut body, room);
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let mut reader = Reader::new(body);
        let count = reader.read_i32()?;
        if count < 0 {
            return Err(Error::InvalidField {
                field: "room count",
                reason: "negative",
            });
        }
        let mut rooms = Vec::with_capacity(count as usize);
        for _ in 0..count {
            rooms.push(read_room_entry(&mut reader)?);
        }
        reader.finish()?;
        Ok(Self { rooms })
    }
}

/// Full frame bytes ready to send (test fake servers use this).
#[must_use]
pub fn encode_frame_for(list: &RoomList) -> Vec<u8> {
    encode_frame(RoomList::COMMAND, &list.encode_body())
}

/// Join result codes (Memoryer `JoinResult`, `uint`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum JoinResult {
    /// Seated.
    Success = 0,
    /// Unspecified failure.
    GenericError = 0xFFFF_FFFF,
    /// Bad game mode for the room.
    InvalidMode = 0xFFFF_FFFE,
    /// Wrong password.
    InvalidPassword = 0xFFFF_FFFD,
    /// Game already started.
    InProgress = 0xFFFF_FFFB,
    /// Room full.
    Full = 0xFFFF_FFFA,
    /// Password required but none given.
    NoPass = 0xFFFF_FFF9,
    /// No such room number.
    InvalidNumber = 0xFFFF_FFF8,
}

impl JoinResult {
    /// Interpret a raw result code. `None` means unknown.
    #[must_use]
    pub fn from_code(code: u32) -> Option<Self> {
        match code {
            0 => Some(Self::Success),
            0xFFFF_FFFF => Some(Self::GenericError),
            0xFFFF_FFFE => Some(Self::InvalidMode),
            0xFFFF_FFFD => Some(Self::InvalidPassword),
            0xFFFF_FFFB => Some(Self::InProgress),
            0xFFFF_FFFA => Some(Self::Full),
            0xFFFF_FFF9 => Some(Self::NoPass),
            0xFFFF_FFF8 => Some(Self::InvalidNumber),
            _ => None,
        }
    }
}

/// Seat state (`JoinResult.RoomSlotState`, `int`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum RoomSlotState {
    /// Free seat.
    Unoccupied = 0,
    /// Taken seat.
    Occupied = 1,
    /// Locked seat.
    Locked = 2,
}

impl RoomSlotState {
    /// Interpret a raw state word. `None` means unknown.
    #[must_use]
    pub fn from_code(code: i32) -> Option<Self> {
        match code {
            0 => Some(Self::Unoccupied),
            1 => Some(Self::Occupied),
            2 => Some(Self::Locked),
            _ => None,
        }
    }
}

/// One seated member (`RoomMemberInfo` submessage).
// Four flags mirror the wire layout one-to-one; grouping them would
// obscure the field order.
#[allow(clippy::struct_excessive_bools, reason = "wire-mandated flag fields")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomMember {
    /// Display name.
    pub nickname: String,
    /// Level.
    pub level: i32,
    /// Gender byte (`crate::message::Gender` reads 0/1/2).
    pub gender: u8,
    /// Gem balance.
    pub gem: i32,
    /// Room master.
    pub master: bool,
    /// Team slot (A–H as 0–7).
    pub team: u8,
    /// Ready flag.
    pub ready: bool,
    /// Song state byte.
    pub music_state: u8,
    /// Equipped item ids by `ItemType` order.
    pub equipment: [i32; 17],
    /// Installed song ids.
    pub music_ids: Vec<u16>,
    /// Cash points.
    pub cash_point: i32,
    /// Free-pass type word.
    pub free_pass: u32,
    /// Playing-state byte.
    pub playing_state: u8,
    /// Administrator account.
    pub administrator: bool,
    /// Super room manager (ring pass holder, not master).
    pub super_manager: bool,
}

/// Seat slots of one Waiting room. The exe keeps eight: the member
/// table starts at `0x780fc1` and every seat record is `seat * 0x2190`
/// (`docs/claims.md` B42), the 3004 join handler accepts any seat byte
/// below 8 (`FUN_0055d420` file `0x15d420`, `ev_04663b11f7a41a8b`),
/// and the 3009 slot event drops a wider index. A 3003 answer states
/// seven seats — every other member; the local member's own seat rides
/// the room's member byte instead — while the table still spans eight
/// (`FUN_0055cad0` file `0x15cad0`, `ev_5336dbe5254d48f1`).
pub const WAITING_SEAT_COUNT: usize = 8;

/// One of the 8 seats (`RoomSlotInfo`): member details ride only
/// occupied seats — vacant/locked seats encode index + state alone
/// (the framework writes null submessages as zero bytes, so the
/// exe must branch on state; our decoder does the same).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomSlot {
    /// Seat index.
    pub index: u8,
    /// Seat state word; see [`RoomSlotState::from_code`].
    pub state_code: i32,
    /// Member details (`Some` exactly when occupied).
    pub member: Option<RoomMember>,
}

/// The joined room (Memoryer nests it as `RoomInfo` inside 3003).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinedRoom {
    /// Our seat id.
    pub member_id: u8,
    /// Our team slot.
    pub team: u8,
    /// Room title.
    pub title: String,
    /// Selected song id.
    pub music_id: u16,
    /// Arena info word.
    pub arena: i32,
    /// Key-mode code.
    pub key_mode: u8,
    /// Game-mode code.
    pub game_mode: u8,
    /// Difficulty code.
    pub difficulty: u8,
    /// Speed code.
    pub speed: u8,
    /// Super room manager present.
    pub has_super_manager: bool,
    /// Seated players.
    pub user_count: i32,
    /// Seven seats in index order, plus any seat a 3004 join added
    /// later (the exe's table spans [`WAITING_SEAT_COUNT`]).
    pub slots: Vec<RoomSlot>,
    /// Active skill-ring ids.
    pub skills: Vec<i32>,
    /// Premium-only room.
    pub premium: bool,
    /// Champion seat (Live rooms only).
    pub champion: Option<u8>,
    /// Champion streak (Live rooms only).
    pub champion_streak: Option<i32>,
}

impl JoinedRoom {
    /// Put one member in its seat. A vacant cover raises the room's
    /// headcount; an occupied one is replaced in place. A seat the room
    /// has never stated is added in index order, because the exe's 3004
    /// arm writes its eight-entry member table with no precondition
    /// (`FUN_0055d420` file `0x15d420`, `ev_04663b11f7a41a8b`); a seat
    /// index at or past [`WAITING_SEAT_COUNT`] is that arm's one refusal
    /// and stays a no-op here.
    pub fn seat_member(&mut self, member_id: u8, member: RoomMember) {
        if usize::from(member_id) >= WAITING_SEAT_COUNT {
            return;
        }
        let seat = match self.slots.iter().position(|slot| slot.index == member_id) {
            Some(seat) => seat,
            None => self.insert_vacant_seat(member_id),
        };
        let Some(slot) = self.slots.get_mut(seat) else {
            return;
        };
        if slot.member.is_none() {
            self.user_count = self.user_count.saturating_add(1);
        }
        slot.state_code = RoomSlotState::Occupied as i32;
        slot.member = Some(member);
    }

    /// Add one vacant seat in index order and answer its position, so a
    /// join into a seat the 3003 answer never listed keeps the table
    /// sorted.
    fn insert_vacant_seat(&mut self, member_id: u8) -> usize {
        let position = self
            .slots
            .iter()
            .position(|slot| slot.index > member_id)
            .unwrap_or(self.slots.len());
        self.slots.insert(
            position,
            RoomSlot {
                index: member_id,
                state_code: RoomSlotState::Unoccupied as i32,
                member: None,
            },
        );
        position
    }

    /// Empty one member's seat and lower the headcount when a member
    /// was there. Unknown seats are a no-op.
    pub fn clear_member(&mut self, member_id: u8) {
        let Some(slot) = self.slots.iter_mut().find(|slot| slot.index == member_id) else {
            return;
        };
        if slot.member.take().is_some() {
            self.user_count = self.user_count.saturating_sub(1);
        }
        slot.state_code = RoomSlotState::Unoccupied as i32;
    }
}

/// Empty-password padding of the 7.55 `JoinWaiting` 3002 send.
///
/// Live matched A/B wire (2026-11-18, room WINEJOIN on one Memoryer):
/// the exe sends `i32 room + u8 state + 4 zero bytes`; our client sent
/// only one terminator. Both unlock the room, but the server sees
/// different frames. Mirror the exe's four-byte field.
const EXE_JOIN_PASSWORD_PAD: usize = 4;

/// `JoinWaiting` 3002 request: room number, song state, password.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinRoom {
    /// Room number.
    pub number: i32,
    /// Song-state byte.
    pub music_state: u8,
    /// Room password (empty when unlocked).
    pub password: String,
}

impl WireMessage for JoinRoom {
    const COMMAND: u16 = 3002;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::new();
        body.extend_from_slice(&self.number.to_le_bytes());
        body.push(self.music_state);
        if self.password.is_empty() {
            body.resize(5 + EXE_JOIN_PASSWORD_PAD, 0);
        } else {
            body.extend_from_slice(&encode_null_terminated(&self.password, MAX_STRING_LEN));
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < 5 {
            return Err(Error::TruncatedMessage {
                need: 5,
                have: body.len(),
            });
        }
        let (password, used) = decode_null_terminated(&body[5..], MAX_STRING_LEN)?;
        let rest = &body[5 + used..];
        if !rest.iter().all(|byte| *byte == 0) || rest.len() > EXE_JOIN_PASSWORD_PAD - 1 {
            return Err(Error::TrailingBytes(rest.len()));
        }
        Ok(Self {
            number: i32::from_le_bytes([body[0], body[1], body[2], body[3]]),
            music_state: body[4],
            password,
        })
    }
}

/// `JoinRoom` 3003 response: result plus the room on success (the
/// trailing `RoomInfo` is absent on failure — Encore skips
/// trailing-nullable members at stream end).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinRoomResponse {
    /// Raw result code; see [`JoinResult::from_code`].
    pub result_code: u32,
    /// Room snapshot (`None` on failure).
    pub room: Option<JoinedRoom>,
}

impl WireMessage for JoinRoomResponse {
    const COMMAND: u16 = 3003;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::new();
        body.extend_from_slice(&self.result_code.to_le_bytes());
        if let Some(room) = &self.room {
            encode_joined_room(&mut body, room);
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < 4 {
            return Err(Error::TruncatedMessage {
                need: 4,
                have: body.len(),
            });
        }
        let room = if body.len() > 4 {
            Some(decode_joined_room(&body[4..])?)
        } else {
            None
        };
        Ok(Self {
            result_code: u32::from_le_bytes([body[0], body[1], body[2], body[3]]),
            room,
        })
    }
}

/// `ExitWaiting` 3005 request: a `u16` exit type, 0 = Normal (#379).
///
/// Memoryer `Messages/Requests/Waiting/ExitWaitingRequest.cs` has one
/// `ExitType : ushort` field; the live probe sent `01 00 00 00` as an
/// empty body and the server rejected it (`Invalid request
/// parameters`), while `00 00` logged `Exit room: [000]: Normal` and
/// broadcast 3007 to the remaining member (`p379-wire-probe.log`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExitWaiting {
    /// Exit type word (`0` = Normal, `1` = Penalized).
    pub exit_type: u16,
}

impl WireMessage for ExitWaiting {
    const COMMAND: u16 = 3005;

    fn encode_body(&self) -> Vec<u8> {
        self.exit_type.to_le_bytes().to_vec()
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < 2 {
            return Err(Error::TruncatedMessage {
                need: 2,
                have: body.len(),
            });
        }
        if body.len() > 2 {
            return Err(Error::TrailingBytes(body.len() - 2));
        }
        Ok(Self {
            exit_type: u16::from_le_bytes([body[0], body[1]]),
        })
    }
}

/// `UserJoinWaiting` 3004 event: one peer took a waiting-room seat.
///
/// Memoryer `UserJoinWaitingEventData` fields 0..13 in wire order:
/// `u8` member id, NUL name, `i32` level, `u8` gender, `i32` gem,
/// `RoomTeam`/`bool`/`bool`/`MusicState` bytes, the member profile,
/// `i32` cash, `u32` free pass, `u8` playing state, `bool` admin. The
/// joined-room 3003 member adds a master flag and a trailing super-
/// manager `i32`, both absent here. Captured body (103 B) in
/// `~/scratch/p379-wire-probe.log`; the exe's opcode table calls it
/// `0x0BBC` (`docs/net-protocol.md` §4b).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserJoinedWaiting {
    /// Seat index the joiner now occupies.
    pub member_id: u8,
    /// The joiner's staged seat snapshot. `master` and `super_manager`
    /// are always false: the event carries neither field.
    pub member: RoomMember,
}

impl WireMessage for UserJoinedWaiting {
    const COMMAND: u16 = 3004;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = vec![self.member_id];
        body.extend_from_slice(&encode_null_terminated(
            &self.member.nickname,
            MAX_STRING_LEN,
        ));
        body.extend_from_slice(&self.member.level.to_le_bytes());
        body.push(self.member.gender);
        body.extend_from_slice(&self.member.gem.to_le_bytes());
        body.push(self.member.team);
        body.push(u8::from(self.member.ready));
        body.push(self.member.music_state);
        encode_member_profile(&mut body, &self.member);
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let mut reader = Reader::new(body);
        let member_id = reader.read_u8()?;
        // The exe's 3004 arm answers only a seat byte below 8
        // (`FUN_0055d420` file `0x15d420`, `ev_04663b11f7a41a8b`); a
        // wider seat is dropped, never clamped into another row.
        if usize::from(member_id) >= WAITING_SEAT_COUNT {
            return Err(Error::InvalidField {
                field: "joined member seat",
                reason: "seat at or past the eight-entry member table",
            });
        }
        let nickname = reader.read_string()?;
        let level = reader.read_i32()?;
        let gender = reader.read_u8()?;
        let gem = reader.read_i32()?;
        let team = reader.read_u8()?;
        let ready = reader.read_flag("joined member ready flag")?;
        let music_state = reader.read_u8()?;
        let profile = decode_member_profile(&mut reader)?;
        reader.finish()?;
        Ok(Self {
            member_id,
            member: RoomMember {
                nickname,
                level,
                gender,
                gem,
                master: false,
                team,
                ready,
                music_state,
                equipment: profile.equipment,
                music_ids: profile.music_ids,
                cash_point: profile.cash_point,
                free_pass: profile.free_pass,
                playing_state: profile.playing_state,
                administrator: profile.administrator,
                super_manager: false,
            },
        })
    }
}

/// Master-only key-mode change in Waiting (`0xbb9`, case arm of
/// `FUN_004b0a50` at file `0xb0fc7`, EV `ev_e1395126…`). The exe
/// compares new/old key-mode bytes at VAs `0x4b0ff6`–`0x4b1004`, then
/// clears its two select vectors, mirrors the song high nibble into
/// `0x77890c` and sends 4000 at VA `0x4b10de`. The wire body is not
/// captured (ticket #758 OPEN); the one-byte shape here names only
/// the new mode the shell needs for that arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyModeChanged {
    /// New key-mode code (`KeyMode` 0/1/2).
    pub key_mode: u8,
}

/// Body length of [`KeyModeChanged`]: one key-mode byte.
const KEY_MODE_CHANGED_BODY_LEN: usize = 1;

impl WireMessage for KeyModeChanged {
    const COMMAND: u16 = 3001;

    fn encode_body(&self) -> Vec<u8> {
        vec![self.key_mode]
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < KEY_MODE_CHANGED_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: KEY_MODE_CHANGED_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > KEY_MODE_CHANGED_BODY_LEN {
            return Err(Error::TrailingBytes(body.len() - KEY_MODE_CHANGED_BODY_LEN));
        }
        KeyMode::from_u8(body[0]).map_err(|_| Error::InvalidField {
            field: "key mode",
            reason: "not 0, 1, or 2",
        })?;
        Ok(Self { key_mode: body[0] })
    }
}

/// `UserLeaveWaiting` 3007 event: one peer left a waiting-room seat.
///
/// Memoryer `UserLeaveWaitingEventData` fields 0..4: departing member
/// id, newly promoted master id, `i16` premium flag, `i32` super-manager
/// flag, then a trailing Live-mode snapshot that is absent in normal
/// rooms (captured body: `01 00 00 00 00 00 00 00`, #379). The
/// Live-mode suffix is consumed but not modeled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserLeftWaiting {
    /// Seat that is now empty.
    pub member_id: u8,
    /// Seat the server promoted to master.
    pub new_master_id: u8,
    /// Premium room flag from the leave event.
    pub premium: bool,
    /// Whether a super room manager remains.
    pub has_super_manager: bool,
}

impl WireMessage for UserLeftWaiting {
    const COMMAND: u16 = 3007;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = vec![self.member_id, self.new_master_id];
        body.extend_from_slice(&i16::from(self.premium).to_le_bytes());
        body.extend_from_slice(&i32::from(self.has_super_manager).to_le_bytes());
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let mut reader = Reader::new(body);
        let event = Self {
            member_id: reader.read_u8()?,
            new_master_id: reader.read_u8()?,
            premium: reader.read_short_flag("leave premium flag")?,
            has_super_manager: reader.read_int_flag("leave super-manager flag")?,
        };
        // Exe `FUN_0055d820` reads base 8 bytes (`u8` seat, `u8` master,
        // `u16`, `u32` via `0x555d20`). When mode `0x7789e6 == 1` it then
        // reads an optional Live tail: `u8` flag (`local_119`); if flag
        // == 0, `u32` count (`0x7789ec`) then 8 seats of (`u8` occupancy
        // + if occupancy == 1 a full member roster block read by
        // `0x540bd0..0x541690` and trailing `u32` `local_120`). We do not
        // decode that tail's per-seat fields yet; consume remaining bytes
        // without rejecting (pinned decoder deviation). Evidence:
        // `ev_212c36635989eb748b392aca1721deb0b341cf5e6f1598e82ba732abb503ba76`,
        // `ev_89ac65138b73c5abafe3b2b1cee89ba7a432b0c83ff668fe2433be517afb9c76`.
        let _ = reader.take(reader.remaining())?;
        Ok(event)
    }
}

/// `SendMainRoomMessage` 2012 request: chat bytes with a trailing NUL
/// terminator and no length prefix (exe `0x491190` case `0x7dc` calls
/// `0x555e30` which writes `_strlen + 1` bytes, `ev_d3c9953a42312218f21de8a1c991e53f5e68da77040e61a81f0d20646a9b77b1`).
/// Exe statics overrule the Memoryer `CollectionMessageField` byte-array
/// note (`SendMainRoomMessageRequest.cs`); exe is the behavior oracle.
/// Empty drafts are gated out by the exe's `0x517f70` length check before
/// the send site (`0x491190`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendMainRoomMessage {
    /// Chat text bytes (client encoding; opaque on the wire).
    pub content: Vec<u8>,
}

impl SendMainRoomMessage {
    /// Chat text as UTF-8 with invalid sequences replaced.
    #[must_use]
    pub fn content_text(&self) -> Cow<'_, str> {
        String::from_utf8_lossy(&self.content)
    }
}

impl WireMessage for SendMainRoomMessage {
    const COMMAND: u16 = 2012;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = self.content.clone();
        body.push(0);
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let content = body.strip_suffix(&[0]).unwrap_or(body);
        Ok(Self {
            content: content.to_vec(),
        })
    }
}

/// One main-room chat line: two NUL-terminated strings, sender then
/// content. Exe `FUN_0055bfa0` (ev_7282858e) reads each through
/// `FUN_00555ea0`; bytes after the content terminator are not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MainRoomChatLine {
    /// Chatter nickname (UTF-8, null-terminated on the wire).
    pub sender: String,
    /// Chat text bytes (client encoding; opaque on the wire).
    pub content: Vec<u8>,
}

impl MainRoomChatLine {
    /// Chat text as UTF-8 with invalid sequences replaced.
    #[must_use]
    pub fn content_text(&self) -> Cow<'_, str> {
        String::from_utf8_lossy(&self.content)
    }
}

/// Read raw bytes up to the first terminator (no UTF-8 check), returning
/// the bytes and the count consumed including the terminator. A tail
/// with no terminator fills its whole length (the exe's `strlen` stops at
/// the body end).
fn decode_terminated_bytes(body: &[u8]) -> (Vec<u8>, usize) {
    match body.iter().position(|byte| *byte == 0) {
        Some(end) => (body[..end].to_vec(), end + 1),
        None => (body.to_vec(), body.len()),
    }
}

fn encode_main_room_line(line: &MainRoomChatLine) -> Vec<u8> {
    let mut body = encode_null_terminated(&line.sender, MAX_STRING_LEN);
    body.extend_from_slice(&line.content);
    body.push(0);
    body
}

fn decode_main_room_line_body(body: &[u8]) -> Result<MainRoomChatLine, Error> {
    let (sender, used) = decode_null_terminated(body, MAX_STRING_LEN)?;
    // Exe `FUN_0055bfa0`/`FUN_0055c020` read two NUL-terminated strings
    // (`FUN_00555ea0`) and stop at the content terminator.
    let (content, _) = decode_terminated_bytes(&body[used..]);
    Ok(MainRoomChatLine { sender, content })
}

/// `MainRoomUserMessage` 2013 broadcast: a channel line from a player.
/// Exe handler `FUN_0055bfa0` (file `0x15bfa0`, ev_7282858e) reads two
/// NUL-terminated strings, formats `[%12s] %s`, and posts `0x7dd`.
/// Memoryer names the two strings sender and content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MainRoomUserMessage {
    /// Chatter nickname.
    pub sender: String,
    /// Chat text bytes.
    pub content: Vec<u8>,
}

impl MainRoomUserMessage {
    /// Chat text as UTF-8 with invalid sequences replaced.
    #[must_use]
    pub fn content_text(&self) -> Cow<'_, str> {
        String::from_utf8_lossy(&self.content)
    }

    fn line(&self) -> MainRoomChatLine {
        MainRoomChatLine {
            sender: self.sender.clone(),
            content: self.content.clone(),
        }
    }

    fn from_line(line: MainRoomChatLine) -> Self {
        Self {
            sender: line.sender,
            content: line.content,
        }
    }
}

impl WireMessage for MainRoomUserMessage {
    const COMMAND: u16 = 2013;

    fn encode_body(&self) -> Vec<u8> {
        encode_main_room_line(&self.line())
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        decode_main_room_line_body(body).map(Self::from_line)
    }
}

/// `MainRoomAdminMessage` 2014 broadcast: a channel line from an
/// administrator. Same two-string read as 2013 (`FUN_0055c020`, file
/// `0x15c020`, ev_7282858e; posts `0x7de`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MainRoomAdminMessage {
    /// Chatter nickname.
    pub sender: String,
    /// Chat text bytes.
    pub content: Vec<u8>,
}

impl MainRoomAdminMessage {
    /// Chat text as UTF-8 with invalid sequences replaced.
    #[must_use]
    pub fn content_text(&self) -> Cow<'_, str> {
        String::from_utf8_lossy(&self.content)
    }

    fn line(&self) -> MainRoomChatLine {
        MainRoomChatLine {
            sender: self.sender.clone(),
            content: self.content.clone(),
        }
    }

    fn from_line(line: MainRoomChatLine) -> Self {
        Self {
            sender: line.sender,
            content: line.content,
        }
    }
}

impl WireMessage for MainRoomAdminMessage {
    const COMMAND: u16 = 2014;

    fn encode_body(&self) -> Vec<u8> {
        encode_main_room_line(&self.line())
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        decode_main_room_line_body(body).map(Self::from_line)
    }
}

/// `SendWhisper` 2017 request: null-terminated recipient plus
/// null-terminated content. Memoryer (`Messages/Requests/Messaging/
/// `SendWhisperMessageRequest.cs`): string recipient (order 0), string
/// content (order 1). The server delivers a 2019 event to the named
/// recipient and answers 2018 (`Controllers/MessagingController.cs`).
/// Exe send sites (`push 0; push 0x7e1`, indirect send call): files
/// `0x8f757`/`0x8fa02` (lobby `/w` branch), `0xb8ffc`/`0xb9369`
/// (waiting room), `0xe1a85`/`0xe1fd3` (beside the 3011 room-chat sends;
/// observed with GNU objdump 2.47, no new REA dossier filed — Memoryer
/// shape is corroboration).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendWhisper {
    /// Recipient nickname (UTF-8, null-terminated on the wire).
    pub recipient: String,
    /// Whisper text (UTF-8, null-terminated on the wire).
    pub content: String,
}

impl WireMessage for SendWhisper {
    const COMMAND: u16 = 2017;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = encode_null_terminated(&self.recipient, MAX_STRING_LEN);
        body.extend_from_slice(&encode_null_terminated(&self.content, MAX_STRING_LEN));
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let (recipient, used) = decode_null_terminated(body, MAX_STRING_LEN)?;
        let tail = &body[used..];
        let (content, used) = decode_null_terminated(tail, MAX_STRING_LEN)?;
        if !tail[used..].is_empty() {
            return Err(Error::TrailingBytes(tail.len() - used));
        }
        Ok(Self { recipient, content })
    }
}

/// `SendWhisper` 2018 response: delivery report for a 2017 request.
/// Memoryer (`Messages/Responses/Messaging/SendWhisperResponse.cs`):
/// bool `Invalid` as little-endian `i32` (order 0, non-zero reads true),
/// string recipient (order 1), trailing-nullable string content
/// (order 2 — absent when nobody heard the whisper). Exe receive site:
/// file `0x15c20b` feeds the ControlList parent global `0x762B44`
/// (observed with GNU objdump 2.47, no new REA dossier filed —
/// Memoryer shape is corroboration).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendWhisperResponse {
    /// True when no session carried the recipient nickname.
    pub invalid: bool,
    /// Recipient nickname the request named.
    pub recipient: String,
    /// Echoed whisper text (`None` when undelivered).
    pub content: Option<String>,
}

impl WireMessage for SendWhisperResponse {
    const COMMAND: u16 = 2018;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(4);
        body.extend_from_slice(&i32::from(self.invalid).to_le_bytes());
        body.extend_from_slice(&encode_null_terminated(&self.recipient, MAX_STRING_LEN));
        if let Some(content) = &self.content {
            body.extend_from_slice(&encode_null_terminated(content, MAX_STRING_LEN));
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < 4 {
            return Err(Error::TruncatedMessage {
                need: 4,
                have: body.len(),
            });
        }
        let invalid = i32::from_le_bytes([body[0], body[1], body[2], body[3]]) != 0;
        let (recipient, used) = decode_null_terminated(&body[4..], MAX_STRING_LEN)?;
        let tail = &body[4 + used..];
        let content = if tail.is_empty() {
            None
        } else {
            let (content, used) = decode_null_terminated(tail, MAX_STRING_LEN)?;
            if !tail[used..].is_empty() {
                return Err(Error::TrailingBytes(tail.len() - used));
            }
            Some(content)
        };
        Ok(Self {
            invalid,
            recipient,
            content,
        })
    }
}

/// `ReceiveWhisper` 2019 event: an incoming whisper. Memoryer
/// (`Messages/Events/Common/WhisperEventData.cs`): string sender
/// (order 0), string content (order 1, default empty). The content
/// always rides the wire (even empty content writes its terminator);
/// a body ending right after the sender terminator still decodes to
/// empty content, mirroring the trailing-default. Exe receive site:
/// file `0x15c5b0` feeds the ControlList parent global `0x762B44`
/// (observed with GNU objdump 2.47, no new REA dossier filed —
/// Memoryer shape is corroboration).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiveWhisper {
    /// Sender nickname.
    pub sender: String,
    /// Whisper text.
    pub content: String,
}

impl WireMessage for ReceiveWhisper {
    const COMMAND: u16 = 2019;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = encode_null_terminated(&self.sender, MAX_STRING_LEN);
        body.extend_from_slice(&encode_null_terminated(&self.content, MAX_STRING_LEN));
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let (sender, used) = decode_null_terminated(body, MAX_STRING_LEN)?;
        let tail = &body[used..];
        let content = if tail.is_empty() {
            String::new()
        } else {
            let (content, used) = decode_null_terminated(tail, MAX_STRING_LEN)?;
            if !tail[used..].is_empty() {
                return Err(Error::TrailingBytes(tail.len() - used));
            }
            content
        };
        Ok(Self { sender, content })
    }
}

/// Lobby notice text: one null-terminated UTF-8 string, no prefix.
/// Shared layout of [`Announce`] and [`Announcement`].
#[derive(Debug, Clone, PartialEq, Eq)]
struct NoticeText {
    /// Notice text (UTF-8, null-terminated on the wire).
    content: String,
}

fn encode_notice_text(notice: &NoticeText) -> Vec<u8> {
    encode_null_terminated(&notice.content, MAX_STRING_LEN)
}

fn decode_notice_text_body(body: &[u8]) -> Result<NoticeText, Error> {
    let (content, used) = decode_null_terminated(body, MAX_STRING_LEN)?;
    if !body[used..].is_empty() {
        return Err(Error::TrailingBytes(body.len() - used));
    }
    Ok(NoticeText { content })
}

/// `Announce` 2015 request: an administrator notice for every channel.
/// Memoryer (`Messages/Requests/Messaging/AnnouncementRequest.cs`):
/// one `StringMessageField(order: 0)`; the server fans it out as 2016
/// (`Controllers/MessagingController.cs`). Exe send sites: files
/// `0x8f585`/`0x8f5dc` (`push 0; push 0x7df`, indirect `+0x5c` send
/// call), in the lobby slash-command parser beside the 2017 whisper
/// send — both take the `/n ` branch (prefix at VA `0x647d68`, length
/// 3 at file `0x8f556` / 4 at file `0x8f5ad`) and both sit behind a
/// nonzero gate on byte global `0x768b6c` (file `0x8f53e`). Observed
/// with GNU objdump 2.47 slices plus Python byte scans over the
/// read-only 7.55 copy; no new REA dossier filed — the single-string
/// shape is Memoryer corroboration, byte-confirmed on the 2016 read
/// side below.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Announce {
    /// Notice text.
    pub content: String,
}

impl WireMessage for Announce {
    const COMMAND: u16 = 2015;

    fn encode_body(&self) -> Vec<u8> {
        encode_notice_text(&NoticeText {
            content: self.content.clone(),
        })
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        decode_notice_text_body(body).map(|notice| Self {
            content: notice.content,
        })
    }
}

/// `Announcement` 2016 response: the fanned-out notice every client
/// paints on the lobby notice displays. Same single-string layout as
/// [`Announce`] (`Messages/Responses/Messaging/
/// `AnnouncementResponse.cs`). Exe receive: dispatch subtracts base
/// `0x7d3` (file `0x1582ec`), bounds `0x20` (file `0x1582f8`), and
/// indexes the address table at file `0x158940`; index `0x0d` (2016)
/// lands case file `0x1584df`, which calls handler VA `0x55c0a0`
/// (file `0x15c0a0`). The handler reads exactly one string through
/// the string-reader helper (`0x555ea0`) into a `0x408`-byte stack
/// buffer, then feeds the ControlList parent global `0x762B44`:
/// count `0xa` redraws via `0x4793a0`, else the text fans out as
/// `0x7de` (admin-message) rows `(2, text)` / `(5, text)` via
/// `0x479010` (files `0x15c11a`/`0x15c151`). Observed with GNU
/// objdump 2.47 slices plus Python byte scans over the read-only
/// 7.55 copy; no new REA dossier filed. The one-string read
/// byte-verifies the wire shape; the `0x408` buffer hints a practical
/// text cap (Memoryer sets none) — OPEN until a long notice is fed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Announcement {
    /// Notice text.
    pub content: String,
}

impl WireMessage for Announcement {
    const COMMAND: u16 = 2016;

    fn encode_body(&self) -> Vec<u8> {
        encode_notice_text(&NoticeText {
            content: self.content.clone(),
        })
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        decode_notice_text_body(body).map(|notice| Self {
            content: notice.content,
        })
    }
}

/// `RankNotification` 2029 event: a rank-up notice for the lobby
/// displays. Memoryer (`Messages/Events/MainRoom/
/// `RankNotificationEventData.cs`): bool `Invalid` as little-endian
/// `i32` (order 0, nonzero reads true), `i32` music id (order 1),
/// string nickname (order 2), `i32` ranking (order 4 — order 3 was
/// dropped upstream, so the wire order is invalid, music, name,
/// rank). Exe receive: dispatch index `0x1a` (2029) lands case file
/// `0x158556`, which calls handler VA `0x55b4d0` (file `0x15b4d0`).
/// The handler reads the invalid word through the packet-reader
/// helper (`0x555d20`) and drops the packet when nonzero (`cmp` at
/// file `0x15b527`); else it stages music id, nickname, and ranking
/// through `.data` slots `0x77969c`/`0x7796a8`/`0x7796a0` and forwards
/// `(0, 0, 0x7ed, 0x12)` into the ControlList UI queue (`0x478d50`,
/// file `0x15b575`). Observed with GNU objdump 2.47 slices plus
/// Python byte scans over the read-only 7.55 copy; no new REA dossier
/// filed — the field order is Memoryer corroboration against an
/// exe-verified read sequence. (2015 C→S has no client handler: the
/// same table maps index `0x0c` to the default case file `0x158937`.)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankNotification {
    /// True when the notice carries no rank (client drops it).
    pub invalid: bool,
    /// Ranked song id.
    pub music_id: i32,
    /// Ranked player nickname.
    pub nickname: String,
    /// New rank value.
    pub ranking: i32,
}

impl WireMessage for RankNotification {
    const COMMAND: u16 = 2029;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(4 + 4 + self.nickname.len() + 1 + 4);
        body.extend_from_slice(&i32::from(self.invalid).to_le_bytes());
        // Exe `FUN_0055b4d0` reads no field after a nonzero invalid word.
        if self.invalid {
            return body;
        }
        body.extend_from_slice(&self.music_id.to_le_bytes());
        body.extend_from_slice(&encode_null_terminated(&self.nickname, MAX_STRING_LEN));
        body.extend_from_slice(&self.ranking.to_le_bytes());
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < 4 {
            return Err(Error::TruncatedMessage {
                need: 4,
                have: body.len(),
            });
        }
        let invalid = i32::from_le_bytes([body[0], body[1], body[2], body[3]]) != 0;
        if invalid {
            return Ok(Self {
                invalid,
                music_id: 0,
                nickname: String::new(),
                ranking: 0,
            });
        }
        if body.len() < 8 {
            return Err(Error::TruncatedMessage {
                need: 8,
                have: body.len(),
            });
        }
        let music_id = i32::from_le_bytes([body[4], body[5], body[6], body[7]]);
        let (nickname, used) = decode_null_terminated(&body[8..], MAX_STRING_LEN)?;
        let tail = &body[8 + used..];
        if tail.len() < 4 {
            return Err(Error::TruncatedMessage {
                need: 8 + used + 4,
                have: body.len(),
            });
        }
        if tail.len() > 4 {
            return Err(Error::TrailingBytes(tail.len() - 4));
        }
        let ranking = i32::from_le_bytes([tail[0], tail[1], tail[2], tail[3]]);
        Ok(Self {
            invalid,
            music_id,
            nickname,
            ranking,
        })
    }
}

/// Rank movement arrow on a `MusicPlayRankingAnswer` row
/// (`Mozart.Metadata.RankDeltaType`, byte-backed: `Up = 0x00`,
/// `Down = 0x01`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RankDelta {
    /// Rank improved (or unchanged) since last time.
    Up = 0,
    /// Rank fell.
    Down = 1,
}

impl RankDelta {
    /// Interpret a raw delta byte. `None` means unknown.
    #[must_use]
    pub fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Up),
            1 => Some(Self::Down),
            _ => None,
        }
    }
}

/// One row of the `MusicPlayRankingAnswer` 2028 answer: a ranked
/// player's lanking line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankEntry {
    /// Leaderboard place (`0` marks a blank row: the exe pushes a
    /// zeroed row and reads no further fields for it).
    pub rank: i32,
    /// Ranked player nickname (UTF-8, null-terminated on the wire).
    pub nickname: String,
    /// Battles fought.
    pub battles: i32,
    /// Battles won.
    pub wins: i32,
    /// Win rate (Memoryer computes `win / battle`, truncated).
    pub win_rate: i32,
    /// Rank movement since last time.
    pub delta: RankDelta,
    /// Rank movement magnitude.
    pub rank_delta: i32,
}

impl Default for RankEntry {
    fn default() -> Self {
        Self {
            rank: 0,
            nickname: String::new(),
            battles: 0,
            wins: 0,
            win_rate: 0,
            delta: RankDelta::Up,
            rank_delta: 0,
        }
    }
}

/// Wire width of one [`RankEntry`] past a nonzero rank word:
/// null-terminated nickname + three `i32` + `u8` delta + `i32`.
fn encode_rank_entry(entry: &RankEntry) -> Vec<u8> {
    let mut body = entry.rank.to_le_bytes().to_vec();
    if entry.rank != 0 {
        body.extend_from_slice(&encode_null_terminated(&entry.nickname, MAX_STRING_LEN));
        body.extend_from_slice(&entry.battles.to_le_bytes());
        body.extend_from_slice(&entry.wins.to_le_bytes());
        body.extend_from_slice(&entry.win_rate.to_le_bytes());
        body.push(entry.delta as u8);
        body.extend_from_slice(&entry.rank_delta.to_le_bytes());
    }
    body
}

/// Cursor over a 2028 body; every read bounds-checks. Returns the
/// entry plus bytes consumed (`rank == 0` rows carry no further
/// fields, matching the exe's zeroed-row arm).
fn decode_rank_entry(body: &[u8]) -> Result<(RankEntry, usize), Error> {
    if body.len() < 4 {
        return Err(Error::TruncatedMessage {
            need: 4,
            have: body.len(),
        });
    }
    let rank = i32::from_le_bytes([body[0], body[1], body[2], body[3]]);
    if rank == 0 {
        return Ok((RankEntry::default(), 4));
    }
    let (nickname, name_used) = decode_null_terminated(&body[4..], MAX_STRING_LEN)?;
    let tail = &body[4 + name_used..];
    if tail.len() < 13 {
        return Err(Error::TruncatedMessage {
            need: 4 + name_used + 13,
            have: body.len(),
        });
    }
    let delta = RankDelta::from_code(tail[12]).ok_or(Error::InvalidField {
        field: "rank delta type",
        reason: "not 0 (Up) or 1 (Down)",
    })?;
    Ok((
        RankEntry {
            rank,
            nickname,
            battles: i32::from_le_bytes([tail[0], tail[1], tail[2], tail[3]]),
            wins: i32::from_le_bytes([tail[4], tail[5], tail[6], tail[7]]),
            win_rate: i32::from_le_bytes([tail[8], tail[9], tail[10], tail[11]]),
            delta,
            rank_delta: i32::from_le_bytes([tail[13], tail[14], tail[15], tail[16]]),
        },
        4 + name_used + 17,
    ))
}

/// `GetMusicPlayRanking` 2027 request: fetch the lanking board.
/// Empty body: the exe never sends this opcode (no `0x7eb` push or
/// dword anywhere in `OTwo.exe`, `O2Net32.dll`, `Player.dll`, or
/// `SendWebData.dll`), and Memoryer's `RankingController` handler
/// reads no request fields — the client fetch carries nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GetMusicPlayRanking;

impl WireMessage for GetMusicPlayRanking {
    const COMMAND: u16 = 2027;

    fn encode_body(&self) -> Vec<u8> {
        Vec::new()
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.is_empty() {
            Ok(Self)
        } else {
            Err(Error::TrailingBytes(body.len()))
        }
    }
}

/// `MusicPlayRankingAnswer` 2028 response: the lanking board.
///
/// Exe-verified handler VA `0x55b230` (file `0x15b230`, REA
/// `ev_7f09b7fa…`): one `i32` rank word, then — only when the word is
/// nonzero — a nickname string through the string-reader helper
/// (`0x555ea0`) plus three `i32` reads, one `u8` read, and one `i32`
/// read through the packet-reader helper (`0x555d20`; pushes at files
/// `0x15b302`/`0x15b30e`/`0x15b31a`/`0x15b326`/`0x15b335`), each row
/// staged into the rank-row vector at `0x77968c`; then an `i32` count
/// word, and — only when positive — that many rows in the same shape
/// (zero/negative counts paint no rows; a zero count paints ten blank
/// rows, a display fill the decoder reports as an empty list).
/// Dispatcher: base `0x7d3` index `0x19` holds entry `0x558545`
/// (address table file `0x158940`), whose stub relative-calls the
/// handler. Memoryer (`Messages/Responses/Ranking/
/// `MusicPlayRankingResponse.cs`): rank `int`, nickname string,
/// battles/wins/win-rate `int`s, `RankDeltaType` byte, rank-delta
/// `int`, with a leading self entry plus an `i32`-counted list — the
/// field order corroborates the exe read sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MusicPlayRankingAnswer {
    /// The viewer's own line (default when its rank word is zero).
    pub self_entry: RankEntry,
    /// Board lines in wire order.
    pub entries: Vec<RankEntry>,
}

impl WireMessage for MusicPlayRankingAnswer {
    const COMMAND: u16 = 2028;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = encode_rank_entry(&self.self_entry);
        let count = i32::try_from(self.entries.len()).unwrap_or(i32::MAX);
        body.extend_from_slice(&count.to_le_bytes());
        for entry in &self.entries {
            body.extend_from_slice(&encode_rank_entry(entry));
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let (self_entry, mut at) = decode_rank_entry(body)?;
        let rest = body.get(at..).ok_or(Error::TruncatedMessage {
            need: at.saturating_add(4),
            have: body.len(),
        })?;
        if rest.len() < 4 {
            return Err(Error::TruncatedMessage {
                need: at + 4,
                have: body.len(),
            });
        }
        let count = i32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]]);
        at += 4;
        let mut entries = Vec::new();
        if count > 0 {
            let count = usize::try_from(count).unwrap_or(usize::MAX);
            entries.reserve(count.min(1024));
            for _ in 0..count {
                let (entry, used) = decode_rank_entry(&body[at..])?;
                entries.push(entry);
                at += used;
            }
        }
        Ok(Self {
            self_entry,
            entries,
        })
    }
}

/// `GetMusicScoreList` 2030 request: fetch per-song best ranks.
/// Empty body: both exe send sites (`push 0; push 0x7ee`, files
/// `0xac427` and `0xb2644`, indirect `+0x5c` send calls) stage no
/// fields — the first gates on the menu-state word at `0x77ee86`
/// being `2` (load + compare files `0xac402`/`0xac417`), the second on
/// the seat byte at `0x77cd30` being nonzero (load file `0xb2622`),
/// both additionally gated on dword `0x779964` being zero (compares
/// files `0xac41c`/`0xb2639`). Memoryer's `RankingController`
/// handler reads no request fields either. The gate globals stay
/// OPEN (no labels pinned).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GetMusicScoreList;

impl WireMessage for GetMusicScoreList {
    const COMMAND: u16 = 2030;

    fn encode_body(&self) -> Vec<u8> {
        Vec::new()
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.is_empty() {
            Ok(Self)
        } else {
            Err(Error::TrailingBytes(body.len()))
        }
    }
}

/// One song's best ranks in the `MusicScoreListAnswer` 2031 answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MusicScoreRow {
    /// Song id (`u16`, as selected per room).
    pub music_id: u16,
    /// Best rank marks per difficulty in `Difficulty` order
    /// (EX/NX/HX/RX; `Mozart.Metadata.Rank`: 0 none, 1 F … 7 S,
    /// 8 Perfect).
    pub difficulty_ranks: [u8; 4],
}

impl MusicScoreRow {
    /// Rank byte for one chart difficulty.
    ///
    /// Claim D22 (`docs/claims/50-net.md:26`) pins the row scan at files
    /// `0x40d5b`–`0x40f4f`: the chooser reads `row[2 + d]` with `d`
    /// from the select entry's difficulty word (`0` Easy, `1` Normal,
    /// `2` Hard), then caches the byte at `0x7797c4` for the
    /// `Result_Imgs_Rank` frame. The fourth byte is Memoryer RX.
    ///
    /// Seam scope (`docs/live-path-reachability.md`): pure codec
    /// index helper with no runtime caller yet. No live path reaches
    /// it — the shell stages no 2031 → `Result_Imgs_Rank` chooser.
    /// Next step: wire the 2031 table into rank-frame selection;
    /// until then the byte order is pinned only at this seam.
    #[must_use]
    pub fn rank_for(self, difficulty: Difficulty) -> u8 {
        self.difficulty_ranks[difficulty as usize]
    }
}

/// Wire size of one [`MusicScoreRow`]: `u16` id + four rank bytes.
const MUSIC_SCORE_ROW_LEN: usize = 6;

/// `MusicScoreListAnswer` 2031 response: per-song best ranks.
///
/// Exe-verified handler VA `0x55b590` (file `0x15b590`, REA
/// `ev_299779a2…`): one `i32` result word — negative results skip
/// the rows and still forward — else a `u16` row count, then that many
/// 6-byte rows (`push 6` at file `0x15b5fa`, call `0x15b603`) pushed
/// into the per-song/difficulty best table at `0x779814` through
/// `FUN_004c5700` (which divides the vector span by 6), then forward
/// (`0x12`, 2031, 0, 0). So count and row width are exe-pinned; the
/// row split (`u16` music id + four rank bytes) is Memoryer shape
/// (`Messages/Responses/Ranking/MusicScoreEntry`: `ushort MusicId`
/// plus a `Difficulty → Rank` map, both byte-backed, with an
/// `Empty`-prefix collection = no length word, exactly four inline
/// values in `Enum.GetValues<Difficulty>()` order) against an
/// exe-verified width. The paint-path read that would pin the
/// per-byte difficulty order stays OPEN (next step: the result-screen
/// lookup over `0x779814`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MusicScoreListAnswer {
    /// Server result word (negative = no rows, still refresh).
    pub result: i32,
    /// Best-rank rows in wire order.
    pub rows: Vec<MusicScoreRow>,
}

impl WireMessage for MusicScoreListAnswer {
    const COMMAND: u16 = 2031;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(4 + 2 + self.rows.len() * MUSIC_SCORE_ROW_LEN);
        body.extend_from_slice(&self.result.to_le_bytes());
        let count = u16::try_from(self.rows.len()).unwrap_or(u16::MAX);
        body.extend_from_slice(&count.to_le_bytes());
        for row in &self.rows {
            body.extend_from_slice(&row.music_id.to_le_bytes());
            body.extend_from_slice(&row.difficulty_ranks);
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < 4 {
            return Err(Error::TruncatedMessage {
                need: 4,
                have: body.len(),
            });
        }
        let result = i32::from_le_bytes([body[0], body[1], body[2], body[3]]);
        if result < 0 {
            return Ok(Self {
                result,
                rows: Vec::new(),
            });
        }
        if body.len() < 6 {
            return Err(Error::TruncatedMessage {
                need: 6,
                have: body.len(),
            });
        }
        let count = usize::from(u16::from_le_bytes([body[4], body[5]]));
        let need = 6 + count * MUSIC_SCORE_ROW_LEN;
        if body.len() < need {
            return Err(Error::TruncatedMessage {
                need,
                have: body.len(),
            });
        }
        let mut rows = Vec::with_capacity(count);
        for index in 0..count {
            let at = 6 + index * MUSIC_SCORE_ROW_LEN;
            rows.push(MusicScoreRow {
                music_id: u16::from_le_bytes([body[at], body[at + 1]]),
                difficulty_ranks: [body[at + 2], body[at + 3], body[at + 4], body[at + 5]],
            });
        }
        Ok(Self { result, rows })
    }
}

/// `GetMusicMaxScore` 2032 request: fetch one song's best score.
///
/// The exe send (file `0x4151c`, in `FUN_0043e9b0`, REA
/// `ev_2e7c7bc9…`) pushes only the opcode (`push 0; push 0x7f0`,
/// indirect `+0x64` slot call) once the entry passes the music-list
/// membership predicate — no body bytes are staged at the site. The
/// two parameter words sit in adjacent globals by then: the selected
/// music id at `0x7797c0` (store file `0x41472`) and its note-count
/// word at `0x7797c2` (store file `0x414f2`). Memoryer
/// (`Messages/Requests/Ranking/MusicMaxScoreRequest.cs`) decodes
/// `ushort MusicId` + `ushort NoteCount`, which matches those two
/// staged words — so the request encodes them, but the wire transfer
/// of the globals through the `+0x64` send slot is unobserved and
/// stays OPEN (next step: trace the `+0x64` slot helper's body
/// mechanism, e.g. at the Authorize site file `0x74529`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GetMusicMaxScore {
    /// Song id to look up.
    pub music_id: u16,
    /// Note count selecting the difficulty (EX/NX/HX match).
    pub note_count: u16,
}

/// Body length of [`GetMusicMaxScore`]: `u16` + `u16`.
const GET_MUSIC_MAX_SCORE_BODY_LEN: usize = 4;

impl WireMessage for GetMusicMaxScore {
    const COMMAND: u16 = 2032;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(GET_MUSIC_MAX_SCORE_BODY_LEN);
        body.extend_from_slice(&self.music_id.to_le_bytes());
        body.extend_from_slice(&self.note_count.to_le_bytes());
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < GET_MUSIC_MAX_SCORE_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: GET_MUSIC_MAX_SCORE_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > GET_MUSIC_MAX_SCORE_BODY_LEN {
            return Err(Error::TrailingBytes(
                body.len() - GET_MUSIC_MAX_SCORE_BODY_LEN,
            ));
        }
        Ok(Self {
            music_id: u16::from_le_bytes([body[0], body[1]]),
            note_count: u16::from_le_bytes([body[2], body[3]]),
        })
    }
}

/// `MusicMaxScoreAnswer` 2033 response: one song's best score.
///
/// Exe-verified handler VA `0x55b640` (file `0x15b640`, REA
/// `ev_45b5f508…`): one `i32` invalid word — nonzero skips the
/// packet — else one `u32` max-score read straight into `0x7797c8`
/// (push file `0x15b668`, call `0x15b672`), then the dialog-7 gate:
/// forward (`0x11`, 2033, 0, 0) only while the ControlList parent
/// (`0x762b44`) shows dialog kind 7. Dispatcher index `0x1e` holds
/// entry `0x558578`, whose stub relative-calls the handler. Memoryer
/// (`Messages/Responses/Ranking/MusicMaxScoreResponse.cs`): bool
/// `Invalid` as `i32` + `u32 MaxScore` — corroborates the two-word
/// shape against the exe-verified read sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MusicMaxScoreAnswer {
    /// True when the score carries no value (client drops it).
    pub invalid: bool,
    /// Best score on the song.
    pub max_score: u32,
}

/// Body length of [`MusicMaxScoreAnswer`]: `i32` + `u32`.
const MUSIC_MAX_SCORE_ANSWER_BODY_LEN: usize = 8;

impl WireMessage for MusicMaxScoreAnswer {
    const COMMAND: u16 = 2033;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(MUSIC_MAX_SCORE_ANSWER_BODY_LEN);
        body.extend_from_slice(&i32::from(self.invalid).to_le_bytes());
        // Exe `FUN_0055b640` reads the score word only on a zero invalid word.
        if !self.invalid {
            body.extend_from_slice(&self.max_score.to_le_bytes());
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < 4 {
            return Err(Error::TruncatedMessage {
                need: 4,
                have: body.len(),
            });
        }
        let invalid = i32::from_le_bytes([body[0], body[1], body[2], body[3]]) != 0;
        if invalid {
            return Ok(Self {
                invalid,
                max_score: 0,
            });
        }
        if body.len() < MUSIC_MAX_SCORE_ANSWER_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: MUSIC_MAX_SCORE_ANSWER_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > MUSIC_MAX_SCORE_ANSWER_BODY_LEN {
            return Err(Error::TrailingBytes(
                body.len() - MUSIC_MAX_SCORE_ANSWER_BODY_LEN,
            ));
        }
        Ok(Self {
            invalid,
            max_score: u32::from_le_bytes([body[4], body[5], body[6], body[7]]),
        })
    }
}

/// `SendWaitingMessage` 3011 request: raw chat bytes fill the whole
/// body — no length prefix, no terminator, and an empty body sends an
/// empty line. Memoryer (`Messages/Requests/Messaging/
/// `SendWaitingMessageRequest.cs`) carries one
/// `CollectionMessageField(order: 0)` byte array; Encore 1.0.0
/// `DefaultMessageCodec` encodes `abc` as body `61 62 63` and an empty
/// array as the bare opcode (`C3 0B` + no body), both round-tripping
/// through its decoder. The exe stages five send sites that push opcode
/// 3011 with a zero word then send indirectly (files `0xb9385`,
/// `0xb95b4`, `0xb9742`, `0xe1aa6`, `0xe1ff7`,
/// `ev_130b4726ca4f7075f8526a05fda5d876`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendWaitingMessage {
    /// Chat text bytes (client encoding; opaque on the wire).
    pub content: Vec<u8>,
}

impl SendWaitingMessage {
    /// Chat text as UTF-8 with invalid sequences replaced.
    #[must_use]
    pub fn content_text(&self) -> Cow<'_, str> {
        String::from_utf8_lossy(&self.content)
    }
}

impl WireMessage for SendWaitingMessage {
    const COMMAND: u16 = 3011;

    fn encode_body(&self) -> Vec<u8> {
        self.content.clone()
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        Ok(Self {
            content: body.to_vec(),
        })
    }
}

/// One waiting-room chat line: NUL-terminated sender, NUL-terminated
/// content, then the seat byte. Exe `FUN_0055e740`/`FUN_0055eca0`
/// (ev_7282858e) read sender and content through `FUN_00555ea0`, then
/// one byte (`FUN_00555d20`, size 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingChatLine {
    /// Chatter nickname (UTF-8, null-terminated on the wire).
    pub sender: String,
    /// Chat text bytes (client encoding; opaque on the wire).
    pub content: Vec<u8>,
    /// Sender seat index (matches `MessagingController`, which fills it
    /// from the room slot list).
    pub member_id: u8,
}

impl WaitingChatLine {
    /// Chat text as UTF-8 with invalid sequences replaced.
    #[must_use]
    pub fn content_text(&self) -> Cow<'_, str> {
        String::from_utf8_lossy(&self.content)
    }
}

fn encode_chat_line(line: &WaitingChatLine) -> Vec<u8> {
    let mut body = encode_null_terminated(&line.sender, MAX_STRING_LEN);
    body.extend_from_slice(&line.content);
    body.push(0);
    body.push(line.member_id);
    body
}

fn decode_chat_line_body(body: &[u8]) -> Result<WaitingChatLine, Error> {
    let (sender, used) = decode_null_terminated(body, MAX_STRING_LEN)?;
    // Exe `FUN_0055e740`/`FUN_0055eca0` read sender string, content
    // string (`FUN_00555ea0`) and then one seat byte.
    let tail = body.get(used..).ok_or(Error::TruncatedMessage {
        need: used.saturating_add(1),
        have: body.len(),
    })?;
    let Some(end) = tail.iter().position(|byte| *byte == 0) else {
        return Err(Error::TruncatedMessage {
            need: used.saturating_add(tail.len()).saturating_add(1),
            have: body.len(),
        });
    };
    let seat_at = used + end + 1;
    let Some(member_id) = body.get(seat_at).copied() else {
        return Err(Error::TruncatedMessage {
            need: seat_at + 1,
            have: body.len(),
        });
    };
    Ok(WaitingChatLine {
        sender,
        content: tail[..end].to_vec(),
        member_id,
    })
}

/// `WaitingUserMessage` 3012 response: a chat line from a player.
/// Exe handler `FUN_0055e740` (file `0x15e740`, ev_7282858e) reads
/// sender string, content string, then one seat byte; Memoryer names
/// the three fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingUserMessage {
    /// Chatter nickname.
    pub sender: String,
    /// Chat text bytes.
    pub content: Vec<u8>,
    /// Sender seat index.
    pub member_id: u8,
}

impl WaitingUserMessage {
    /// Chat text as UTF-8 with invalid sequences replaced.
    #[must_use]
    pub fn content_text(&self) -> Cow<'_, str> {
        String::from_utf8_lossy(&self.content)
    }

    fn line(&self) -> WaitingChatLine {
        WaitingChatLine {
            sender: self.sender.clone(),
            content: self.content.clone(),
            member_id: self.member_id,
        }
    }

    fn from_line(line: WaitingChatLine) -> Self {
        Self {
            sender: line.sender,
            content: line.content,
            member_id: line.member_id,
        }
    }
}

impl WireMessage for WaitingUserMessage {
    const COMMAND: u16 = 3012;

    fn encode_body(&self) -> Vec<u8> {
        encode_chat_line(&self.line())
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        decode_chat_line_body(body).map(Self::from_line)
    }
}

/// `WaitingAdminMessage` 3013 response: a chat line from an
/// administrator. Same three-field read as 3012 (`FUN_0055eca0`,
/// file `0x15eca0`, ev_7282858e; posts `0xbc5`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingAdminMessage {
    /// Chatter nickname.
    pub sender: String,
    /// Chat text bytes.
    pub content: Vec<u8>,
    /// Sender seat index.
    pub member_id: u8,
}

impl WaitingAdminMessage {
    /// Chat text as UTF-8 with invalid sequences replaced.
    #[must_use]
    pub fn content_text(&self) -> Cow<'_, str> {
        String::from_utf8_lossy(&self.content)
    }

    fn line(&self) -> WaitingChatLine {
        WaitingChatLine {
            sender: self.sender.clone(),
            content: self.content.clone(),
            member_id: self.member_id,
        }
    }

    fn from_line(line: WaitingChatLine) -> Self {
        Self {
            sender: line.sender,
            content: line.content,
            member_id: line.member_id,
        }
    }
}

impl WireMessage for WaitingAdminMessage {
    const COMMAND: u16 = 3013;

    fn encode_body(&self) -> Vec<u8> {
        encode_chat_line(&self.line())
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        decode_chat_line_body(body).map(Self::from_line)
    }
}

/// Slot action (`Encore.Metadata.Room.RoomSlotActionType`, byte).
///
/// The 7.55 client branches exactly these three values (handler entry
/// file `0x15e120`: compare at files `0x15e166`/`0x15e16f`/`0x15e178`);
/// code 1 has no branch and drops like any other unknown value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RoomSlotAction {
    /// Seat opened.
    SlotUnlocked = 0,
    /// Seat locked.
    SlotLocked = 2,
    /// Occupant kicked.
    PlayerKicked = 3,
}

impl RoomSlotAction {
    /// Interpret a raw action byte. `None` means unknown.
    #[must_use]
    pub fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::SlotUnlocked),
            2 => Some(Self::SlotLocked),
            3 => Some(Self::PlayerKicked),
            _ => None,
        }
    }
}

/// `RoomSlotUpdate` 3009 event: one waiting-room seat changed.
///
/// Two bytes: `u8` seat index, then the [`RoomSlotAction`] byte.
/// Memoryer (`Messages/Events/Waiting/RoomSlotUpdateEventData.cs`):
/// byte `Index` (order 0), `RoomSlotActionType` (order 1). Exe-verified
/// handler at file `0x15e120`: two size-1 reads through the
/// packet-reader helper (`0x555d20`, sizes pushed at files
/// `0x15e133`/`0x15e141`), index guard `< 8` (compare at file
/// `0x15e153`, drop past file `0x15e158`), then the 0/2/3 action
/// switch — unlock stamps the seat flag `0`, lock stamps `2`
/// (decrementing the open-seat count at `0x7789f4`), kick refreshes
/// the member table — each arm forwarding `(0x12, 3009, index,
/// action)` into the UI event queue (`0x478d50`, pushes at files
/// `0x15e1aa`/`0x15e1e5`/`0x15e2af`). Observed with GNU objdump 2.47
/// slices plus Python byte scans over the read-only 7.55 copy; no new
/// REA dossier filed. Memoryer shapes are corroboration until the
/// per-field exe builder proof lands (the S→C read side above is the
/// byte-verified part).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoomSlotUpdate {
    /// Seat index (`< 8`; the exe drops wider values).
    pub index: u8,
    /// Raw action byte; see [`RoomSlotAction::from_code`].
    pub action_code: u8,
}

/// Body length of [`RoomSlotUpdate`]: 1 + 1.
const ROOM_SLOT_UPDATE_BODY_LEN: usize = 2;

/// Highest seat index the exe handler accepts (`cmp 8`, file
/// `0x15e153`).
const MAX_SLOT_INDEX: u8 = 7;

impl RoomSlotUpdate {
    /// Interpret the action byte. `None` means unknown.
    #[must_use]
    pub fn action(self) -> Option<RoomSlotAction> {
        RoomSlotAction::from_code(self.action_code)
    }
}

impl WireMessage for RoomSlotUpdate {
    const COMMAND: u16 = 3009;

    fn encode_body(&self) -> Vec<u8> {
        vec![self.index, self.action_code]
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < ROOM_SLOT_UPDATE_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: ROOM_SLOT_UPDATE_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > ROOM_SLOT_UPDATE_BODY_LEN {
            return Err(Error::TrailingBytes(body.len() - ROOM_SLOT_UPDATE_BODY_LEN));
        }
        if body[0] > MAX_SLOT_INDEX {
            return Err(Error::InvalidField {
                field: "slot index",
                reason: "not below 8",
            });
        }
        if RoomSlotAction::from_code(body[1]).is_none() {
            return Err(Error::InvalidField {
                field: "slot action",
                reason: "not 0, 2, or 3",
            });
        }
        Ok(Self {
            index: body[0],
            action_code: body[1],
        })
    }
}

/// 2001/2003/3003/3004/3009 core codecs.
///
/// Fresh 7.55 exe pins (OTwo.exe sha256 `83a04541…c823b`):
/// `FUN_0055b710`/`FUN_0055b780` 2003 list and row (ev_e15b03e9),
/// `FUN_0055cad0` 3003 join (ev_9916966e), `FUN_0055d420` 3004 join
/// event (ev_71680f7f), `FUN_0055d820` 3007 leave and `FUN_0055ca00`
/// 3001 (ev_f89c8f05). Seam: these are pure codec guards; no runtime
/// caller reads beyond the decode seam (`docs/live-path-reachability.md`).
#[cfg(test)]
mod room_list_tests {
    use super::*;
    use crate::frame::decode_frame;
    use crate::message::{GameMode, KeyMode};

    fn lobby() -> RoomListEntry {
        RoomListEntry {
            number: 3,
            state_code: 1,
            title: " Friday Jam ".to_owned(),
            has_password: true,
            music_id: 757,
            difficulty: 2,
            key_mode: 2,
            game_mode: 1,
            speed: 0,
            capacity: 8,
            user_count: 5,
            min_level: 0,
            max_level: 10,
            skills: vec![11, 22],
            premium: false,
            room_type: 0,
        }
    }

    #[test]
    fn room_round_trips_through_frame() {
        let list = RoomList {
            rooms: vec![lobby()],
        };
        let frame = decode_frame(&list.encode()).unwrap();
        assert_eq!(frame.id, 2003);
        let back = RoomList::decode_frame(&frame).unwrap();
        assert_eq!(back, list);
        assert_eq!(
            RoomState::from_code(back.rooms[0].state_code),
            Some(RoomState::Waiting)
        );
        assert_eq!(
            Difficulty::from_code(back.rooms[0].difficulty),
            Some(Difficulty::Hx)
        );
        assert_eq!(
            KeyMode::from_u8(back.rooms[0].key_mode),
            Ok(KeyMode::SevenKeys)
        );
        assert_eq!(
            GameMode::from_u8(back.rooms[0].game_mode),
            Ok(GameMode::Live)
        );
        assert_eq!(
            GameSpeed::from_code(back.rooms[0].speed),
            Some(GameSpeed::X05)
        );
    }

    #[test]
    fn room_names_all_mode_codes() {
        assert_eq!(RoomState::from_code(0), Some(RoomState::Unavailable));
        assert_eq!(RoomState::from_code(9), None);
        assert_eq!(Difficulty::from_code(3), Some(Difficulty::Rx));
        assert_eq!(KeyMode::from_u8(0), Ok(KeyMode::ThreeKeys));
        assert_eq!(GameMode::from_u8(1), Ok(GameMode::Live));
        assert_eq!(GameSpeed::from_code(0), Some(GameSpeed::X05));
        assert_eq!(GameSpeed::from_code(1), Some(GameSpeed::X10));
        assert_eq!(GameSpeed::from_code(5), Some(GameSpeed::X30));
        assert_eq!(GameSpeed::from_code(12), None);
    }

    #[test]
    fn room_state_names_each_wire_value() {
        // Icon frames render the raw byte (file 0x968ae), so the
        // discriminants must equal the wire values one to one.
        assert_eq!(RoomState::Unavailable as u8, 0);
        assert_eq!(RoomState::Waiting as u8, 1);
        assert_eq!(RoomState::Playing as u8, 2);
        assert_eq!(RoomState::from_code(0), Some(RoomState::Unavailable));
        assert_eq!(RoomState::from_code(1), Some(RoomState::Waiting));
        assert_eq!(RoomState::from_code(2), Some(RoomState::Playing));
        assert_eq!(RoomState::from_code(3), None);
        assert_eq!(RoomState::from_code(0xFF), None);
    }

    #[test]
    fn difficulty_names_each_wire_value() {
        // The exe indexes the level table with the raw byte (files
        // 0x125c52 et al.), so ordinals 0..3 must stay contiguous.
        for (code, name) in [
            (0, Difficulty::Ex),
            (1, Difficulty::Nx),
            (2, Difficulty::Hx),
            (3, Difficulty::Rx),
        ] {
            assert_eq!(name as u8, code);
            assert_eq!(Difficulty::from_code(code), Some(name));
        }
        assert_eq!(Difficulty::from_code(4), None);
        assert_eq!(Difficulty::from_code(0xFF), None);
    }

    #[test]
    fn game_speed_names_each_wire_value() {
        // Icon cells follow label order (file 0x96751: twelve cells per
        // difficulty row), so each discriminant must equal its code.
        for (code, name) in [
            (0, GameSpeed::X05),
            (1, GameSpeed::X10),
            (2, GameSpeed::X15),
            (3, GameSpeed::X20),
            (4, GameSpeed::X25),
            (5, GameSpeed::X30),
            (6, GameSpeed::X35),
            (7, GameSpeed::X40),
            (8, GameSpeed::X45),
            (9, GameSpeed::X50),
            (10, GameSpeed::X60),
            (11, GameSpeed::Xr),
        ] {
            assert_eq!(name as u8, code);
            assert_eq!(GameSpeed::from_code(code), Some(name));
        }
        assert_eq!(GameSpeed::from_code(12), None);
        assert_eq!(GameSpeed::from_code(0xFF), None);
    }

    #[test]
    fn game_speed_codes_round_trip() {
        let all = [
            GameSpeed::X05,
            GameSpeed::X10,
            GameSpeed::X15,
            GameSpeed::X20,
            GameSpeed::X25,
            GameSpeed::X30,
            GameSpeed::X35,
            GameSpeed::X40,
            GameSpeed::X45,
            GameSpeed::X50,
            GameSpeed::X60,
            GameSpeed::Xr,
        ];
        for speed in all {
            assert_eq!(GameSpeed::from_code(speed as u8), Some(speed));
        }
    }

    #[test]
    fn om_icon_frame_one_covers_levels_0_to_4() {
        // Band table entries for levels 0..4 are all 0 (file
        // 0x126d18), and jump-table slot 0 returns frame 1.
        for level in 0..=4_u16 {
            assert_eq!(om_icon_frame(level), 1);
        }
    }

    #[test]
    fn om_icon_frame_two_starts_at_level_5() {
        // The 4→5 cut and the whole 5..8 run (table bytes 0x126d1d..).
        assert_eq!(om_icon_frame(4), 1);
        for level in 5..=8_u16 {
            assert_eq!(om_icon_frame(level), 2);
        }
    }

    #[test]
    fn om_icon_frame_three_starts_at_level_9() {
        // The 8→9 cut and the whole 9..12 run; 12 is the last table
        // index before the mapper's >12 default.
        assert_eq!(om_icon_frame(8), 2);
        for level in 9..=12_u16 {
            assert_eq!(om_icon_frame(level), 3);
        }
    }

    #[test]
    fn om_icon_frame_four_starts_at_level_13() {
        // The 12→13 cut rides the mapper's bound (compare at file
        // 0x126cc7), so every level past the 13-entry table lands on 4.
        assert_eq!(om_icon_frame(12), 3);
        for level in [13, 14, 27, 100, u16::MAX] {
            assert_eq!(om_icon_frame(level), 4);
        }
    }

    // Exe `FUN_0055b780` title slot is 0x80 bytes (ev_e15b03e9), not 21.
    #[test]
    fn title_truncates_to_cap() {
        let mut short = lobby();
        short.title = "x".repeat(40);
        let back = RoomList::decode_body(
            &RoomList {
                rooms: vec![short.clone()],
            }
            .encode_body(),
        )
        .unwrap();
        assert_eq!(back.rooms[0].title, short.title);
        let mut room = lobby();
        room.title = "x".repeat(200);
        let back = RoomList::decode_body(&RoomList { rooms: vec![room] }.encode_body()).unwrap();
        assert_eq!(back.rooms[0].title.len(), ROOM_TITLE_LEN - 1);
    }

    #[test]
    fn empty_list_decodes() {
        let list = RoomList::decode_body(&[0x00, 0x00, 0x00, 0x00]).unwrap();
        assert!(list.rooms.is_empty());
    }

    #[test]
    fn rejects_negative_room_count() {
        assert_eq!(
            RoomList::decode_body(&[0xFF, 0xFF, 0xFF, 0xFF]),
            Err(Error::InvalidField {
                field: "room count",
                reason: "negative"
            })
        );
    }

    fn member() -> RoomMember {
        RoomMember {
            nickname: "host".to_owned(),
            level: 12,
            gender: 1,
            gem: 30,
            master: true,
            team: 0,
            ready: true,
            music_state: 0,
            equipment: [0; 17],
            music_ids: vec![757],
            cash_point: 40,
            free_pass: 0,
            playing_state: 2,
            administrator: false,
            super_manager: false,
        }
    }

    fn joined() -> JoinedRoom {
        let mut slots = vec![
            RoomSlot {
                index: 0,
                state_code: 1,
                member: Some(member()),
            },
            RoomSlot {
                index: 1,
                state_code: 0,
                member: None,
            },
            RoomSlot {
                index: 2,
                state_code: 2,
                member: None,
            },
        ];
        for index in 3..7u8 {
            slots.push(RoomSlot {
                index,
                state_code: 0,
                member: None,
            });
        }
        JoinedRoom {
            member_id: 1,
            team: 0,
            title: "Evening".to_owned(),
            music_id: 757,
            arena: 0,
            key_mode: 2,
            game_mode: 0,
            difficulty: 2,
            speed: 1,
            has_super_manager: false,
            user_count: 1,
            slots,
            skills: vec![5],
            premium: false,
            champion: None,
            champion_streak: None,
        }
    }

    #[test]
    fn join_request_round_trips() {
        let request = JoinRoom {
            number: 3,
            music_state: 0,
            password: String::new(),
        };
        let frame = decode_frame(&request.encode()).unwrap();
        assert_eq!(frame.id, 3002);
        assert_eq!(JoinRoom::decode_frame(&frame), Ok(request));
    }

    // OPEN: 3002 empty-password 4-byte pad is capture-pinned; send builder behind 0x4900ce virtual send not read (ev_d57f6ad7). Next: decompile that builder.
    #[test]
    fn matched_join_sends_the_exe_empty_password_padding() {
        let request = JoinRoom {
            number: 0,
            music_state: 0,
            password: String::new(),
        };
        let frame = decode_frame(&request.encode()).unwrap();
        assert_eq!(frame.payload, vec![0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(JoinRoom::decode_frame(&frame), Ok(request));
    }

    #[test]
    fn join_names_all_results() {
        assert_eq!(JoinResult::from_code(0), Some(JoinResult::Success));
        assert_eq!(
            JoinResult::from_code(0xFFFF_FFFD),
            Some(JoinResult::InvalidPassword)
        );
        assert_eq!(JoinResult::from_code(0xFFFF_FFFA), Some(JoinResult::Full));
        assert_eq!(
            JoinResult::from_code(0xFFFF_FFF8),
            Some(JoinResult::InvalidNumber)
        );
        assert_eq!(JoinResult::from_code(77), None);
        assert_eq!(RoomSlotState::from_code(1), Some(RoomSlotState::Occupied));
        assert_eq!(RoomSlotState::from_code(9), None);
    }

    #[test]
    fn join_response_round_trips_with_mixed_slots() {
        let response = JoinRoomResponse {
            result_code: 0,
            room: Some(joined()),
        };
        let frame = decode_frame(&response.encode()).unwrap();
        assert_eq!(frame.id, 3003);
        let back = JoinRoomResponse::decode_frame(&frame).unwrap();
        assert_eq!(back, response);
        assert_eq!(back.room.as_ref().unwrap().slots.len(), 7);
        assert_eq!(
            back.room.as_ref().unwrap().slots[0]
                .member
                .as_ref()
                .unwrap()
                .nickname,
            "host"
        );
        assert!(back.room.as_ref().unwrap().slots[1].member.is_none());
    }

    #[test]
    // Exe `FUN_0055cad0` case -6 posts the error caption and no room (ev_9916966e).
    fn join_failure_carries_no_room() {
        let response = JoinRoomResponse::decode_body(&[0xFA, 0xFF, 0xFF, 0xFF]).unwrap();
        assert_eq!(response.result_code, 0xFFFF_FFFA);
        assert_eq!(
            JoinResult::from_code(response.result_code),
            Some(JoinResult::Full)
        );
        assert_eq!(response.room, None);
    }

    #[test]
    fn join_response_rejects_short_body() {
        assert_eq!(
            JoinRoomResponse::decode_body(&[0x00, 0x00]),
            Err(Error::TruncatedMessage { need: 4, have: 2 })
        );
    }

    #[test]
    fn rejects_bad_password_flag() {
        let room = lobby();
        let mut body = vec![0x01, 0x00, 0x00, 0x00];
        push_room_entry(&mut body, &room);
        // Password flag sits after number + state + title + terminator.
        let at = 4 + 4 + 1 + room.title.len() + 1;
        body[at] = 0x02;
        assert_eq!(
            RoomList::decode_body(&body),
            Err(Error::InvalidField {
                field: "room password flag",
                reason: "not 0 or 1"
            })
        );
    }
}

/// Waiting-room chat 3011/3012/3013 codecs.
///
/// Exe read shapes: `FUN_0055e740` = sender string + content string +
/// seat byte (ev_7282858e). Seam: pure codec guards.
#[cfg(test)]
mod waiting_chat_tests {
    use super::*;
    use crate::frame::decode_frame;

    #[test]
    fn send_carries_raw_bytes_verbatim() {
        // Encore vector: `C7 D1 B1 DB` encodes bare (opcode `C3 0B` + body).
        let message = SendWaitingMessage {
            content: vec![0xC7, 0xD1, 0xB1, 0xDB],
        };
        assert_eq!(message.encode_body(), vec![0xC7, 0xD1, 0xB1, 0xDB]);
        let frame = decode_frame(&message.encode()).unwrap();
        assert_eq!(frame.id, 3011);
        assert_eq!(SendWaitingMessage::decode_frame(&frame), Ok(message));
    }

    #[test]
    fn send_empty_body_is_an_empty_line() {
        let message = SendWaitingMessage {
            content: Vec::new(),
        };
        assert_eq!(message.encode(), vec![0x04, 0x00, 0xC3, 0x0B]);
        assert_eq!(SendWaitingMessage::decode_body(&[]), Ok(message));
    }

    #[test]
    fn user_message_matches_encore_vector() {
        // Named decoder #898: `docs/net-protocol.md` §4c 3012 — ten
        // receive sites push 3012 beside parent `0x762B44` from file
        // `0x15e601`. Encore vector: (`ab`, `abc`, seat 5) -> body below.
        let message = WaitingUserMessage {
            sender: "ab".to_owned(),
            content: vec![0x61, 0x62, 0x63],
            member_id: 5,
        };
        assert_eq!(
            message.encode_body(),
            vec![0x61, 0x62, 0x00, 0x61, 0x62, 0x63, 0x00, 0x05]
        );
        let frame = decode_frame(&message.encode()).unwrap();
        assert_eq!(frame.id, 3012);
        assert_eq!(WaitingUserMessage::decode_frame(&frame), Ok(message));
    }

    #[test]
    fn admin_message_matches_encore_vector() {
        // Named decoder #898: `docs/net-protocol.md` §4c 3013 — three
        // receive sites push 3013 beside parent `0x762B44` from file
        // `0x15f051`. Encore vector: (`ab`, `a`, seat 7) -> body below.
        let message = WaitingAdminMessage {
            sender: "ab".to_owned(),
            content: vec![0x61],
            member_id: 7,
        };
        assert_eq!(
            message.encode_body(),
            vec![0x61, 0x62, 0x00, 0x61, 0x00, 0x07]
        );
        let frame = decode_frame(&message.encode()).unwrap();
        assert_eq!(frame.id, 3013);
        assert_eq!(WaitingAdminMessage::decode_frame(&frame), Ok(message));
    }

    #[test]
    fn empty_line_decodes_sender_plus_seat() {
        // Encore vector: empty user message -> body `00 00`.
        let message = WaitingUserMessage::decode_body(&[0x00, 0x00, 0x00]).unwrap();
        assert_eq!(message.sender, String::new());
        assert!(message.content.is_empty());
        assert_eq!(message.member_id, 0);
    }

    #[test]
    fn rejects_line_without_seat_byte() {
        assert_eq!(
            WaitingUserMessage::decode_body(&[0x61, 0x62, 0x00]),
            Err(Error::TruncatedMessage { need: 4, have: 3 })
        );
    }

    #[test]
    fn rejects_line_without_sender_terminator() {
        assert_eq!(
            WaitingAdminMessage::decode_body(&[0x61, 0x62, 0x05]),
            Err(Error::TruncatedMessage { need: 4, have: 3 })
        );
    }

    #[test]
    fn content_text_replaces_invalid_utf8() {
        let message = SendWaitingMessage {
            content: vec![0xC7, 0xD1],
        };
        assert_eq!(message.content_text(), "\u{FFFD}\u{FFFD}");
    }
}

/// 3009 slot-update codec.
///
/// Exe `FUN_0055e120` (file `0x15e120`, ev_71680f7f): two 1-byte reads
/// (files `0x15e133`/`0x15e141`), index guard `< 8` (`0x15e153`), action
/// arms 0/2/3; code 1 drops. Seam: pure codec guards.
#[cfg(test)]
mod slot_update_tests {
    use super::*;
    use crate::command::Event;
    use crate::frame::decode_frame;

    #[test]
    fn lock_encodes_index_then_action() {
        let update = RoomSlotUpdate {
            index: 2,
            action_code: 2,
        };
        assert_eq!(update.encode_body(), vec![0x02, 0x02]);
        assert_eq!(update.action(), Some(RoomSlotAction::SlotLocked));
        let frame = decode_frame(&update.encode()).unwrap();
        assert_eq!(frame.id, 3009);
        assert_eq!(frame.id, Event::RoomSlotUpdate as u16);
        assert_eq!(RoomSlotUpdate::decode_frame(&frame), Ok(update));
    }

    #[test]
    fn unlock_and_kick_name_their_actions() {
        assert_eq!(
            RoomSlotUpdate::decode_body(&[0x00, 0x00]),
            Ok(RoomSlotUpdate {
                index: 0,
                action_code: 0,
            })
        );
        let kick = RoomSlotUpdate::decode_body(&[0x07, 0x03]).unwrap();
        assert_eq!(kick.action(), Some(RoomSlotAction::PlayerKicked));
        assert_eq!(
            RoomSlotAction::from_code(0),
            Some(RoomSlotAction::SlotUnlocked)
        );
        assert_eq!(RoomSlotAction::from_code(1), None);
        assert_eq!(RoomSlotAction::from_code(4), None);
    }

    #[test]
    fn rejects_short_body() {
        assert_eq!(
            RoomSlotUpdate::decode_body(&[0x02]),
            Err(Error::TruncatedMessage { need: 2, have: 1 })
        );
    }

    #[test]
    fn rejects_trailing_bytes() {
        assert_eq!(
            RoomSlotUpdate::decode_body(&[0x02, 0x02, 0x00]),
            Err(Error::TrailingBytes(1))
        );
    }

    #[test]
    fn rejects_wide_index() {
        assert_eq!(
            RoomSlotUpdate::decode_body(&[0x08, 0x02]),
            Err(Error::InvalidField {
                field: "slot index",
                reason: "not below 8"
            })
        );
    }

    #[test]
    fn rejects_unknown_action() {
        assert_eq!(
            RoomSlotUpdate::decode_body(&[0x02, 0x01]),
            Err(Error::InvalidField {
                field: "slot action",
                reason: "not 0, 2, or 3"
            })
        );
    }
}

/// Main-room chat 2012/2013/2014 and whisper 2017/2018/2019 codecs.
///
/// Exe shapes: `FUN_0055bfa0` 2013 and `FUN_0055c020` 2014 read two
/// NUL-terminated strings (ev_7282858e); `FUN_0055c190` 2018 reads an
/// i32 word then one string on nonzero, two strings on zero;
/// `FUN_0055c280` 2019 reads two strings. Seam: pure codec guards.
#[cfg(test)]
mod main_room_chat_tests {
    use super::*;
    use crate::frame::decode_frame;

    #[test]
    fn send_carries_raw_bytes_verbatim() {
        let message = SendMainRoomMessage {
            content: vec![0xC7, 0xD1, 0xB1, 0xDB],
        };
        assert_eq!(message.encode_body(), vec![0xC7, 0xD1, 0xB1, 0xDB, 0x00]);
        let frame = decode_frame(&message.encode()).unwrap();
        assert_eq!(frame.id, 2012);
        assert_eq!(SendMainRoomMessage::decode_frame(&frame), Ok(message));
    }

    #[test]
    fn send_empty_body_is_an_empty_line() {
        let message = SendMainRoomMessage {
            content: Vec::new(),
        };
        assert_eq!(message.encode_body(), vec![0x00]);
        assert_eq!(SendMainRoomMessage::decode_body(&[0]), Ok(message));
        assert_eq!(
            SendMainRoomMessage::decode_body(b"hi\0")
                .unwrap()
                .content_text(),
            "hi"
        );
    }

    #[test]
    fn user_message_carries_sender_plus_raw_content() {
        // Named decoder #898: `docs/net-protocol.md` §4c 2013 —
        // handler file `0x15bfa0` reads sender then content to end.
        let message = MainRoomUserMessage {
            sender: "ab".to_owned(),
            content: vec![0x61, 0x62, 0x63],
        };
        assert_eq!(
            message.encode_body(),
            vec![0x61, 0x62, 0x00, 0x61, 0x62, 0x63, 0x00]
        );
        let frame = decode_frame(&message.encode()).unwrap();
        assert_eq!(frame.id, 2013);
        assert_eq!(MainRoomUserMessage::decode_frame(&frame), Ok(message));
    }

    #[test]
    fn admin_message_carries_sender_plus_raw_content() {
        // Named decoder #898: `docs/net-protocol.md` §4c 2014 —
        // three receive sites at files `0x15c075`/`0x15c11a`/`0x15c151`.
        let message = MainRoomAdminMessage {
            sender: "ab".to_owned(),
            content: vec![0x61],
        };
        assert_eq!(message.encode_body(), vec![0x61, 0x62, 0x00, 0x61, 0x00]);
        let frame = decode_frame(&message.encode()).unwrap();
        assert_eq!(frame.id, 2014);
        assert_eq!(MainRoomAdminMessage::decode_frame(&frame), Ok(message));
    }

    #[test]
    fn empty_line_decodes_sender_with_empty_content() {
        let message = MainRoomUserMessage::decode_body(&[0x00]).unwrap();
        assert_eq!(message.sender, String::new());
        assert!(message.content.is_empty());
    }

    #[test]
    fn unterminated_sender_decodes_to_end_of_body() {
        // Null-string codec: no terminator in range means the field
        // fills its cap, so the bytes become the sender.
        let message = MainRoomAdminMessage::decode_body(&[0x61, 0x62]).unwrap();
        assert_eq!(message.sender, "ab");
        assert!(message.content.is_empty());
    }

    #[test]
    fn whisper_request_carries_two_terminated_strings() {
        let message = SendWhisper {
            recipient: "ab".to_owned(),
            content: "cd".to_owned(),
        };
        assert_eq!(
            message.encode_body(),
            vec![0x61, 0x62, 0x00, 0x63, 0x64, 0x00]
        );
        let frame = decode_frame(&message.encode()).unwrap();
        assert_eq!(frame.id, 2017);
        assert_eq!(SendWhisper::decode_frame(&frame), Ok(message));
    }

    #[test]
    fn unterminated_content_decodes_to_end_of_body() {
        // Null-string codec: no terminator in range means the field
        // fills its cap, so the bytes become the content.
        let message = SendWhisper::decode_body(&[0x61, 0x62, 0x00, 0x63, 0x64]).unwrap();
        assert_eq!(message.recipient, "ab");
        assert_eq!(message.content, "cd");
    }

    #[test]
    fn whisper_request_rejects_trailing_bytes() {
        assert_eq!(
            SendWhisper::decode_body(&[0x61, 0x00, 0x62, 0x00, 0xFF]),
            Err(Error::TrailingBytes(1))
        );
    }

    #[test]
    fn whisper_answer_reports_invalid_without_content() {
        // Named decoder #898: `docs/net-protocol.md` §4c 2018 —
        // receive site file `0x15c20b`, i32 invalid + strings.
        // Undelivered whisper: result word plus recipient only.
        let message = SendWhisperResponse {
            invalid: true,
            recipient: "ab".to_owned(),
            content: None,
        };
        assert_eq!(
            message.encode_body(),
            vec![0x01, 0x00, 0x00, 0x00, 0x61, 0x62, 0x00]
        );
        let frame = decode_frame(&message.encode()).unwrap();
        assert_eq!(frame.id, 2018);
        assert_eq!(SendWhisperResponse::decode_frame(&frame), Ok(message));
    }

    #[test]
    fn whisper_answer_echoes_content_when_delivered() {
        let message = SendWhisperResponse {
            invalid: false,
            recipient: "ab".to_owned(),
            content: Some("cd".to_owned()),
        };
        assert_eq!(
            message.encode_body(),
            vec![0x00, 0x00, 0x00, 0x00, 0x61, 0x62, 0x00, 0x63, 0x64, 0x00]
        );
        let back = SendWhisperResponse::decode_body(&message.encode_body()).unwrap();
        assert_eq!(back, message);
    }

    #[test]
    fn whisper_answer_rejects_short_body() {
        assert_eq!(
            SendWhisperResponse::decode_body(&[0x01, 0x00]),
            Err(Error::TruncatedMessage { need: 4, have: 2 })
        );
    }

    #[test]
    fn receive_whisper_carries_sender_plus_text() {
        // Named decoder #898: `docs/net-protocol.md` §4c 2019 —
        // receive site file `0x15c5b0`, two NUL-terminated strings.
        let message = ReceiveWhisper {
            sender: "ab".to_owned(),
            content: "cd".to_owned(),
        };
        assert_eq!(
            message.encode_body(),
            vec![0x61, 0x62, 0x00, 0x63, 0x64, 0x00]
        );
        let frame = decode_frame(&message.encode()).unwrap();
        assert_eq!(frame.id, 2019);
        assert_eq!(ReceiveWhisper::decode_frame(&frame), Ok(message));
    }

    #[test]
    fn receive_whisper_defaults_missing_content_to_empty() {
        let message = ReceiveWhisper::decode_body(&[0x61, 0x62, 0x00]).unwrap();
        assert_eq!(message.sender, "ab");
        assert_eq!(message.content, String::new());
    }

    #[test]
    fn main_room_content_text_replaces_invalid_utf8() {
        let message = MainRoomUserMessage {
            sender: "ab".to_owned(),
            content: vec![0xC7, 0xD1],
        };
        assert_eq!(message.content_text(), "\u{FFFD}\u{FFFD}");
        let send = SendMainRoomMessage {
            content: vec![0xC7],
        };
        assert_eq!(send.content_text(), "\u{FFFD}");
    }
}

/// Notice 2015/2016, rank 2027-2033 and 3004/3005/3007 codecs.
///
/// Exe shapes: `FUN_0055c0a0` 2016 one string (ev_7282858e);
/// `FUN_0055b4d0` 2029 (ev_f89c8f05); `FUN_0055b230` 2028, `FUN_0055b590`
/// 2031, `FUN_0055b640` 2033 (ev_f89c8f05). Seam: pure codec guards.
#[cfg(test)]
mod notice_tests {
    use super::*;
    use crate::frame::decode_frame;

    #[test]
    fn announce_carries_one_terminated_string() {
        let message = Announce {
            content: "abc".to_owned(),
        };
        assert_eq!(message.encode_body(), vec![0x61, 0x62, 0x63, 0x00]);
        let frame = decode_frame(&message.encode()).unwrap();
        assert_eq!(frame.id, 2015);
        assert_eq!(Announce::decode_frame(&frame), Ok(message));
    }

    #[test]
    fn announce_encodes_full_frame_bytes() {
        let message = Announce {
            content: "abc".to_owned(),
        };
        assert_eq!(
            message.encode(),
            vec![0x08, 0x00, 0xDF, 0x07, 0x61, 0x62, 0x63, 0x00]
        );
    }

    #[test]
    fn announce_empty_body_is_empty_notice() {
        let message = Announce::decode_body(&[]).unwrap();
        assert_eq!(message.content, String::new());
        assert_eq!(message.encode_body(), vec![0x00]);
    }

    #[test]
    fn announce_rejects_trailing_bytes() {
        assert_eq!(
            Announce::decode_body(&[0x61, 0x00, 0xFF]),
            Err(Error::TrailingBytes(1))
        );
    }

    #[test]
    fn announcement_matches_announce_layout() {
        // Same Content string; the server fans 2015 out as 2016.
        let message = Announcement {
            content: "abc".to_owned(),
        };
        assert_eq!(message.encode_body(), vec![0x61, 0x62, 0x63, 0x00]);
        let frame = decode_frame(&message.encode()).unwrap();
        assert_eq!(frame.id, 2016);
        assert_eq!(Announcement::decode_frame(&frame), Ok(message));
    }

    #[test]
    fn announcement_decodes_live_capture() {
        // Named decoder #898: `docs/net-protocol.md` §4c 2016 —
        // dispatch base `0x1582ec`, case `0x1584df`, handler VA
        // `0x55c0a0` (file `0x15c0a0`), one NUL-terminated string.
        // Live bytes 2026-11-08 via the relay.md §12 proxy method
        // (127.0.0.1:15011 -> 15010, local Memoryer Full-mode):
        // C->S 2015 `LIVE-PROBE-2016 hello` echoed as S->C 2016 with the
        // identical NUL-terminated body. Channel enter itself sent no
        // 2016 (1005/2001/2026/2003 only).
        let frame = decode_frame(&[
            0x1a, 0x00, 0xe0, 0x07, 0x4c, 0x49, 0x56, 0x45, 0x2d, 0x50, 0x52, 0x4f, 0x42, 0x45,
            0x2d, 0x32, 0x30, 0x31, 0x36, 0x20, 0x68, 0x65, 0x6c, 0x6c, 0x6f, 0x00,
        ])
        .unwrap();
        assert_eq!(frame.id, 2016);
        assert_eq!(
            Announcement::decode_frame(&frame),
            Ok(Announcement {
                content: "LIVE-PROBE-2016 hello".to_owned(),
            })
        );
    }

    #[test]
    fn announcement_rejects_foreign_command() {
        let frame = decode_frame(
            &Announce {
                content: "abc".to_owned(),
            }
            .encode(),
        )
        .unwrap();
        assert_eq!(
            Announcement::decode_frame(&frame),
            Err(Error::UnknownCommand(2015))
        );
    }

    #[test]
    fn rank_notification_matches_wire_order() {
        // Named decoder #898: `docs/net-protocol.md` §4c 2029 — case
        // `0x158556`, handler VA `0x55b4d0` (file `0x15b4d0`), invalid
        // gate `0x15b527`; field order is Memoryer corroboration.
        // invalid i32, music id i32, nickname string, ranking i32.
        let message = RankNotification {
            invalid: false,
            music_id: 757,
            nickname: "ab".to_owned(),
            ranking: 3,
        };
        assert_eq!(
            message.encode_body(),
            vec![
                0x00, 0x00, 0x00, 0x00, 0xF5, 0x02, 0x00, 0x00, 0x61, 0x62, 0x00, 0x03, 0x00, 0x00,
                0x00
            ]
        );
        let frame = decode_frame(&message.encode()).unwrap();
        assert_eq!(frame.id, 2029);
        assert_eq!(RankNotification::decode_frame(&frame), Ok(message));
    }

    #[test]
    fn rank_notification_reports_invalid_without_rank() {
        // The exe reads only the nonzero invalid word (`FUN_0055b4d0`).
        let message = RankNotification {
            invalid: true,
            music_id: 757,
            nickname: "ab".to_owned(),
            ranking: 0,
        };
        assert_eq!(message.encode_body(), vec![0x01, 0x00, 0x00, 0x00]);
        let back = RankNotification::decode_body(&[0x01, 0x00, 0x00, 0x00]).unwrap();
        assert!(back.invalid);
        assert_eq!(back.music_id, 0);
        assert!(back.nickname.is_empty());
        assert_eq!(back.ranking, 0);
    }

    #[test]
    fn rank_notification_treats_any_nonzero_word_as_invalid() {
        // Mirrors the exe `cmp ..., 0` / `jne skip` gate.
        let mut body = RankNotification {
            invalid: false,
            music_id: 757,
            nickname: "ab".to_owned(),
            ranking: 3,
        }
        .encode_body();
        body[0] = 0x02;
        assert!(RankNotification::decode_body(&body).unwrap().invalid);
    }

    #[test]
    fn rank_notification_rejects_short_body() {
        assert_eq!(
            RankNotification::decode_body(&[0x00, 0x00, 0x00]),
            Err(Error::TruncatedMessage { need: 4, have: 3 })
        );
    }

    #[test]
    fn rank_notification_rejects_missing_rank() {
        // invalid + music id + nickname, no ranking word.
        let body = vec![
            0x00, 0x00, 0x00, 0x00, 0xF5, 0x02, 0x00, 0x00, 0x61, 0x62, 0x00,
        ];
        assert_eq!(
            RankNotification::decode_body(&body),
            Err(Error::TruncatedMessage { need: 15, have: 11 })
        );
    }

    #[test]
    fn rank_notification_rejects_trailing_bytes() {
        let mut body = RankNotification {
            invalid: false,
            music_id: 757,
            nickname: "ab".to_owned(),
            ranking: 3,
        }
        .encode_body();
        body.push(0xFF);
        assert_eq!(
            RankNotification::decode_body(&body),
            Err(Error::TrailingBytes(1))
        );
    }

    fn sample_rank_entry() -> RankEntry {
        RankEntry {
            rank: 1,
            nickname: "ab".to_owned(),
            battles: 10,
            wins: 7,
            win_rate: 0,
            delta: RankDelta::Up,
            rank_delta: 2,
        }
    }

    #[test]
    fn play_ranking_request_encodes_empty_frame() {
        // The exe never sends 2027; the fetch carries no fields.
        let frame = decode_frame(&GetMusicPlayRanking.encode()).unwrap();
        assert_eq!(frame.id, 2027);
        assert!(frame.payload.is_empty());
        assert_eq!(
            GetMusicPlayRanking::decode_frame(&frame),
            Ok(GetMusicPlayRanking)
        );
    }

    #[test]
    fn play_ranking_request_rejects_any_body() {
        assert_eq!(
            GetMusicPlayRanking::decode_body(&[0x00]),
            Err(Error::TrailingBytes(1))
        );
    }

    #[test]
    fn play_ranking_answer_decodes_self_and_entries() {
        // Self line plus two board rows: a named row and a blank
        // (rank-zero) row that carries no further fields.
        let answer = MusicPlayRankingAnswer {
            self_entry: sample_rank_entry(),
            entries: vec![
                RankEntry {
                    rank: 2,
                    nickname: "cd".to_owned(),
                    battles: 5,
                    wins: 5,
                    win_rate: 1,
                    delta: RankDelta::Down,
                    rank_delta: 1,
                },
                RankEntry::default(),
            ],
        };
        let frame = decode_frame(&answer.encode()).unwrap();
        assert_eq!(frame.id, 2028);
        assert_eq!(MusicPlayRankingAnswer::decode_frame(&frame), Ok(answer));
    }

    #[test]
    fn play_ranking_answer_matches_wire_order() {
        // rank i32, nickname string, battles/wins/win-rate i32s,
        // delta u8, rank-delta i32; then count i32 plus rows.
        let body = vec![
            0x01, 0x00, 0x00, 0x00, 0x61, 0x62, 0x00, 0x0A, 0x00, 0x00, 0x00, 0x07, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ];
        let answer = MusicPlayRankingAnswer::decode_body(&body).unwrap();
        assert_eq!(answer.self_entry, sample_rank_entry());
        assert!(answer.entries.is_empty());
    }

    #[test]
    fn play_ranking_answer_treats_rank_zero_as_default_row() {
        // Rank-zero rows carry no fields: the exe pushes a zeroed row.
        let answer = MusicPlayRankingAnswer::decode_body(&[
            0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ])
        .unwrap();
        assert_eq!(answer.self_entry, RankEntry::default());
        assert_eq!(answer.entries, vec![RankEntry::default()]);
    }

    #[test]
    fn play_ranking_answer_reads_zero_count_as_empty_list() {
        // A zero count paints ten blank rows; the wire carries none.
        let answer =
            MusicPlayRankingAnswer::decode_body(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00])
                .unwrap();
        assert!(answer.entries.is_empty());
    }

    #[test]
    fn play_ranking_answer_reads_negative_count_as_empty() {
        // The exe loop tests the index against the count with a signed
        // compare, so negative counts paint no rows.
        let answer =
            MusicPlayRankingAnswer::decode_body(&[0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF])
                .unwrap();
        assert!(answer.entries.is_empty());
    }

    #[test]
    fn play_ranking_answer_rejects_truncated_row() {
        // Rank word plus an unterminated nickname, no stat words: the
        // codec reads the nickname to end of body, then misses the 13
        // trailing stat bytes (4 + 2 + 13 = 19 needed).
        assert_eq!(
            MusicPlayRankingAnswer::decode_body(&[0x01, 0x00, 0x00, 0x00, 0x61, 0x62]),
            Err(Error::TruncatedMessage { need: 19, have: 6 })
        );
    }

    #[test]
    fn play_ranking_answer_rejects_bad_nickname_encoding() {
        // Rank word, invalid-UTF-8 nickname, terminator, no stats.
        assert_eq!(
            MusicPlayRankingAnswer::decode_body(&[0x01, 0x00, 0x00, 0x00, 0xFF, 0x00]),
            Err(Error::InvalidField {
                field: "string field",
                reason: "not valid UTF-8",
            })
        );
    }

    #[test]
    fn play_ranking_answer_rejects_bad_delta() {
        let mut body = encode_rank_entry(&sample_rank_entry());
        body.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]);
        let delta_at = 4 + 3 + 12;
        body[delta_at] = 0x02;
        assert_eq!(
            MusicPlayRankingAnswer::decode_body(&body),
            Err(Error::InvalidField {
                field: "rank delta type",
                reason: "not 0 (Up) or 1 (Down)",
            })
        );
    }

    // Exe `FUN_0055b230` (file `0x15b230`, REA
    // `ev_65e7e0c147a0b3c35d06d24286d4c41bbf9f20e58617dfdfca33b1eb13f08774`)
    // reads a self `i32` rank, then — only when nonzero — a nickname
    // string, three `i32` counts, one `u8` delta and one `i32` delta
    // magnitude; an `i32` row count follows, then that many rows.
    #[test]
    fn play_ranking_answer_pins_self_row_then_counted_rows() {
        let mut body = 1i32.to_le_bytes().to_vec();
        body.extend_from_slice(b"ab\0");
        for word in [10i32, 7, 1] {
            body.extend_from_slice(&word.to_le_bytes());
        }
        body.push(1);
        body.extend_from_slice(&2i32.to_le_bytes());
        body.extend_from_slice(&1i32.to_le_bytes());
        body.extend_from_slice(&2i32.to_le_bytes());
        body.extend_from_slice(b"cd\0");
        for word in [4i32, 2, 0] {
            body.extend_from_slice(&word.to_le_bytes());
        }
        body.push(0);
        body.extend_from_slice(&3i32.to_le_bytes());
        let answer = MusicPlayRankingAnswer::decode_body(&body).unwrap();
        assert_eq!(answer.self_entry.rank, 1);
        assert_eq!(answer.self_entry.nickname, "ab");
        assert_eq!(answer.self_entry.delta, RankDelta::Down);
        assert_eq!(answer.entries.len(), 1);
        assert_eq!(
            (
                answer.entries[0].nickname.as_str(),
                answer.entries[0].rank_delta
            ),
            ("cd", 3)
        );
    }

    // Same handler (file `0x15b230`): a row without its final `i32`
    // magnitude must fail instead of borrowing the next row's count.
    #[test]
    fn play_ranking_answer_rejects_a_row_missing_its_last_word() {
        let mut body = encode_rank_entry(&sample_rank_entry());
        body.extend_from_slice(&1i32.to_le_bytes());
        body.extend_from_slice(&2i32.to_le_bytes());
        let truncated = &body[..body.len() - 1];
        assert!(MusicPlayRankingAnswer::decode_body(truncated).is_err());
    }

    #[test]
    fn score_list_request_encodes_empty_frame() {
        // Both exe send sites push only the opcode.
        let frame = decode_frame(&GetMusicScoreList.encode()).unwrap();
        assert_eq!(frame.id, 2030);
        assert!(frame.payload.is_empty());
        assert_eq!(
            GetMusicScoreList::decode_frame(&frame),
            Ok(GetMusicScoreList)
        );
    }

    #[test]
    fn score_list_request_rejects_any_body() {
        assert_eq!(
            GetMusicScoreList::decode_body(&[0x00]),
            Err(Error::TrailingBytes(1))
        );
    }

    #[test]
    fn score_list_answer_decodes_rows() {
        let answer = MusicScoreListAnswer {
            result: 0,
            rows: vec![
                MusicScoreRow {
                    music_id: 757,
                    difficulty_ranks: [8, 7, 6, 0],
                },
                MusicScoreRow {
                    music_id: 758,
                    difficulty_ranks: [0, 0, 0, 0],
                },
            ],
        };
        assert_eq!(
            answer.encode_body(),
            vec![
                0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0xF5, 0x02, 0x08, 0x07, 0x06, 0x00, 0xF6, 0x02,
                0x00, 0x00, 0x00, 0x00,
            ]
        );
        let frame = decode_frame(&answer.encode()).unwrap();
        assert_eq!(frame.id, 2031);
        assert_eq!(MusicScoreListAnswer::decode_frame(&frame), Ok(answer));
    }

    #[test]
    fn score_list_answer_pins_easy_normal_hard_byte_order() {
        // Seam suffices (`docs/live-path-reachability.md`): pure codec
        // byte-order helper with no live caller. The exe caches the
        // rank byte at `0x7797c4` for the chooser, but our shell has
        // no 2031 → `Result_Imgs_Rank` consumer yet; next step is to
        // wire that table into rank-frame selection. No live caller
        // chain exists to name, so this pins the index at the seam.
        // Red proof: swapping row bytes 2/3 in `decode_body` failed this
        // guard with `[5, 7, 3, 1]` vs `[7, 5, 3, 1]`; reverted.
        // Named decoder #898: `docs/net-protocol.md` §4c 2031 handler
        // VA `0x55b590` (file `0x15b590`), row read `0x15b5fa`.
        // Claim D22 (`docs/claims/50-net.md:26`):
        // scan files `0x40d5b`–`0x40f4f`, chooser cache `0x7797c4`.
        // Byte 2 Easy, 3 Normal, 4 Hard; byte 5 is RX (no exe reader).
        // Decode a row whose four rank bytes are all distinct, then
        // read them back through the difficulty-ordered accessor.
        let body = [
            0x00, 0x00, 0x00, 0x00, // result 0
            0x01, 0x00, // one row
            0xF5, 0x02, // music id 757
            0x07, 0x05, 0x03, 0x01, // Easy, Normal, Hard, RX ranks
        ];
        let answer = MusicScoreListAnswer::decode_body(&body).unwrap();
        let row = answer.rows[0];
        assert_eq!(row.music_id, 757);
        assert_eq!(row.difficulty_ranks, [7, 5, 3, 1]);
        assert_eq!(row.rank_for(Difficulty::Ex), 7);
        assert_eq!(row.rank_for(Difficulty::Nx), 5);
        assert_eq!(row.rank_for(Difficulty::Hx), 3);
        assert_eq!(row.rank_for(Difficulty::Rx), 1);

        // A changed Easy byte leaves Normal and Hard unchanged.
        let mut changed = body;
        changed[8] = 6;
        let changed_row = MusicScoreListAnswer::decode_body(&changed).unwrap().rows[0];
        assert_eq!(changed_row.rank_for(Difficulty::Ex), 6);
        assert_eq!(changed_row.rank_for(Difficulty::Nx), 5);
        assert_eq!(changed_row.rank_for(Difficulty::Hx), 3);
    }

    #[test]
    fn score_list_answer_treats_negative_result_as_empty() {
        // Negative results skip the rows but still refresh the UI.
        let answer = MusicScoreListAnswer::decode_body(&[0xFF, 0xFF, 0xFF, 0xFF]).unwrap();
        assert_eq!(answer.result, -1);
        assert!(answer.rows.is_empty());
    }

    #[test]
    fn score_list_answer_rejects_truncated_count() {
        assert_eq!(
            MusicScoreListAnswer::decode_body(&[0x00, 0x00, 0x00, 0x00, 0x02]),
            Err(Error::TruncatedMessage { need: 6, have: 5 })
        );
    }

    #[test]
    fn score_list_answer_rejects_truncated_row() {
        // result 0, count 1, only three of six row bytes.
        assert_eq!(
            MusicScoreListAnswer::decode_body(&[
                0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0xF5, 0x02, 0x08,
            ]),
            Err(Error::TruncatedMessage { need: 12, have: 9 })
        );
    }

    // OPEN: 2032 send carries two globals that the wire transfer does not prove (doc VA 0x4151c); seam: codec encode.
    #[test]
    fn max_score_request_carries_music_and_note_count() {
        let message = GetMusicMaxScore {
            music_id: 757,
            note_count: 486,
        };
        assert_eq!(message.encode_body(), vec![0xF5, 0x02, 0xE6, 0x01]);
        let frame = decode_frame(&message.encode()).unwrap();
        assert_eq!(frame.id, 2032);
        assert_eq!(GetMusicMaxScore::decode_frame(&frame), Ok(message));
    }

    #[test]
    fn max_score_request_rejects_short_body() {
        assert_eq!(
            GetMusicMaxScore::decode_body(&[0xF5, 0x02]),
            Err(Error::TruncatedMessage { need: 4, have: 2 })
        );
    }

    #[test]
    fn max_score_request_rejects_trailing_bytes() {
        let mut body = GetMusicMaxScore {
            music_id: 757,
            note_count: 486,
        }
        .encode_body();
        body.push(0xFF);
        assert_eq!(
            GetMusicMaxScore::decode_body(&body),
            Err(Error::TrailingBytes(1))
        );
    }

    #[test]
    fn max_score_answer_decodes_score() {
        let message = MusicMaxScoreAnswer {
            invalid: false,
            max_score: 1_234_567,
        };
        assert_eq!(
            message.encode_body(),
            vec![0x00, 0x00, 0x00, 0x00, 0x87, 0xD6, 0x12, 0x00]
        );
        let frame = decode_frame(&message.encode()).unwrap();
        assert_eq!(frame.id, 2033);
        assert_eq!(MusicMaxScoreAnswer::decode_frame(&frame), Ok(message));
    }

    #[test]
    fn max_score_answer_reports_invalid_without_score() {
        // Nonzero invalid words drop the packet client-side.
        let message = MusicMaxScoreAnswer {
            invalid: true,
            max_score: 0,
        };
        assert_eq!(&message.encode_body()[..4], &[0x01, 0x00, 0x00, 0x00]);
        let back = MusicMaxScoreAnswer::decode_body(&message.encode_body()).unwrap();
        assert_eq!(back, message);
        assert!(back.invalid);
    }

    #[test]
    fn max_score_answer_rejects_short_body() {
        assert_eq!(
            MusicMaxScoreAnswer::decode_body(&[0x00, 0x00, 0x00]),
            Err(Error::TruncatedMessage { need: 4, have: 3 })
        );
    }

    #[test]
    fn max_score_answer_rejects_trailing_bytes() {
        let mut body = MusicMaxScoreAnswer {
            invalid: false,
            max_score: 42,
        }
        .encode_body();
        body.push(0xFF);
        assert_eq!(
            MusicMaxScoreAnswer::decode_body(&body),
            Err(Error::TrailingBytes(1))
        );
    }

    // Exe `FUN_0055b640` (file `0x15b640`, REA
    // `ev_65e7e0c147a0b3c35d06d24286d4c41bbf9f20e58617dfdfca33b1eb13f08774`)
    // reads one `i32` invalid word at `+0`; only on zero does it read a
    // `u32` score at `+4` into global `0x7797c8`.
    // Exe `FUN_0055b640` invalid word then score on zero (ev_f89c8f05); seam: codec contract.
    #[test]
    fn max_score_answer_pins_result_and_score_word_widths() {
        let body = [0, 0, 0, 0, 0x87, 0xD6, 0x12, 0x00];
        let answer = MusicMaxScoreAnswer::decode_body(&body).unwrap();
        assert!(!answer.invalid);
        assert_eq!(answer.max_score, 1_234_567);
        assert_eq!(answer.encode_body(), body.to_vec());
        // A nonzero invalid word reads no score word.
        let invalid = MusicMaxScoreAnswer::decode_body(&[1, 0, 0, 0]).unwrap();
        assert!(invalid.invalid);
        assert_eq!(invalid.max_score, 0);
        assert_eq!(invalid.encode_body(), vec![1, 0, 0, 0]);
    }

    // Same handler (file `0x15b640`): four bytes cannot supply the
    // score word that the success arm reads at `+4`.
    #[test]
    fn max_score_answer_rejects_a_body_without_the_score_word() {
        assert_eq!(
            MusicMaxScoreAnswer::decode_body(&[0, 0, 0, 0]),
            Err(Error::TruncatedMessage { need: 8, have: 4 })
        );
    }

    fn hex_bytes(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap())
            .collect()
    }

    // Exe `FUN_0055d420` member setter order (ev_71680f7f, ev_9bc86373); body from live capture.
    #[test]
    fn user_joined_waiting_decodes_the_captured_wire_body() {
        // Named decoder #898: `docs/net-protocol.md` §4c 3004 event
        // `0x0BBC`; the 103-byte captured body pins the field order.
        let body = hex_bytes(concat!(
            "017465737465723200010000000172020000010000100000001e000000780100007f0100",
            "008501000000000000000000000000000000000000000000000000000023000000000000",
            "00000000000000000000000000000000000000000000000000010000000000"
        ));
        let event = UserJoinedWaiting::decode_body(&body).unwrap();
        assert_eq!(event.member_id, 1);
        assert_eq!(event.member.nickname, "tester2");
        assert_eq!(event.member.gem, 626);
        assert_eq!(event.member.team, 1);
        assert_eq!(event.member.equipment[0], 16);
        assert!(!event.member.master);
        assert_eq!(event.encode_body(), body);
    }

    /// The #551 premise check: the evidence-room 3004 body (131 B,
    /// `~/scratch/evidence-room/row-state-3/rust-master/wire/room-stage.log`,
    /// 02:53:32) is accounted for by fields 0..13 with no member-count
    /// field. The wire log caps the hex at 256 chars, so the last
    /// three bytes are restored from the p379 body's field tail
    /// (free pass `1`, playing state `0`, admin `0`). The 13 music ids
    /// are the only count on this frame; headcount is derived from
    /// the member-id seat (guard on the session seam).
    #[test]
    // Exe `FUN_0055d420` reads no member count; the 13 music ids are the only count (ev_71680f7f).
    fn user_joined_waiting_has_no_member_count_field_in_the_evidence_room_body() {
        let body = hex_bytes(concat!(
            "017432303770726f62650001000000012c01000001000000000000000000000000000000",
            "000000000000000000000000000000000000000000000000000000000000002300000000",
            "000000000000000000000000000000000000000d00000061f360f35df35cf302f301f300",
            "f3fff2fef2fdf2fbf2f6f2f5f200000000010000000000",
        ));
        assert_eq!(body.len(), 131, "evidence-room frame length");
        let event = UserJoinedWaiting::decode_body(&body).unwrap();
        assert_eq!(event.member_id, 1);
        assert_eq!(event.member.nickname, "t207probe");
        assert_eq!(event.member.music_ids.len(), 13, "music-id count field");
        assert_eq!(event.member.free_pass, 1);
        assert_eq!(
            event.encode_body(),
            body,
            "every body byte is accounted for"
        );
    }

    // Exe `FUN_0055d820` reads u8,u8,u16,i32 prefix (ev_f89c8f05); body from live capture.
    #[test]
    fn user_left_waiting_decodes_the_captured_wire_body() {
        // Named decoder #898: `docs/net-protocol.md` §4c 3007 event
        // `0x0BBF`; the eight-byte captured body pins the field order.
        let event = UserLeftWaiting::decode_body(&[1, 0, 0, 0, 0, 0, 0, 0]).unwrap();
        assert_eq!(
            event,
            UserLeftWaiting {
                member_id: 1,
                new_master_id: 0,
                premium: false,
                has_super_manager: false,
            }
        );
        assert_eq!(event.encode_body(), vec![1, 0, 0, 0, 0, 0, 0, 0]);
    }

    // OPEN: 3005 send body shape is capture-pinned; next step locate the 3005 send builder.
    #[test]
    fn exit_waiting_encodes_the_normal_exit_word() {
        assert_eq!(
            ExitWaiting { exit_type: 0 }.encode(),
            vec![6, 0, 0xBD, 0x0B, 0, 0]
        );
        assert_eq!(
            ExitWaiting::decode_body(&[0, 0]),
            Ok(ExitWaiting { exit_type: 0 })
        );
    }
}

/// The eight-entry Waiting seat table: a 3003 answer states seven seats,
/// a later 3004 join may name the eighth (`FUN_0055d420` file `0x15d420`).
/// Waiting seat-table helpers on `JoinedRoom` (eight seats).
///
/// Exe `FUN_0055d420` (ev_71680f7f) guards `seat < 8`; `FUN_0055cad0`
/// (ev_9916966e) states 7 seats and the table spans 8. Seam: pure codec.
#[cfg(test)]
mod seat_table_tests {
    use super::*;

    fn vacant(index: u8) -> RoomSlot {
        RoomSlot {
            index,
            state_code: RoomSlotState::Unoccupied as i32,
            member: None,
        }
    }

    fn room_with_seats(seats: &[u8]) -> JoinedRoom {
        JoinedRoom {
            member_id: 0,
            team: 0,
            title: String::new(),
            music_id: 0,
            arena: 0,
            key_mode: 0,
            game_mode: 0,
            difficulty: 0,
            speed: 0,
            has_super_manager: false,
            user_count: 0,
            slots: seats.iter().copied().map(vacant).collect(),
            skills: Vec::new(),
            premium: false,
            champion: None,
            champion_streak: None,
        }
    }

    fn member(nickname: &str) -> RoomMember {
        RoomMember {
            nickname: nickname.to_owned(),
            level: 1,
            gender: 0,
            gem: 0,
            master: false,
            team: 0,
            ready: false,
            music_state: 0,
            equipment: [0; 17],
            music_ids: Vec::new(),
            cash_point: 0,
            free_pass: 0,
            playing_state: 0,
            administrator: false,
            super_manager: false,
        }
    }

    // The exe's table is eight seats wide (docs/claims.md B42).
    #[test]
    fn the_seat_table_is_eight_wide() {
        assert_eq!(WAITING_SEAT_COUNT, 8);
    }

    // The 3004 arm accepts a seat the 3003 answer never listed.
    #[test]
    fn a_join_seats_the_eighth_seat_the_answer_omitted() {
        let mut room = room_with_seats(&[0, 1, 2, 3, 4, 5, 6]);
        room.seat_member(7, member("eighth"));
        assert_eq!(room.slots.len(), WAITING_SEAT_COUNT);
        assert_eq!(
            room.slots.last().map(|slot| slot.index),
            Some(7),
            "the added seat keeps the table in index order"
        );
        assert_eq!(room.user_count, 1, "a seated peer raises the headcount");
    }

    // A seat below an existing one sorts in, instead of appending.
    #[test]
    fn a_low_join_inserts_in_index_order() {
        let mut room = room_with_seats(&[0, 2, 3]);
        room.seat_member(1, member("peer"));
        let indices: Vec<u8> = room.slots.iter().map(|slot| slot.index).collect();
        assert_eq!(indices, vec![0, 1, 2, 3]);
    }

    // The one refusal the 3004 arm carries: a seat at or past the table.
    #[test]
    fn a_seat_at_or_past_the_table_is_refused() {
        let mut room = room_with_seats(&[0, 1]);
        room.seat_member(8, member("wide"));
        let indices: Vec<u8> = room.slots.iter().map(|slot| slot.index).collect();
        assert_eq!(indices, vec![0, 1], "seat 8 must not grow the table");
        assert_eq!(room.user_count, 0);
    }

    // The event decoder drops the same width, so a wide seat never
    // reaches the seat table.
    #[test]
    fn a_wide_3004_body_is_refused() {
        let body = UserJoinedWaiting {
            member_id: 8,
            member: member("wide"),
        }
        .encode_body();
        assert_eq!(
            UserJoinedWaiting::decode_body(&body),
            Err(Error::InvalidField {
                field: "joined member seat",
                reason: "seat at or past the eight-entry member table",
            })
        );
        let inside = UserJoinedWaiting {
            member_id: 7,
            member: member("eighth"),
        }
        .encode_body();
        assert!(UserJoinedWaiting::decode_body(&inside).is_ok());
    }
}
