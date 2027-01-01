//! Song-select and in-play sync messages (plan Phases 3–4).
//!
//! Layouts mirror Memoryer's `Source/Memoryer` field orders
//! (clean-room C#); each type notes its exe anchor, and
//! Memoryer-only shapes stay labeled corroboration — most exe
//! per-opcode handlers in this family are still open, except the
//! 4003 arena echo (see [`RoomArenaEcho`]).

use super::error::Error;
use super::message::WireMessage;
use super::rows::rows_u16_count_min;

/// In-play stat channel (`UpdateGameStats` 4014 kind word).
///
/// Wire width is live-proven: the gateway parses the kind as
/// Memoryer's `GameUpdateStatsType` (`ushort`; a one-byte kind
/// overruns into the value and the gateway drops the frame).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum StatKind {
    /// Lifebar value (tick-driven site, file `0x4eaec0`).
    Life = 0,
    /// Jam progress (per-hit Cool/Good tails).
    Jam = 1,
}

impl StatKind {
    /// Numeric wire value.
    #[must_use]
    pub fn as_u16(self) -> u16 {
        self as u16
    }

    /// Parse a wire word; unknown channels are an error.
    ///
    /// # Errors
    ///
    /// `Error::InvalidField` outside 0–1.
    pub fn from_u16(value: u16) -> Result<Self, Error> {
        match value {
            0 => Ok(Self::Life),
            1 => Ok(Self::Jam),
            _ => Err(Error::InvalidField {
                field: "stat kind",
                reason: "not 0 or 1",
            }),
        }
    }
}

macro_rules! song_empty {
    ($name:ident, $command:expr) => {
        #[doc = concat!("Empty-body message, command `", stringify!($command), "`")]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name;

        impl WireMessage for $name {
            const COMMAND: u16 = $command;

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
    };
}

// Host song flow: start, leave, rank, and list requests carry no
// parameters (Memoryer handlers read nothing but the session).
song_empty!(StartGame, 4010);
song_empty!(ExitPlaying, 4021);
song_empty!(GetMusicList, 4030);
song_empty!(FinalizeRank, 4041);
// The acquire ping (§4): the room master asks the server to hand the
// members their music states once the START gate finds a missing song
// (gate VA `0x4b5560` verdict -2, send site file `0xb23d2`). Empty
// body, like the other host requests.
song_empty!(AcquireMusicRequest, 4034);

/// `SetRoomMusic` 4000: host picks the room song.
///
/// Memoryer-corroborated shape (music id + difficulty + scroll
/// speed, matching the `RoomListEntry`/`JoinedRoom` song fields);
/// live-proven: a speed-less body is dropped by the gateway while
/// the four-byte form updates the room; exe handler open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetRoomMusic {
    /// Song id (`u16`, as listed per room).
    pub music_id: u16,
    /// Chart difficulty code (`Difficulty::from_code`).
    pub difficulty: u8,
    /// Scroll-speed code (`GameSpeed` ordinal).
    pub speed: u8,
}

/// Body length of [`SetRoomMusic`]: 2 + 1 + 1.
const SET_ROOM_MUSIC_BODY_LEN: usize = 4;

impl WireMessage for SetRoomMusic {
    const COMMAND: u16 = 4000;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(SET_ROOM_MUSIC_BODY_LEN);
        body.extend_from_slice(&self.music_id.to_le_bytes());
        body.push(self.difficulty);
        body.push(self.speed);
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < SET_ROOM_MUSIC_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: SET_ROOM_MUSIC_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > SET_ROOM_MUSIC_BODY_LEN {
            return Err(Error::TrailingBytes(body.len() - SET_ROOM_MUSIC_BODY_LEN));
        }
        Ok(Self {
            music_id: u16::from_le_bytes([body[0], body[1]]),
            difficulty: body[2],
            speed: body[3],
        })
    }
}

/// `SetRoomArena` 4002: host picks the room stage.
///
/// Single little-endian `i32` carrying the room word the client
/// keeps in global `0x7789dc`: the stage number with the picker's
/// high-word flag (file `0xbb3cf`), read by the waiting map cycle
/// (files `0xb3cc6`-`0xb3ce3`). Width follows the dword store
/// (applier `0x4ad350`, file `0x4ad413`) and `JoinedRoom::arena`
/// (`i32`); Memoryer corroboration, exe handler open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetRoomArena {
    /// Room arena word (stage + high-word flag).
    pub arena: i32,
}

/// Body length of [`SetRoomArena`]: one `i32`.
const SET_ROOM_ARENA_BODY_LEN: usize = 4;

impl SetRoomArena {
    /// Send builder: stage word for command 4002.
    #[must_use]
    pub fn new(arena: i32) -> Self {
        Self { arena }
    }

    /// Receive handler: store the word (applier `0x4ad350` keeps it
    /// in global `0x7789dc`, file `0x4ad413`).
    pub fn apply_to_store(&self, arena_word: &mut i32) {
        *arena_word = self.arena;
    }
}

impl WireMessage for SetRoomArena {
    const COMMAND: u16 = 4002;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(SET_ROOM_ARENA_BODY_LEN);
        body.extend_from_slice(&self.arena.to_le_bytes());
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < SET_ROOM_ARENA_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: SET_ROOM_ARENA_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > SET_ROOM_ARENA_BODY_LEN {
            return Err(Error::TrailingBytes(body.len() - SET_ROOM_ARENA_BODY_LEN));
        }
        Ok(Self::new(i32::from_le_bytes([
            body[0], body[1], body[2], body[3],
        ])))
    }
}

/// `RoomArenaEcho` 4003: server echo of the room stage.
///
/// Same one-word little-endian `i32` body as [`SetRoomArena`]: the
/// stage number with the picker's high-word flag. Exe-verified
/// handler at VA `0x55f3c0` (file `0x15f3c0`, 48 B): it reads exactly
/// 4 bytes straight into the arena global `0x7789dc` through the
/// packet-reader helper (`0x555d20`, size push at file `0x15f3c3`,
/// dest push at file `0x15f3c5`), then forwards
/// (`0x12`, 4003, the stored word, 0) into the UI event queue
/// (`0x478d50`, opcode push at file `0x15f3da`). No member slot, no
/// result code, no slot guard — the member-broadcast and
/// result-code shapes are ruled out. Reached from the central
/// dispatcher (file `0x158080`) through the 4003-base subtract slot:
/// table index 0 → case at file `0x158655` → the only image-wide
/// relative call into the handler (site file `0x158659`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoomArenaEcho {
    /// Room arena word (stage + high-word flag).
    pub arena: i32,
}

impl RoomArenaEcho {
    /// Echo builder: stage word for command 4003.
    #[must_use]
    pub fn new(arena: i32) -> Self {
        Self { arena }
    }

    /// Receive handler: store the word (handler `0x55f3c0` keeps it
    /// in global `0x7789dc`, read size 4 at file `0x15f3c3`).
    pub fn apply_to_store(&self, arena_word: &mut i32) {
        *arena_word = self.arena;
    }
}

impl WireMessage for RoomArenaEcho {
    const COMMAND: u16 = 4003;

    fn encode_body(&self) -> Vec<u8> {
        SetRoomArena::new(self.arena).encode_body()
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        SetRoomArena::decode_body(body).map(|request| Self::new(request.arena))
    }
}

/// `ConfirmMusicLoaded` 4012: client finished loading the chart.
///
/// Fields per `docs/net-protocol.md` §4c (`i32` power-skill id, then
/// speed); the speed byte width follows `JoinedRoom::speed` (`u8`) —
/// Memoryer corroboration, exe byte proof still open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfirmMusicLoaded {
    /// Power skill-ring id.
    pub power_skill_id: i32,
    /// Scroll-speed code.
    pub speed: u8,
}

/// Body length of [`ConfirmMusicLoaded`]: 4 + 1.
const CONFIRM_MUSIC_LOADED_BODY_LEN: usize = 5;

impl WireMessage for ConfirmMusicLoaded {
    const COMMAND: u16 = 4012;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(CONFIRM_MUSIC_LOADED_BODY_LEN);
        body.extend_from_slice(&self.power_skill_id.to_le_bytes());
        body.push(self.speed);
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < CONFIRM_MUSIC_LOADED_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: CONFIRM_MUSIC_LOADED_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > CONFIRM_MUSIC_LOADED_BODY_LEN {
            return Err(Error::TrailingBytes(
                body.len() - CONFIRM_MUSIC_LOADED_BODY_LEN,
            ));
        }
        Ok(Self {
            power_skill_id: i32::from_le_bytes([body[0], body[1], body[2], body[3]]),
            speed: body[4],
        })
    }
}

/// `UpdateGameStats` 4014: mid-song life/jam tick (client to server).
///
/// Usage exe-verified (Life from the tick site, Jam from the Cool/Good
/// score tails); layout is Memoryer corroboration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpdateGameStats {
    /// Life or Jam channel.
    pub kind: StatKind,
    /// Channel value (`u16`).
    pub value: u16,
    /// Hit sequence number.
    pub sequence: i32,
    /// Running score.
    pub score: u32,
    /// Long-note bonus so far.
    pub long_note_score: i32,
}

/// Body length of [`UpdateGameStats`]: 2 + 2 + 4 + 4 + 4.
const UPDATE_GAME_STATS_BODY_LEN: usize = 16;

impl UpdateGameStats {
    /// Life-channel tick (`StatKind::Life`) with its score tail.
    #[must_use]
    pub fn life_tick(value: u16, sequence: i32, score: u32, long_note_score: i32) -> Self {
        Self {
            kind: StatKind::Life,
            value,
            sequence,
            score,
            long_note_score,
        }
    }

    /// Jam-channel tick (`StatKind::Jam`) with its score tail.
    #[must_use]
    pub fn jam_tick(value: u16, sequence: i32, score: u32, long_note_score: i32) -> Self {
        Self {
            kind: StatKind::Jam,
            value,
            sequence,
            score,
            long_note_score,
        }
    }
}

impl WireMessage for UpdateGameStats {
    const COMMAND: u16 = 4014;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(UPDATE_GAME_STATS_BODY_LEN);
        body.extend_from_slice(&self.kind.as_u16().to_le_bytes());
        body.extend_from_slice(&self.value.to_le_bytes());
        body.extend_from_slice(&self.sequence.to_le_bytes());
        body.extend_from_slice(&self.score.to_le_bytes());
        body.extend_from_slice(&self.long_note_score.to_le_bytes());
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < UPDATE_GAME_STATS_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: UPDATE_GAME_STATS_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > UPDATE_GAME_STATS_BODY_LEN {
            return Err(Error::TrailingBytes(
                body.len() - UPDATE_GAME_STATS_BODY_LEN,
            ));
        }
        Ok(Self {
            kind: StatKind::from_u16(u16::from_le_bytes([body[0], body[1]]))?,
            value: u16::from_le_bytes([body[2], body[3]]),
            sequence: i32::from_le_bytes([body[4], body[5], body[6], body[7]]),
            score: u32::from_le_bytes([body[8], body[9], body[10], body[11]]),
            long_note_score: i32::from_le_bytes([body[12], body[13], body[14], body[15]]),
        })
    }
}

/// `GameStatsUpdate` 4015: server echo of one member's stats.
///
/// Exe body read by `FUN_0055fa20` (VA `0x55fa20`, file `0x15fa20`,
/// `ev_f5391cd3…`): member `u8`, selector `u16`, `u16` value read by
/// the Life/Jam setter, then eight member ids in place order. Memoryer's
/// 13-byte echo has the same width and field order; the rank bytes are
/// member ids, not stored ranks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameStatsUpdate {
    /// Member slot the stats belong to.
    pub member_id: u8,
    /// Raw channel word; see [`StatKind::from_u16`].
    pub kind_code: u16,
    /// Channel value (`u16`).
    pub value: u16,
    /// Eight live-rank bytes.
    pub ranks: [u8; 8],
}

/// Body length of [`GameStatsUpdate`]: 1 + 2 + 2 + 8.
///
/// Wire width is live-proven: the gateway broadcasts 13 bytes with
/// the channel as Memoryer's `GameUpdateStatsType` (`ushort`).
pub const GAME_STATS_UPDATE_BODY_LEN: usize = 13;

impl GameStatsUpdate {
    /// Interpret the channel word. `None` means unknown.
    #[must_use]
    pub fn kind(self) -> Option<StatKind> {
        StatKind::from_u16(self.kind_code).ok()
    }

    /// Typed stats write for the peer mirror: slot, channel, value.
    ///
    /// `None` when the channel word is unknown; the rank broadcast
    /// below still applies then.
    #[must_use]
    pub fn stats_channel(self) -> Option<(u8, StatKind, u16)> {
        self.kind().map(|kind| (self.member_id, kind, self.value))
    }

    /// Eight live-rank bytes for the peer mirror.
    #[must_use]
    pub fn rank_packet(self) -> [u8; 8] {
        self.ranks
    }
}

impl WireMessage for GameStatsUpdate {
    const COMMAND: u16 = 4015;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(GAME_STATS_UPDATE_BODY_LEN);
        body.push(self.member_id);
        body.extend_from_slice(&self.kind_code.to_le_bytes());
        body.extend_from_slice(&self.value.to_le_bytes());
        body.extend_from_slice(&self.ranks);
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < GAME_STATS_UPDATE_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: GAME_STATS_UPDATE_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > GAME_STATS_UPDATE_BODY_LEN {
            return Err(Error::TrailingBytes(
                body.len() - GAME_STATS_UPDATE_BODY_LEN,
            ));
        }
        if body[0] >= 8 {
            return Err(Error::InvalidField {
                field: "game stats member slot",
                reason: "not below 8",
            });
        }
        let kind_code = u16::from_le_bytes([body[1], body[2]]);
        // Exe FUN_0055fa20 reads member < 8 (check at 0x55fa42-0x55fa49,
        // fresh batch EV_QA `ev_d1cd9c25…`, QA pin `ev_47a06c90…`) before
        // the selector value/ranks; another selector is the 11-byte
        // RankExchange form with no value word.
        StatKind::from_u16(kind_code)?;
        let mut ranks = [0u8; 8];
        ranks.copy_from_slice(&body[5..13]);
        Ok(Self {
            member_id: body[0],
            kind_code,
            value: u16::from_le_bytes([body[3], body[4]]),
            ranks,
        })
    }
}

/// Short 4015 form for an unhandled selector, read from handler
/// `FUN_0055fa20` (VA `0x55fa20`, file `0x15fa20`;
/// `ev_f5391cd3192dfca5a48e2442a0d68e1ca601a606bb720a92618202df8c338de4`).
/// Body: local member `u8`, selector `u16`, then eight member ids in
/// place order. The handler advances the packet cursor by two more
/// bytes for selectors `0` (Life) and `1` (Jam) before the eight ids,
/// so only a selector outside that pair can be this 11-byte form; the
/// handled pair uses the 13-byte [`GameStatsUpdate`] image. Every
/// selector still runs the eight-place rank loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RankExchange {
    /// Local member slot the exchange names.
    pub member_id: u8,
    /// Helper selector; `0`/`1` are handled, others are ignored.
    pub rank: u16,
    /// Member id at each leaderboard place, in order.
    pub ranked_members: [u8; 8],
}

/// Body length of [`RankExchange`]: `1 + 2 + 8`.
pub const RANK_EXCHANGE_BODY_LEN: usize = 11;
/// Highest valid member slot in the eight-seat member table.
const RANK_EXCHANGE_SEAT_LIMIT: u8 = 8;

impl WireMessage for RankExchange {
    const COMMAND: u16 = 4015;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(RANK_EXCHANGE_BODY_LEN);
        body.push(self.member_id);
        body.extend_from_slice(&self.rank.to_le_bytes());
        body.extend_from_slice(&self.ranked_members);
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < RANK_EXCHANGE_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: RANK_EXCHANGE_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > RANK_EXCHANGE_BODY_LEN {
            return Err(Error::TrailingBytes(body.len() - RANK_EXCHANGE_BODY_LEN));
        }
        if body[0] >= RANK_EXCHANGE_SEAT_LIMIT {
            return Err(Error::InvalidField {
                field: "rank-exchange member slot",
                reason: "not below 8",
            });
        }
        if matches!(word_at(body, 1), 0 | 1) {
            return Err(Error::InvalidField {
                field: "rank-exchange selector",
                reason: "handled selectors carry a value word and need 13 bytes",
            });
        }
        let mut ranked_members = [0u8; 8];
        ranked_members.copy_from_slice(&body[3..RANK_EXCHANGE_BODY_LEN]);
        Ok(Self {
            member_id: body[0],
            rank: word_at(body, 1),
            ranked_members,
        })
    }
}

/// Read one little-endian `u16` at `at` (bounds checked by callers).
fn word_at(body: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([body[at], body[at + 1]])
}

/// `SubmitScore` 4016: end-of-song tally (client to server).
///
/// Layout corroborated field-for-field by Memoryer
/// (`docs/net-protocol.md` §4c). The exe builder
/// `FUN_004dd460` (file `0xdd460`, case `0xfb0` compare at file
/// `0xdd4ba`, `ev_e48b6c1a…`) reads the seven `u16` tallies and the
/// score from the local member record, then derives the life byte
/// from the member's life word (see [`SubmitScore::life_wire_byte`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubmitScore {
    /// Cool hits.
    pub cool: u16,
    /// Good hits.
    pub good: u16,
    /// Bad hits.
    pub bad: u16,
    /// Misses.
    pub miss: u16,
    /// Best combo.
    pub max_combo: u16,
    /// Final jam level.
    pub jam: u16,
    /// Best jam level.
    pub max_jam: u16,
    /// Final score.
    pub score: u32,
    /// Remaining life, as the wire percent byte derived from the
    /// `0..=1000` life word (see [`SubmitScore::life_wire_byte`]).
    pub life: u8,
    /// Scroll-speed code.
    pub speed: u8,
    /// Long-note bonus total.
    pub long_note_score: i32,
}

impl SubmitScore {
    /// The 4016 life byte for one `0..=1000` life word, VERIFIED
    /// against 7.55 builder `FUN_004dd460` (file `0xdd460`): the
    /// word at member `+0x2150` (member base `0x77ee90 + slot *
    /// 0x2190`; read at file `0xddb83`, `ev_e48b6c1a…`) is scaled
    /// by 100, reduced by one half, divided by 1000.0 (double
    /// constants at VAs `0x644888` / `0x644020`) and truncated to
    /// an integer (control-word rounding at file `0xddbce`). For
    /// a word in `0..=1000` that truncation is exactly
    /// `(word - 1) / 10` (and 0 at word 0), so a full bar wires
    /// as 99, never 100. Words above the life maximum saturate.
    #[must_use]
    pub fn life_wire_byte(life_word: u16) -> u8 {
        let percent = u32::from(life_word.saturating_sub(1)) / 10;
        u8::try_from(percent).unwrap_or(u8::MAX)
    }
}

/// Body length of [`SubmitScore`]: 7×2 + 4 + 1 + 1 + 4.
const SUBMIT_SCORE_BODY_LEN: usize = 24;

impl WireMessage for SubmitScore {
    const COMMAND: u16 = 4016;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(SUBMIT_SCORE_BODY_LEN);
        for tally in [
            self.cool,
            self.good,
            self.bad,
            self.miss,
            self.max_combo,
            self.jam,
            self.max_jam,
        ] {
            body.extend_from_slice(&tally.to_le_bytes());
        }
        body.extend_from_slice(&self.score.to_le_bytes());
        body.push(self.life);
        body.push(self.speed);
        body.extend_from_slice(&self.long_note_score.to_le_bytes());
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < SUBMIT_SCORE_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: SUBMIT_SCORE_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > SUBMIT_SCORE_BODY_LEN {
            return Err(Error::TrailingBytes(body.len() - SUBMIT_SCORE_BODY_LEN));
        }
        Ok(Self {
            cool: word_at(body, 0),
            good: word_at(body, 2),
            bad: word_at(body, 4),
            miss: word_at(body, 6),
            max_combo: word_at(body, 8),
            jam: word_at(body, 10),
            max_jam: word_at(body, 12),
            score: u32::from_le_bytes([body[14], body[15], body[16], body[17]]),
            life: body[18],
            speed: body[19],
            long_note_score: i32::from_le_bytes([body[20], body[21], body[22], body[23]]),
        })
    }
}

/// `SyncMemberMusicState` 4036: publish our song readiness.
///
/// Single member-slot byte: the gateway indexes its room slots by
/// it (live-proven: slot 0 syncs and broadcasts member 0); the old
/// `music_state` name misread that byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncMemberMusicState {
    /// Room slot the sync belongs to.
    pub member_id: u8,
}

/// Body length of [`SyncMemberMusicState`].
const SYNC_MEMBER_MUSIC_STATE_BODY_LEN: usize = 1;

impl WireMessage for SyncMemberMusicState {
    const COMMAND: u16 = 4036;

    fn encode_body(&self) -> Vec<u8> {
        vec![self.member_id]
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < SYNC_MEMBER_MUSIC_STATE_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: SYNC_MEMBER_MUSIC_STATE_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > SYNC_MEMBER_MUSIC_STATE_BODY_LEN {
            return Err(Error::TrailingBytes(
                body.len() - SYNC_MEMBER_MUSIC_STATE_BODY_LEN,
            ));
        }
        Ok(Self { member_id: body[0] })
    }
}

/// Music-state byte the waiting room trades (`docs/music-availability.md`
/// §2; Memoryer `Encore.Data/Metadata/MusicState.cs`).
///
/// The exe computes it from the room's staged song (`0x7789d8`) and
/// the song table's `entry+0x15c` word through VA `0x4be690`, stores
/// it into the local seat (`+0x217c`), and sends it as the `4025`
/// body. `NoAccess` needs the PT-gate globals (`0x77ee28`,
/// `0x768b34`) that our client does not model yet — OPEN, §5.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MusicState {
    /// `0`: the chart file is on disk.
    Ready = 0,
    /// `1`: the song is known but its file is missing.
    NoMusic = 1,
    /// `2`: the song needs a purchase the account does not hold.
    NoAccess = 2,
    /// `4`: a download for this song is running.
    Downloading = 4,
}

impl MusicState {
    /// The exe's two-way answer for a room song (§2, VA `0x4be808`):
    /// `Ready` when the install carries the chart file, `NoMusic` when
    /// it does not.
    #[must_use]
    pub fn for_installed(installed: bool) -> Self {
        if installed {
            Self::Ready
        } else {
            Self::NoMusic
        }
    }

    /// Wire byte.
    #[must_use]
    pub fn code(self) -> u8 {
        self as u8
    }

    /// Parse a wire byte; anything but 0/1/2/4 is an error, so a wire
    /// change is loud instead of silently staging a bogus state.
    ///
    /// # Errors
    ///
    /// `Error::InvalidField` outside the four states.
    pub fn from_code(code: u8) -> Result<Self, Error> {
        match code {
            0 => Ok(Self::Ready),
            1 => Ok(Self::NoMusic),
            2 => Ok(Self::NoAccess),
            4 => Ok(Self::Downloading),
            _ => Err(Error::InvalidField {
                field: "music state",
                reason: "not 0, 1, 2 or 4",
            }),
        }
    }
}

/// `UpdateMusicState` 4025: announce our music state for the room's
/// song (client to server).
///
/// One state byte (§2: eight exe send sites push `0xfb9` with the byte
/// VA `0x4be690` computes, files `0xab613`…`0xb6a9e`; Memoryer
/// `UpdateMusicStateRequest` carries one `MusicState` field).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpdateMusicState {
    /// State our client reports for the room's song.
    pub state: MusicState,
}

/// Body length of [`UpdateMusicState`]: one state byte.
const UPDATE_MUSIC_STATE_BODY_LEN: usize = 1;

impl WireMessage for UpdateMusicState {
    const COMMAND: u16 = 4025;

    fn encode_body(&self) -> Vec<u8> {
        vec![self.state.code()]
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < UPDATE_MUSIC_STATE_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: UPDATE_MUSIC_STATE_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > UPDATE_MUSIC_STATE_BODY_LEN {
            return Err(Error::TrailingBytes(
                body.len() - UPDATE_MUSIC_STATE_BODY_LEN,
            ));
        }
        Ok(Self {
            state: MusicState::from_code(body[0])?,
        })
    }
}

/// `WaitingMusicChanged` 4001 (S→C event): the room's song changed.
///
/// The exe handler VA `0x55f2d0` (file `0x15f2d0`) reads a `u16` music
/// id, one difficulty byte and one speed byte, stores the id into the
/// staged room song (`0x7789d8`, variant nibble lifted to bits 28-31),
/// and queues the UI events the waiting rooms turn into their 4025
/// re-announcement (`docs/music-availability.md` §2). The body order
/// therefore matches [`SetRoomMusic`]'s request shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingMusicChanged {
    /// Song id the room switched to.
    pub music_id: u16,
    /// Chart difficulty code (`Difficulty::from_code`).
    pub difficulty: u8,
    /// Scroll-speed code (`GameSpeed` ordinal).
    pub speed: u8,
    /// Opaque trailing bytes carried through unchanged. The handler
    /// (VA `0x55f2d0`) reads only the id, difficulty and speed bytes.
    pub tail: Vec<u8>,
}

/// Body length of [`WaitingMusicChanged`]: 2 + 1 + 1.
const WAITING_MUSIC_CHANGED_BODY_LEN: usize = 4;

impl WireMessage for WaitingMusicChanged {
    const COMMAND: u16 = 4001;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(WAITING_MUSIC_CHANGED_BODY_LEN);
        body.extend_from_slice(&self.music_id.to_le_bytes());
        body.push(self.difficulty);
        body.push(self.speed);
        body.extend_from_slice(&self.tail);
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < WAITING_MUSIC_CHANGED_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: WAITING_MUSIC_CHANGED_BODY_LEN,
                have: body.len(),
            });
        }
        Ok(Self {
            music_id: u16::from_le_bytes([body[0], body[1]]),
            difficulty: body[2],
            speed: body[3],
            tail: body[WAITING_MUSIC_CHANGED_BODY_LEN..].to_vec(),
        })
    }
}

/// One member's music state inside [`AcquireMusic`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemberMusicState {
    /// Room slot the state belongs to.
    pub member_id: u8,
    /// State that member reports.
    pub state: MusicState,
}

/// Wire size of one [`MemberMusicState`]: member byte plus state byte.
const MEMBER_MUSIC_STATE_LEN: usize = 2;

/// `AcquireMusic` 4035 (S→C event): the room's per-member music
/// states, sent when a START needs the members to fetch the song.
///
/// Shape from §2's handler (a counted list whose entries forward
/// `(member, state)`, VA `0x5598f7`-area) and Memoryer
/// `AcquireMusicEventData` (one byte-counted collection of
/// member/state pairs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcquireMusic {
    /// One entry per member the server names.
    pub members: Vec<MemberMusicState>,
}

impl WireMessage for AcquireMusic {
    const COMMAND: u16 = 4035;

    fn encode_body(&self) -> Vec<u8> {
        let count = u8::try_from(self.members.len()).unwrap_or(u8::MAX);
        let mut body = Vec::with_capacity(1 + self.members.len() * MEMBER_MUSIC_STATE_LEN);
        body.push(count);
        for member in self.members.iter().take(usize::from(count)) {
            body.push(member.member_id);
            body.push(member.state.code());
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let count = usize::from(
            *body
                .first()
                .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?,
        );
        let need = 1 + count * MEMBER_MUSIC_STATE_LEN;
        if body.len() < need {
            return Err(Error::TruncatedMessage {
                need,
                have: body.len(),
            });
        }
        if body.len() > need {
            return Err(Error::TrailingBytes(body.len() - need));
        }
        let mut members = Vec::with_capacity(count);
        for row in body[1..].as_chunks::<MEMBER_MUSIC_STATE_LEN>().0 {
            members.push(MemberMusicState {
                member_id: row[0],
                state: MusicState::from_code(row[1])?,
            });
        }
        Ok(Self { members })
    }
}

/// `SyncMemberMusicState` 4037 (S→C event): one member's music state.
///
/// The suffix separates this broadcast from the `4036` request our
/// client sends. Shape from §2's handler VA `0x559990`: two one-byte
/// reads, the first matched against the local member id and the second
/// written into the seat's `+0x217c`; Memoryer
/// `SyncMemberMusicStateEventData` carries member then state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncMemberMusicStateEvent {
    /// Room slot the state belongs to.
    pub member_id: u8,
    /// State that member reports.
    pub state: MusicState,
}

impl WireMessage for SyncMemberMusicStateEvent {
    const COMMAND: u16 = 4037;

    fn encode_body(&self) -> Vec<u8> {
        vec![self.member_id, self.state.code()]
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < MEMBER_MUSIC_STATE_LEN {
            return Err(Error::TruncatedMessage {
                need: MEMBER_MUSIC_STATE_LEN,
                have: body.len(),
            });
        }
        if body.len() > MEMBER_MUSIC_STATE_LEN {
            return Err(Error::TrailingBytes(body.len() - MEMBER_MUSIC_STATE_LEN));
        }
        Ok(Self {
            member_id: body[0],
            state: MusicState::from_code(body[1])?,
        })
    }
}

/// `DownloadProgressChanged` 4039 (S→C event): a member's download
/// percentage.
///
/// Wire order percentage then member (§2: handler VA `0x559a10` reads
/// two one-byte fields and forwards `(percentage, member)`; Memoryer
/// `DownloadProgressChangedEventData` orders percentage first).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DownloadProgressChanged {
    /// Percent downloaded (`0..=100`).
    pub percentage: u8,
    /// Room slot downloading.
    pub member_id: u8,
}

impl WireMessage for DownloadProgressChanged {
    const COMMAND: u16 = 4039;

    fn encode_body(&self) -> Vec<u8> {
        vec![self.percentage, self.member_id]
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < MEMBER_MUSIC_STATE_LEN {
            return Err(Error::TruncatedMessage {
                need: MEMBER_MUSIC_STATE_LEN,
                have: body.len(),
            });
        }
        if body.len() > MEMBER_MUSIC_STATE_LEN {
            return Err(Error::TrailingBytes(body.len() - MEMBER_MUSIC_STATE_LEN));
        }
        Ok(Self {
            percentage: body[0],
            member_id: body[1],
        })
    }
}

/// `SyncMusicDownload` 5012: announce that one song's files finished
/// downloading and sit in the install's `Music` folder (client to
/// server).
///
/// One `u16` music id (`docs/net-protocol.md` §4c; Memoryer
/// `SyncMusicDownloadRequest`). The exe's send site is still OPEN (§5
/// item 3): the promote leg (§4) will own it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncMusicDownload {
    /// Song id whose download finished.
    pub music_id: u16,
}

impl WireMessage for SyncMusicDownload {
    const COMMAND: u16 = 5012;

    fn encode_body(&self) -> Vec<u8> {
        self.music_id.to_le_bytes().to_vec()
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
            music_id: word_at(body, 0),
        })
    }
}

/// One song row of the `GetMusicList` 4031 answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MusicListEntry {
    /// Song id (`u16`, as selected per room).
    pub id: u16,
    /// Note count on EX.
    pub notes_ex: u16,
    /// Note count on NX.
    pub notes_nx: u16,
    /// Note count on HX.
    pub notes_hx: u16,
}

/// Wire size of one [`MusicListEntry`]: 4 × `u16`.
const MUSIC_LIST_ENTRY_LEN: usize = 8;

/// `GetMusicList` 4031 answer: song catalog plus shop flag.
///
/// Exe handler `FUN_005593b0` (file `0x1593b0`, EV_4031) reads an
/// unsigned `u16` entry count, then 8-byte rows, then a one-byte
/// free-music flag; further trailing bytes are ignored so newer gateway
/// fields cannot break the list step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MusicListAnswer {
    /// Catalog rows.
    pub entries: Vec<MusicListEntry>,
    /// Every song is free (`FreeMusic` server option).
    pub free_music: bool,
}

impl WireMessage for MusicListAnswer {
    const COMMAND: u16 = 4031;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(2 + self.entries.len() * MUSIC_LIST_ENTRY_LEN + 1);
        let count = u16::try_from(self.entries.len()).unwrap_or(u16::MAX);
        body.extend_from_slice(&count.to_le_bytes());
        for entry in &self.entries {
            body.extend_from_slice(&entry.id.to_le_bytes());
            body.extend_from_slice(&entry.notes_ex.to_le_bytes());
            body.extend_from_slice(&entry.notes_nx.to_le_bytes());
            body.extend_from_slice(&entry.notes_hx.to_le_bytes());
        }
        body.push(u8::from(self.free_music));
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let entries = rows_u16_count_min(
            body,
            2,
            0,
            MUSIC_LIST_ENTRY_LEN,
            1,
            "music list count",
            "row bytes overflow address space",
            |row| {
                Ok(MusicListEntry {
                    id: u16::from_le_bytes([row[0], row[1]]),
                    notes_ex: u16::from_le_bytes([row[2], row[3]]),
                    notes_nx: u16::from_le_bytes([row[4], row[5]]),
                    notes_hx: u16::from_le_bytes([row[6], row[7]]),
                })
            },
        )?;
        let free_music = body[2 + entries.len() * MUSIC_LIST_ENTRY_LEN] != 0;
        Ok(Self {
            entries,
            free_music,
        })
    }
}

/// `SetDownloadProgress` 4038: FTP fetch progress (progress, member).
///
/// Field order per `docs/net-protocol.md` §4c.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetDownloadProgress {
    /// Percent downloaded.
    pub progress: u8,
    /// Member slot downloading.
    pub member_id: u8,
}

/// Body length of [`SetDownloadProgress`]: 1 + 1.
const SET_DOWNLOAD_PROGRESS_BODY_LEN: usize = 2;

impl WireMessage for SetDownloadProgress {
    const COMMAND: u16 = 4038;

    fn encode_body(&self) -> Vec<u8> {
        vec![self.progress, self.member_id]
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < SET_DOWNLOAD_PROGRESS_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: SET_DOWNLOAD_PROGRESS_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > SET_DOWNLOAD_PROGRESS_BODY_LEN {
            return Err(Error::TrailingBytes(
                body.len() - SET_DOWNLOAD_PROGRESS_BODY_LEN,
            ));
        }
        Ok(Self {
            progress: body[0],
            member_id: body[1],
        })
    }
}

// `Ready` 4008: the joined-guest readiness toggle (C->S). Empty body:
// all five exe send sites push a zero word then the opcode and send
// indirectly (`push 0; push 0xfa8`, files `0xacebe`, `0xb24f6`,
// `0xb36a0`, `0xb8450`, `0xb871f`) — no flag byte rides the wire.
// Memoryer agrees (`WaitingController.Ready()` takes no request).
song_empty!(Ready, 4008);

/// `SetRoomTeam` 4004: join a waiting-room team (C->S).
///
/// One `u8` team index (team 0..7): the toggle-select result
/// (`pressed - 0x16201004`, the eight `TEAMA..TEAMH` buttons
/// `0x16201004..0B`). The waiting dispatch `FUN_004b22d0` maps the
/// pressed button through the toggle helper `FUN_0048c810` (file
/// `0x8c810`, REA `ev_0f6bbde1...`; also the E1 planet-emblem
/// toggle) and sends opcode `0xfa4` with that index; when the room-mode
/// bytes permit it also sends `Ready` 4008 with 0 (ready cleared on a
/// team switch). Team identity is numeric everywhere — no team RTTI
/// class — and travels as `u8` in the room frames
/// (`JoinedRoom::team`, `RoomMember::team`, A-H as 0..7), so the
/// request repeats that byte.
///
/// OPEN: the per-opcode builder case behind the virtual send takes an
/// `int` argument; byte-width of the encoded team is evidence-pinned
/// only by the `u8` room fields. Next step — builder-switch dossier
/// for opcode `0xfa4` (byte vs dword case) plus a live gateway probe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetRoomTeam {
    /// Team index (0..7, `TEAMA`..`TEAMH`).
    pub team: u8,
}

/// Body length of [`SetRoomTeam`]: one team byte.
const SET_ROOM_TEAM_BODY_LEN: usize = 1;

/// Team count behind the 4004 toggle (`TEAMA..TEAMH`, 8-wide run).
const TEAM_COUNT: u8 = 8;

impl WireMessage for SetRoomTeam {
    const COMMAND: u16 = 4004;

    fn encode_body(&self) -> Vec<u8> {
        vec![self.team]
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < SET_ROOM_TEAM_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: SET_ROOM_TEAM_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > SET_ROOM_TEAM_BODY_LEN {
            return Err(Error::TrailingBytes(body.len() - SET_ROOM_TEAM_BODY_LEN));
        }
        if body[0] >= TEAM_COUNT {
            return Err(Error::InvalidField {
                field: "room team",
                reason: "not below 8",
            });
        }
        Ok(Self { team: body[0] })
    }
}

/// `RoomTeamChanged` 4007: team-change broadcast (S->C).
///
/// Five bytes: `u8` member slot (`< 8`) plus the `i32` member key.
/// Handler `FUN_0055f470` (file `0x15f470`, REA `ev_71e3467...`)
/// reads the slot size-1 then the key size-4 through the packet-reader
/// helper `0x555d20`, drops wider slots, refreshes the 8-slot waiting
/// UI through the stride-`0x2190` member table, and forwards
/// (`0x12`, 4007, slot, 0) into the UI event queue `0x478d50`.
/// The new team is NOT on the wire: the handler resolves it from the
/// member record behind the key (lookup byte at record `+4`, via
/// `0x540500`/`0x540520`). Shells therefore refresh the slot and
/// never decode the key itself as a team.
///
/// OPEN: the guest slot-fold lookup convention turning the member key
/// into a team byte (`docs/live-fold gap`) — do not touch here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoomTeamChanged {
    /// Member slot (`< 8`; the exe drops wider values).
    pub slot: u8,
    /// Member lookup key (resolved to a team via the member record).
    pub member_key: i32,
}

/// Body length of [`RoomTeamChanged`]: 1 + 4.
const ROOM_TEAM_CHANGED_BODY_LEN: usize = 5;

/// Seat count behind the 4007 slot guard (`cmp 8`, file `0x15f470`).
const TEAM_GUARD_SEAT_COUNT: u8 = 8;

impl WireMessage for RoomTeamChanged {
    const COMMAND: u16 = 4007;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(ROOM_TEAM_CHANGED_BODY_LEN);
        body.push(self.slot);
        body.extend_from_slice(&self.member_key.to_le_bytes());
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < ROOM_TEAM_CHANGED_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: ROOM_TEAM_CHANGED_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > ROOM_TEAM_CHANGED_BODY_LEN {
            return Err(Error::TrailingBytes(
                body.len() - ROOM_TEAM_CHANGED_BODY_LEN,
            ));
        }
        if body[0] >= TEAM_GUARD_SEAT_COUNT {
            return Err(Error::InvalidField {
                field: "team slot",
                reason: "not below 8",
            });
        }
        Ok(Self {
            slot: body[0],
            member_key: i32::from_le_bytes([body[1], body[2], body[3], body[4]]),
        })
    }
}

/// `MemberReadyStateChanged` 4009 event: one member flipped readiness.
///
/// Two bytes: `u8` member id, then the ready flag as one `0`/`1` byte.
/// Memoryer (`Messages/Events/Waiting/
/// `MemberReadyStateChangedEventData.cs`): byte `MemberId` (order 0),
/// bool `Ready` (order 1). Exe-verified handler at file `0x15f5b0`:
/// one size-1 member read through the packet-reader helper (`0x555d20`,
/// size pushed at file `0x15f5b4`), member guard `< 8` (compare at file
/// `0x15f5c6`, drop past it), then the ready byte reads straight into
/// the member table at slot `+0x32` (size-1 read at file `0x140d77`,
/// dest slot base `+0x32` at file `0x140d7c`) — self base `0x77cd00`
/// when the packet member matches the local id at `0x77cd04`, else
/// slot base `0x77ee90 + member * 0x2190` — then forwards
/// `(0x12, 4009, member, 0)` into the UI event queue (`0x478d50`,
/// pushes at files `0x15f60b`-`0x15f61f`). The same `+0x32` byte gates
/// the host START path (file `0xb5560`: nonzero means ready). Observed
/// with GNU objdump 2.47 slices plus Python byte scans over the
/// read-only 7.55 copy; no new REA dossier filed. Memoryer shapes are
/// corroboration; the two one-byte reads are the byte-verified part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemberReadyStateChanged {
    /// Member slot (`< 8`; the exe drops wider values).
    pub member_id: u8,
    /// New readiness.
    pub ready: bool,
}

/// Body length of [`MemberReadyStateChanged`]: 1 + 1.
const MEMBER_READY_STATE_CHANGED_BODY_LEN: usize = 2;

/// Seat count behind the 4009 member guard (`cmp 8`, file `0x15f5c6`).
const READY_GUARD_SEAT_COUNT: u8 = 8;

impl WireMessage for MemberReadyStateChanged {
    const COMMAND: u16 = 4009;

    fn encode_body(&self) -> Vec<u8> {
        vec![self.member_id, u8::from(self.ready)]
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < MEMBER_READY_STATE_CHANGED_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: MEMBER_READY_STATE_CHANGED_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > MEMBER_READY_STATE_CHANGED_BODY_LEN {
            return Err(Error::TrailingBytes(
                body.len() - MEMBER_READY_STATE_CHANGED_BODY_LEN,
            ));
        }
        if body[0] >= READY_GUARD_SEAT_COUNT {
            return Err(Error::InvalidField {
                field: "ready member",
                reason: "not below 8",
            });
        }
        let ready = match body[1] {
            0 => false,
            1 => true,
            _ => {
                return Err(Error::InvalidField {
                    field: "ready flag",
                    reason: "not 0 or 1",
                });
            }
        };
        Ok(Self {
            member_id: body[0],
            ready,
        })
    }
}

/// `ScoreSubmission` 4017: one member's tally reached the tracker.
///
/// Single `u8` member slot. Live-proven: the gateway broadcasts a
/// 1-byte body naming the submitting slot (local Memoryer Full-mode
/// song flow, `00` for the solo member). Exe shape corroboration:
/// case file `0x1586cc` (dispatcher subtract-base slot: byte-table
/// file `0x158a68` index `0x0e` holds slot `0x07`, address-table file
/// `0x1589f4` slot 7 — shared edges `ev_c7b26aac`/`ev_9412e595` in
/// `extracted/rea-4015-dossier.json`) calls handler VA `0x55fba0`
/// (file `0x15fba0`), which performs one size-1 read through the
/// packet-reader helper (`0x555d20`, size push at file `0x15fbad`).
/// Observed with GNU objdump 2.47 slices plus Python 3.14.9 byte
/// scans over the read-only 7.55 copy; no new REA dossier filed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScoreSubmission {
    /// Room slot whose tally arrived.
    pub member_id: u8,
}

/// Body length of [`ScoreSubmission`]: one member byte.
const SCORE_SUBMISSION_BODY_LEN: usize = 1;

impl WireMessage for ScoreSubmission {
    const COMMAND: u16 = 4017;

    fn encode_body(&self) -> Vec<u8> {
        vec![self.member_id]
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < SCORE_SUBMISSION_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: SCORE_SUBMISSION_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > SCORE_SUBMISSION_BODY_LEN {
            return Err(Error::TrailingBytes(body.len() - SCORE_SUBMISSION_BODY_LEN));
        }
        Ok(Self { member_id: body[0] })
    }
}

/// Per-member verdict inside [`ScoreCompleted`] (Memoryer
/// `ScoreCompletedEventData.MatchResult`).
///
/// Exe-side the verdict byte lands raw at member slot `+0x2166`
/// (row-reader size-1 read, push file `0x14126a`, call file `0x141279`,
/// wire record offset 26 — fresh batch EV_QA `ev_d1cd9c25…`); the
/// Draw/Win/Lose labels are Memoryer-corroborated against that byte and
/// any other byte is preserved as [`MatchResult::Raw`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchResult {
    /// Tied top score.
    Draw,
    /// Sole top score.
    Win,
    /// Beaten.
    Lose,
    /// Any other wire byte, kept raw.
    Raw(u8),
}

impl MatchResult {
    /// Parse a wire byte; bytes outside 0–2 stay raw.
    #[must_use]
    pub fn from_u8(value: u8) -> Self {
        match value {
            0 => Self::Draw,
            1 => Self::Win,
            2 => Self::Lose,
            other => Self::Raw(other),
        }
    }

    /// Wire byte (the original raw byte for [`Self::Raw`]).
    #[must_use]
    pub fn as_u8(self) -> u8 {
        match self {
            Self::Draw => 0,
            Self::Win => 1,
            Self::Lose => 2,
            Self::Raw(value) => value,
        }
    }
}

/// One ranked tally row inside [`ScoreCompleted`] (Memoryer
/// `ScoreCompletedEventData.ScoreEntry`).
///
/// Every nullable field rides the wire as its raw value: the live
/// gateway populates all of them (the publisher assigns every field
/// and skips absent members instead of nulling fields), so a body
/// that ends mid-row is truncated, never sparse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScoreEntry {
    /// Room slot this row belongs to.
    pub member_id: u8,
    /// Tracker accepted the tally.
    pub active: bool,
    /// Cool hits.
    pub cool: u16,
    /// Good hits.
    pub good: u16,
    /// Bad hits.
    pub bad: u16,
    /// Misses.
    pub miss: u16,
    /// Best combo.
    pub max_combo: u16,
    /// Final jam level.
    pub jam: u16,
    /// Final score.
    pub score: u32,
    /// Server-computed reward.
    pub reward: u16,
    /// Member level after the game.
    pub level: i32,
    /// Member experience after the game.
    pub experience: i32,
    /// Draw/win/lose verdict.
    pub result: MatchResult,
    /// Member gem after the game.
    pub gem: i32,
    /// Member cash point after the game.
    pub cash_point: i32,
    /// Scroll-speed code.
    pub speed: u8,
    /// Long-note bonus total.
    pub long_note_score: i32,
}

/// Wire size of one active [`ScoreEntry`] row (5-byte row head plus
/// the 40-byte record): 1 + 4 + 6×2 + 4 + 2 + 4 + 4 + 1 + 4 + 4 + 1 + 4.
const SCORE_ENTRY_LEN: usize = SCORE_ROW_HEAD_LEN + SCORE_RECORD_LEN;
/// Wire size of the per-row member + value gate: `u8` + `i32`.
const SCORE_ROW_HEAD_LEN: usize = 5;
/// Wire size of the 40-byte row record read by `FUN_005411a0` (15
/// reads: six u16, u32, u16, two u32, u8, two u32, u8, u32).
const SCORE_RECORD_LEN: usize = 40;
/// Wire size of the [`ScoreCompleted`] head: `i32` count + `u8` master.
const SCORE_COMPLETED_HEAD_LEN: usize = 5;

/// Read one little-endian `u32` at `at`.
fn dword_at(body: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([body[at], body[at + 1], body[at + 2], body[at + 3]])
}

/// Read one little-endian `i32` at `at`.
fn s32_at(body: &[u8], at: usize) -> i32 {
    i32::from_le_bytes([body[at], body[at + 1], body[at + 2], body[at + 3]])
}

/// Parse one 40-byte [`ScoreEntry`] record for an admitted member.
fn decode_score_record(member_id: u8, chunk: &[u8]) -> Result<ScoreEntry, Error> {
    debug_assert_eq!(chunk.len(), SCORE_RECORD_LEN);
    Ok(ScoreEntry {
        member_id,
        active: true,
        cool: word_at(chunk, 0),
        good: word_at(chunk, 2),
        bad: word_at(chunk, 4),
        miss: word_at(chunk, 6),
        max_combo: word_at(chunk, 8),
        jam: word_at(chunk, 10),
        score: dword_at(chunk, 12),
        reward: word_at(chunk, 16),
        level: s32_at(chunk, 18),
        experience: s32_at(chunk, 22),
        result: MatchResult::from_u8(chunk[26]),
        gem: s32_at(chunk, 27),
        cash_point: s32_at(chunk, 31),
        speed: chunk[35],
        long_note_score: s32_at(chunk, 36),
    })
}

/// Write one 40-byte [`ScoreEntry`] record in field order.
fn encode_score_record(entry: &ScoreEntry, body: &mut Vec<u8>) {
    for tally in [
        entry.cool,
        entry.good,
        entry.bad,
        entry.miss,
        entry.max_combo,
        entry.jam,
    ] {
        body.extend_from_slice(&tally.to_le_bytes());
    }
    body.extend_from_slice(&entry.score.to_le_bytes());
    body.extend_from_slice(&entry.reward.to_le_bytes());
    body.extend_from_slice(&entry.level.to_le_bytes());
    body.extend_from_slice(&entry.experience.to_le_bytes());
    body.push(entry.result.as_u8());
    body.extend_from_slice(&entry.gem.to_le_bytes());
    body.extend_from_slice(&entry.cash_point.to_le_bytes());
    body.push(entry.speed);
    body.extend_from_slice(&entry.long_note_score.to_le_bytes());
}

/// `ScoreCompleted` 4018: final ranked tallies for the room.
///
/// `i32` row count, `u8` room-master slot, then that many variable rows:
/// each starts with `u8` member + `i32` value (5 bytes); member < 8 with
/// value 1 then carries the 40-byte record (`FUN_005411a0`); member >= 8
/// drains the record without committing it; other rows end at 5 bytes.
/// Live-proven: a solo submit against
/// the local Memoryer Full-mode gateway broadcasts a 50-byte body
/// (count 1, master 0, one full row echoing the 4016 tally plus
/// server rewards/levels — see
/// `score_completed_decodes_live_capture`). Exe-verified handler
/// VA `0x55fbe0` (file `0x15fbe0`, 797 B): count size-4 read (push file
/// `0x15fc28`, call `0x15fc31`) plus master size-1 read (push file
/// `0x15fc36`, call `0x15fc3f`); per-row member size-1 (push file
/// `0x15fd34`, call `0x15fd3d`) plus active size-4 (push file `0x15fd42`,
/// call `0x15fd4b`), guard member `< 8` (compare file `0x15fd54`) with a
/// scratch-drain path that still consumes the row (row-reader call file
/// `0x15fd75`), admit only active `== 1` (compare file `0x15fd8e`).
/// The row reader VA `0x5411a0` (file `0x1411a0`, 316 B) then performs
/// the remaining 15 sized reads in fixed wire order — six u16 (slot +
/// `0x2142`/`44`/`46`/`48`/`5C`/`4C`), u32 score via a local into slot +
/// `0x2160`, u16 reward (+`0x2164`), two u32 (+`0x20`/`0x24`), u8 result
/// (+`0x2166`), two u32 (+`0x2C`/`0x2128`), u8 speed (+`0x2168`), u32
/// long-note (+`0x2158`) — committing into the member slot (`0x77ee90` +
/// member × `0x2190`, self base `0x77cd00`, self arm copies `0x2190`
/// bytes into the table slot). Tail counts the 8 place flags at
/// `0x778a1e` into global `0x7789fc` and forwards (`0x12`, 4018, 0, 0).
/// Dispatcher edge: index `0x0F` holds entry 8 → case file `0x1586dd` →
/// single caller (site file `0x1586e1`). Dossier (`ev_476a9085…`,
/// `ev_e5954df4…`, `ev_cbd5ca48…`, `ev_6902875a…`, `ev_5308dcbd…`,
/// `ev_d19ae823…`; open items `ev_bab8aa66…`, now closed below except
/// the global labels). Observed with GNU objdump 2.47 slices plus
/// Python 3.14.9 byte scans over the read-only 7.55 copy; no new REA
/// dossier filed.
///
/// Closed verdicts. No count clamp: the only `push 8` in the handler is
/// the flag-array memset length (file `0x15fc17`) and the only compare
/// against 8 is the per-row member guard (file `0x15fd54`); all three loop
/// exits compare the index against the count word (files `0x15fc80`,
/// `0x15fce2`, `0x15fd28`, signed `jge`), so any non-negative count runs
/// and a negative count trips zero rows. The old decoder 8-cap was
/// Memoryer `maxCount: 8`, never exe behavior, so any funded count
/// decodes (unfunded counts report `TruncatedMessage`). Slot `+0x30` is
/// the room-master marker: the head splits on master byte == local id
/// (`0x77cd04`, compare files `0x55fc5b`/`0x55fcc1`) and the one-byte
/// writer VA `0x5400b0` (store at slot `+0x30`, file `0x1400bd`) sets
/// self `+0x30 = 1` when we are master (call file `0x15fc66`, clearing
/// table mirrors over the first-count slots via the `0x77eec0` read at
/// file `0x15fc8e`, clear call file `0x15fcb6`) versus self `+0x30 = 0`
/// plus table master slot `+0x30 = 1` (calls files `0x15fcc8`/`0x15fcf8`/
/// `0x15fd11`) otherwise. The row reader's 15 stores never touch `+0x30`,
/// so the flags survive the commits (self and table objects are
/// distinct: `0x77cd00` vs `0x77ee90 + member × 0x2190`). Self-arm
/// globals keep pinned sources but OPEN labels: `0x768b68` takes self
/// `+0x24` (files `0x15fe01`–`0x15fe13`), `0x768b44` accumulates the word
/// at absolute `0x77ee64` (files `0x15fe19`–`0x15fe33`), `0x768b70` takes
/// absolute `0x77ee74` (files `0x15fe39`–`0x15fe4b`); the same triple
/// recurs in the sibling handler at files `0x160060`/`0x160081`/`0x160098`,
/// and a bulk-load handler at VA `0x55a350` (case file `0x158424`) reads
/// eight dwords straight into `0x768b44`–`0x768b70` plus one byte into
/// `0x768b6c`. Self `+0x24` is the experience slot (row-reader dest
/// `+0x24` ← wire row offset 27), which is corroboration, not a label
/// for the globals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoreCompleted {
    /// Room-master slot.
    pub room_master: u8,
    /// Ranked tally rows (best score first).
    pub scores: Vec<ScoreEntry>,
}

impl WireMessage for ScoreCompleted {
    const COMMAND: u16 = 4018;

    fn encode_body(&self) -> Vec<u8> {
        let mut body =
            Vec::with_capacity(SCORE_COMPLETED_HEAD_LEN + self.scores.len() * SCORE_ENTRY_LEN);
        let count = i32::try_from(self.scores.len()).unwrap_or(i32::MAX);
        body.extend_from_slice(&count.to_le_bytes());
        body.push(self.room_master);
        for entry in &self.scores {
            body.push(entry.member_id);
            body.extend_from_slice(&i32::from(entry.active).to_le_bytes());
            if entry.member_id >= 8 || entry.active {
                encode_score_record(entry, &mut body);
            }
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < SCORE_COMPLETED_HEAD_LEN {
            return Err(Error::TruncatedMessage {
                need: SCORE_COMPLETED_HEAD_LEN,
                have: body.len(),
            });
        }
        // Exe handler FUN_0055fbe0 (file 0x15fbe0, EV_4018) loop exits use
        // signed JGE (files 0x15fc83/0x15fce5/0x15fd2e), so a negative count
        // runs zero rows instead of rejecting the frame.
        let count = usize::try_from(s32_at(body, 0)).unwrap_or(0);
        let mut scores = Vec::new();
        let mut at = SCORE_COMPLETED_HEAD_LEN;
        for _ in 0..count {
            let head_end = at
                .checked_add(SCORE_ROW_HEAD_LEN)
                .ok_or(Error::InvalidField {
                    field: "score count",
                    reason: "row bytes overflow address space",
                })?;
            if body.len() < head_end {
                return Err(Error::TruncatedMessage {
                    need: head_end,
                    have: body.len(),
                });
            }
            let member_id = body[at];
            let value = s32_at(body, at + 1);
            at = head_end;
            let has_record = member_id >= 8 || value == 1;
            if has_record {
                let record_end = at + SCORE_RECORD_LEN;
                if body.len() < record_end {
                    return Err(Error::TruncatedMessage {
                        need: record_end,
                        have: body.len(),
                    });
                }
                if member_id < 8 {
                    scores.push(decode_score_record(member_id, &body[at..record_end])?);
                }
                at = record_end;
            }
        }
        if at != body.len() {
            return Err(Error::TrailingBytes(body.len() - at));
        }
        Ok(Self {
            room_master: body[4],
            scores,
        })
    }
}

/// Member-slot offset that holds a 4040 leaderboard place (VA
/// `0x5414a0`, file `0x1414ad`, REA `ev_4684b913…`). The whole-image
/// byte sweep `ev_94ff31c9…` finds the reset and writer here but no
/// gameplay reader, so this word is traced, never painted as a rank.
pub const RESULT_RANK_PLACE_OFFSET: u32 = 0x217d;
/// Member-slot offset the Result rank column reads: the locally
/// computed team table built by `FUN_004c49a0` (REA `ev_51da7213…`).
pub const RESULT_RANK_COLUMN_OFFSET: u32 = 0x10d2c;

/// `GameRankUpdate` 4040: leaderboard place per member.
///
/// Eight rank bytes; byte `i` holds the member id on leaderboard
/// place `i` (`0xff` marks an empty place — the same
/// member-ids-plus-`0xff`-pad shape as the 4015 rank bytes,
/// live-proven there per `docs/relay.md` §12). Memoryer-only shape:
/// the `FinalizeRank` broadcast stays commented out server-side, so
/// no live bytes exist; the decoder is ready for the wire form when
/// a gateway emits it. Exe shape corroboration: case file `0x158798`
/// (byte-table file `0x158a68` index `0x25` holds slot `0x12`,
/// address-table file `0x1589f4` slot `0x12` — shared edges
/// `ev_c7b26aac`/`ev_9412e595`) calls handler VA `0x559a60` (file
/// `0x159a60`), which reads byte-sized through the packet-reader
/// helper (`0x555d20`, size push at file `0x159a8b`) and walks the
/// member table (stride `0x2190`, self base `0x77cd00`, table base
/// `0x77ee90`, immediates in range). Each delivered place index lands in
/// the member slot at `+0x217d` through the notify writer VA `0x5414a0`
/// (single store, file `0x1414ad`; self arm on `0x77cd00` at file
/// `0x159acf`, table arm at file `0x159b1a`, gated on the `0x77cd05`
/// byte plus the local id at `0x77cd04` — `ev_4684b913…`). The places
/// reset to `0xff` in the slot-reset routine (`mov [reg+0x217d], 0xff`
/// at file `0x13fccb`), matching the wire `0xff` empty-place pad, so the
/// stored verdict is the leaderboard place index and nothing wider is
/// claimed: gameplay use of the places stays OPEN. Observed with GNU objdump 2.47
/// slices plus Python 3.14.9 byte scans over the read-only 7.55 copy;
/// no new REA dossier filed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameRankUpdate {
    /// Member id on each leaderboard place (`0xff` = empty).
    pub member_ranks: [u8; 8],
}

/// Body length of [`GameRankUpdate`]: eight rank bytes.
const GAME_RANK_UPDATE_BODY_LEN: usize = 8;

impl WireMessage for GameRankUpdate {
    const COMMAND: u16 = 4040;

    fn encode_body(&self) -> Vec<u8> {
        self.member_ranks.to_vec()
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < GAME_RANK_UPDATE_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: GAME_RANK_UPDATE_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > GAME_RANK_UPDATE_BODY_LEN {
            return Err(Error::TrailingBytes(body.len() - GAME_RANK_UPDATE_BODY_LEN));
        }
        let mut member_ranks = [0u8; GAME_RANK_UPDATE_BODY_LEN];
        member_ranks.copy_from_slice(&body[..GAME_RANK_UPDATE_BODY_LEN]);
        Ok(Self { member_ranks })
    }
}

#[cfg(test)]
mod song_sync_tests {
    use super::*;
    use crate::command::{Event, Request};
    use crate::frame::decode_frame;

    /// seam: enum/codec consistency; builders/anchors EV_H `ev_2aa8fa32…`
    /// (4014/4016), EV_B `ev_792c43be…` (4001/4003/4005/4009/4011/4013/
    /// 4015), EV_HDR `ev_8882cfbf…`.
    #[test]
    fn command_ids_match_song_types() {
        assert_eq!(SetRoomMusic::COMMAND, Request::SetRoomMusic as u16);
        assert_eq!(SetRoomTeam::COMMAND, Request::SetRoomTeam as u16);
        assert_eq!(RoomTeamChanged::COMMAND, Event::RoomTeamChanged as u16);
        assert_eq!(Ready::COMMAND, Request::Ready as u16);
        assert_eq!(StartGame::COMMAND, Request::StartGame as u16);
        assert_eq!(
            ConfirmMusicLoaded::COMMAND,
            Request::ConfirmMusicLoaded as u16
        );
        assert_eq!(UpdateGameStats::COMMAND, Request::UpdateGameStats as u16);
        assert_eq!(GameStatsUpdate::COMMAND, Event::GameStatsUpdate as u16);
        assert_eq!(SubmitScore::COMMAND, Request::SubmitScore as u16);
        assert_eq!(
            MemberReadyStateChanged::COMMAND,
            Event::UserReadyStateChanged as u16
        );
        assert_eq!(ExitPlaying::COMMAND, Request::ExitPlaying as u16);
        assert_eq!(GetMusicList::COMMAND, Request::GetMusicList as u16);
        assert_eq!(
            SyncMemberMusicState::COMMAND,
            Request::SyncMemberMusicState as u16
        );
        assert_eq!(
            SetDownloadProgress::COMMAND,
            Request::SetDownloadProgress as u16
        );
        assert_eq!(FinalizeRank::COMMAND, Request::FinalizeRank as u16);
    }

    /// seam: enum/codec consistency; tally handlers EV_C
    /// `ev_23cfe671…` (4017/4018/4040).
    #[test]
    fn command_ids_match_tally_answers() {
        use crate::command::Event;
        assert_eq!(ScoreSubmission::COMMAND, Event::ScoreSubmission as u16);
        assert_eq!(ScoreCompleted::COMMAND, Event::ScoreCompleted as u16);
        assert_eq!(GameRankUpdate::COMMAND, Event::GameRankUpdate as u16);
        assert_eq!(ScoreSubmission::COMMAND, 4017);
        assert_eq!(ScoreCompleted::COMMAND, 4018);
        assert_eq!(GameRankUpdate::COMMAND, 4040);
    }

    /// Exe row reader stores the verdict byte raw at +0x2166
    /// (FUN_005411a0, EV_C `ev_23cfe671…`, EV_QA `ev_d1cd9c25…`);
    /// bytes outside 0..2 stay raw; Draw/Win/Lose labels are Memoryer
    /// names for 0/1/2.
    #[test]
    fn match_result_keeps_unknown_verdict_bytes_raw() {
        assert_eq!(MatchResult::from_u8(0), MatchResult::Draw);
        assert_eq!(MatchResult::from_u8(1), MatchResult::Win);
        assert_eq!(MatchResult::from_u8(2), MatchResult::Lose);
        assert_eq!(MatchResult::from_u8(9), MatchResult::Raw(9));
        for value in [0u8, 1, 2, 3, 9, 0xff] {
            assert_eq!(MatchResult::from_u8(value).as_u8(), value);
        }
    }

    /// Exe FUN_0055fba0 (file 0x15fba0, EV_C `ev_23cfe671…`) reads one
    /// member byte and forwards 4017 when it is below 8.
    #[test]
    fn score_submission_round_trips_member_byte() {
        // Named decoder #898: `docs/net-protocol.md` §4c 4017 —
        // handler file `0x15fba0`, one-byte read `0x15fbad`, case
        // `0x1586cc`; the member byte is the whole body.
        let submitted = ScoreSubmission { member_id: 2 };
        assert_eq!(submitted.encode_body(), vec![0x02]);
        let frame = decode_frame(&submitted.encode()).unwrap();
        assert_eq!(frame.id, 4017);
        assert_eq!(ScoreSubmission::decode_frame(&frame), Ok(submitted));
    }

    /// seam: strict one-byte guard; exe FUN_0055fba0 reads one byte
    /// (EV_C `ev_23cfe671…`).
    #[test]
    fn score_submission_rejects_empty_body() {
        assert_eq!(
            ScoreSubmission::decode_body(&[]),
            Err(Error::TruncatedMessage { need: 1, have: 0 })
        );
    }

    /// seam: strict width policy; exe handler reads one byte and ignores
    /// leftovers (EV_C `ev_23cfe671…`).
    #[test]
    fn score_submission_rejects_trailing_bytes() {
        assert_eq!(
            ScoreSubmission::decode_body(&[0x00, 0x01]),
            Err(Error::TrailingBytes(1))
        );
    }

    fn live_score_entry() -> ScoreEntry {
        ScoreEntry {
            member_id: 0,
            active: true,
            cool: 10,
            good: 20,
            bad: 5,
            miss: 3,
            max_combo: 100,
            jam: 9,
            score: 123_456,
            reward: 213,
            level: 2,
            experience: 1911,
            result: MatchResult::Win,
            gem: 10133,
            cash_point: 0,
            speed: 1,
            long_note_score: 50,
        }
    }

    fn live_completed_body() -> Vec<u8> {
        vec![
            0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x0a, 0x00, 0x14, 0x00,
            0x05, 0x00, 0x03, 0x00, 0x64, 0x00, 0x09, 0x00, 0x40, 0xe2, 0x01, 0x00, 0xd5, 0x00,
            0x02, 0x00, 0x00, 0x00, 0x77, 0x07, 0x00, 0x00, 0x01, 0x95, 0x27, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x01, 0x32, 0x00, 0x00, 0x00,
        ]
    }

    /// Exe FUN_0055fbe0 (file 0x15fbe0, EV_C `ev_23cfe671…`) + row reader
    /// FUN_005411a0 (EV_C) read i32 count, u8 master, then 45-byte rows in
    /// the live 50-byte solo capture order.
    #[test]
    fn score_completed_decodes_live_capture() {
        // Named decoder #898: `docs/net-protocol.md` §4c 4018 —
        // handler file `0x15fbe0`, count read `0x15fc28`, row reader
        // `0x1411a0`. Solo submit against the local Memoryer gateway:
        // count 1, master 0, one full row echoing the 4016 tally
        // (10/20/5/3, combo 100, jam 9, 123456, life survived) plus
        // server rewards and post-game levels.
        let body = live_completed_body();
        assert_eq!(body.len(), 50);
        let completed = ScoreCompleted::decode_body(&body).unwrap();
        assert_eq!(completed.room_master, 0);
        assert_eq!(completed.scores, vec![live_score_entry()]);
        assert_eq!(completed.encode_body(), body);
        let frame = decode_frame(&completed.encode()).unwrap();
        assert_eq!(frame.id, 4018);
        assert_eq!(ScoreCompleted::decode_frame(&frame), Ok(completed));
    }

    // Exe handler FUN_0055fbe0 (file 0x15fbe0, EV_4018): all three loop
    // exits are signed JGE (files 0x15fc83/0x15fce5/0x15fd2e), so a
    // negative count runs zero rows and the master byte still decodes.
    /// Exe FUN_0055fbe0 loop exits use signed JGE (files
    /// 0x15fc83/0x15fce5/0x15fd2e, EV_C `ev_23cfe671…`), so negative count
    /// runs zero rows and the master byte still reads.
    #[test]
    fn score_completed_negative_count_decodes_zero_rows() {
        let completed = ScoreCompleted::decode_body(&[0xFF, 0xFF, 0xFF, 0xFF, 0x00]).unwrap();
        assert_eq!(completed.room_master, 0);
        assert!(completed.scores.is_empty());
    }

    /// Exe FUN_0055fbe0 reads count i32 and master u8 before the row loop
    /// (EV_C `ev_23cfe671…`).
    #[test]
    fn score_completed_decodes_empty_count() {
        let completed = ScoreCompleted::decode_body(&[0x00, 0x00, 0x00, 0x00, 0x03]).unwrap();
        assert_eq!(completed.room_master, 3);
        assert!(completed.scores.is_empty());
    }

    /// Exe FUN_0055fbe0 has no count clamp: the loop exits test the count
    /// word only (files 0x15fc83/0x15fce5/0x15fd2e, EV_C
    /// `ev_23cfe671…`).
    #[test]
    fn score_completed_decodes_more_than_eight_rows() {
        // The exe caps nothing: nine funded rows decode (Memoryer's
        // `maxCount: 8` was never exe behavior). Same pin as the
        // unfunded-count guard: `docs/net-protocol.md` §4c `4018`
        // (ticket #900 cites line 132), handler file `0x15fbe0`:
        // `push 8` at `0x15fc17` is the flag memset, the only `8`
        // compare is the member guard at `0x15fd54`, and the loop
        // exits at `0x15fc80`/`0x15fce2`/`0x15fd28` test the count.
        // Red proof: forcing `count.min(8)` in `decode_body` failed this
        // guard with `TrailingBytes(45)` (nine funded rows).
        let entry = live_score_entry();
        let completed = ScoreCompleted {
            room_master: 0,
            scores: vec![entry; 9],
        };
        let body = completed.encode_body();
        assert_eq!(body.len(), SCORE_COMPLETED_HEAD_LEN + 9 * SCORE_ENTRY_LEN);
        let back = ScoreCompleted::decode_body(&body).unwrap();
        assert_eq!(back.scores.len(), 9);
        assert_eq!(back, completed);
    }

    /// Exe FUN_0055fbe0 has no count clamp (EV_C `ev_23cfe671…`, EV_QA
    /// `ev_d1cd9c25…`): a huge funded count continues past nine rows and
    /// reports truncation at the next missing row header.
    #[test]
    fn score_completed_reports_unfunded_count_without_capping() {
        let entry = live_score_entry();
        let completed = ScoreCompleted {
            room_master: 0,
            scores: vec![entry; 9],
        };
        let mut body = completed.encode_body();
        body[..4].copy_from_slice(&100_000i32.to_le_bytes());
        let used = body.len();
        assert_eq!(
            ScoreCompleted::decode_body(&body),
            Err(Error::TruncatedMessage {
                need: used + SCORE_ROW_HEAD_LEN,
                have: used,
            })
        );
    }

    /// seam: strict width plan; exe reader has no bounds check (EV_C
    /// `ev_23cfe671…`).
    #[test]
    fn score_completed_rejects_truncated_row() {
        let mut body = live_completed_body();
        body.pop();
        assert_eq!(
            ScoreCompleted::decode_body(&body),
            Err(Error::TruncatedMessage { need: 50, have: 49 })
        );
    }

    /// seam: strict width policy; exe handler ignores leftover bytes
    /// (EV_C `ev_23cfe671…`).
    #[test]
    fn score_completed_rejects_trailing_bytes() {
        let mut body = live_completed_body();
        body.push(0x00);
        assert_eq!(
            ScoreCompleted::decode_body(&body),
            Err(Error::TrailingBytes(1))
        );
    }

    /// Exe row reader stores any verdict byte raw at +0x2166
    /// (FUN_005411a0, EV_C `ev_23cfe671…`, EV_QA `ev_d1cd9c25…`); no
    /// 0..2 check exists, and re-encoding keeps the raw byte.
    #[test]
    fn score_completed_keeps_a_raw_verdict_byte() {
        let mut body = live_completed_body();
        body[5 + 31] = 0x09;
        let completed = ScoreCompleted::decode_body(&body).unwrap();
        assert_eq!(completed.scores[0].result, MatchResult::Raw(9));
        assert_eq!(completed.encode_body(), body);
    }

    /// Exe FUN_0055fbe0 reads member u8 + value i32 per row. For member
    /// < 8 only value == 1 reads the 40-byte record; other values consume
    /// no record. Member >= 8 consumes the 40-byte record and commits
    /// nothing (fresh batch EV_QA `ev_d1cd9c25…`, EV_C
    /// `ev_23cfe671…`).
    #[test]
    fn score_completed_skips_inactive_and_out_of_range_rows() {
        let mut body = vec![2, 0, 0, 0, 0];
        // row 1: member 0, value 9 -> no record
        body.extend_from_slice(&[0, 9, 0, 0, 0]);
        // row 2: member 8, value 1 -> 40-byte record consumed, not committed
        body.extend_from_slice(&[8, 1, 0, 0, 0]);
        body.extend_from_slice(&[0u8; SCORE_RECORD_LEN]);
        let completed = ScoreCompleted::decode_body(&body).unwrap();
        assert_eq!(completed.room_master, 0);
        assert!(completed.scores.is_empty());
    }

    /// Exe FUN_00559a60 (file 0x159a60, EV_C `ev_23cfe671…`) reads eight
    /// place bytes; writer VA 0x5414a0 (EV_F `ev_85b5c26e…`) stores at
    /// slot +0x217d.
    #[test]
    fn game_rank_update_round_trips_leader_places() {
        // Named decoder #898: `docs/net-protocol.md` §4c 4040 —
        // handler file `0x159a60`, eight place reads from `0x159a82`,
        // slot writer `0x1414ad` at `+0x217d`.
        let ranks = GameRankUpdate {
            member_ranks: [1, 0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff],
        };
        assert_eq!(
            ranks.encode_body(),
            vec![0x01, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
        );
        let frame = decode_frame(&ranks.encode()).unwrap();
        assert_eq!(frame.id, 4040);
        assert_eq!(GameRankUpdate::decode_frame(&frame), Ok(ranks));
    }

    /// seam: strict 8-byte guard; exe FUN_00559a60 reads eight bytes
    /// (EV_C `ev_23cfe671…`).
    #[test]
    fn game_rank_update_rejects_short_body() {
        assert_eq!(
            GameRankUpdate::decode_body(&[0x01; 7]),
            Err(Error::TruncatedMessage { need: 8, have: 7 })
        );
    }

    /// seam: strict width policy; exe FUN_00559a60 reads eight bytes
    /// (EV_C `ev_23cfe671…`).
    #[test]
    fn game_rank_update_rejects_trailing_bytes() {
        assert_eq!(
            GameRankUpdate::decode_body(&[0x01; 9]),
            Err(Error::TrailingBytes(1))
        );
    }

    /// Exe 4014 builder branch param 0/1 (VA 0x4dd460 case 0xfae, EV_H
    /// `ev_2aa8fa32…`) and 4015 setter branch 0/1 (EV_B `ev_792c43be…`).
    #[test]
    fn stat_kind_names_both_channels() {
        assert_eq!(StatKind::from_u16(0), Ok(StatKind::Life));
        assert_eq!(StatKind::from_u16(1), Ok(StatKind::Jam));
        assert_eq!(StatKind::Life.as_u16(), 0);
        assert_eq!(StatKind::Jam.as_u16(), 1);
    }

    /// seam: strict enum guard; exe selector compares only 0/1 (EV_B
    /// `ev_792c43be…`).
    #[test]
    fn stat_kind_rejects_unknown_channel() {
        assert_eq!(
            StatKind::from_u16(0x0301),
            Err(Error::InvalidField {
                field: "stat kind",
                reason: "not 0 or 1"
            })
        );
    }

    /// OPEN DEVIATION: 4000 request shape is Memoryer/capture-derived;
    /// no exe 4000 builder read this pass (the 4001 handler shares the
    /// four-byte order, EV_A `ev_d2fdd795…`). Next step: locate the 4000
    /// send builder.
    #[test]
    fn set_room_music_encodes_id_difficulty_speed() {
        let select = SetRoomMusic {
            music_id: 757,
            difficulty: 2,
            speed: 1,
        };
        assert_eq!(select.encode_body(), vec![0xF5, 0x02, 0x02, 0x01]);
        let frame = decode_frame(&select.encode()).unwrap();
        assert_eq!(frame.id, 4000);
        assert_eq!(SetRoomMusic::decode_frame(&frame), Ok(select));
    }

    /// seam: strict four-byte guard over the 4000 shape (EV_A
    /// `ev_d2fdd795…` pins the 4001 four-byte order).
    #[test]
    fn set_room_music_rejects_speed_less_body() {
        assert_eq!(
            SetRoomMusic::decode_body(&[0xF5, 0x02, 0x02]),
            Err(Error::TruncatedMessage { need: 4, have: 3 })
        );
    }

    /// Opcode 4002 pairs with the 4003 handler (EV_B `ev_792c43be…`) and
    /// the send arm documented at files 0xbb600/0xbb64d (EV_ID
    /// `ev_ae7bfbe6…`).
    #[test]
    fn set_room_arena_command_is_4002() {
        assert_eq!(SetRoomArena::COMMAND, 4002);
    }

    /// Exe 4003 handler reads the same one-word i32 stage (EV_B
    /// `ev_792c43be…`); 4002 request shares the word layout.
    #[test]
    fn set_room_arena_encodes_stage_word() {
        let arena = SetRoomArena::new(7);
        assert_eq!(arena.encode_body(), vec![0x07, 0x00, 0x00, 0x00]);
        let frame = decode_frame(&arena.encode()).unwrap();
        assert_eq!(frame.id, 4002);
        assert_eq!(SetRoomArena::decode_frame(&frame), Ok(arena));
    }

    /// Exe 4003 handler stores the full i32 stage word including the high
    /// flag (EV_B `ev_792c43be…`).
    #[test]
    fn set_room_arena_round_trips_high_word_flag() {
        let arena = SetRoomArena::new(i32::MIN + 4);
        assert_eq!(arena.encode_body(), vec![0x04, 0x00, 0x00, 0x80]);
        let frame = decode_frame(&arena.encode()).unwrap();
        assert_eq!(SetRoomArena::decode_frame(&frame), Ok(arena));
    }

    /// seam: pure store helper mirroring the 4003 handler global store
    /// (EV_B `ev_792c43be…`).
    #[test]
    fn set_room_arena_applies_to_store() {
        let mut store = 0;
        SetRoomArena::new(5).apply_to_store(&mut store);
        assert_eq!(store, 5);
    }

    /// seam: strict 4-byte guard; exe reader anchor EV_B
    /// `ev_792c43be…`.
    #[test]
    fn set_room_arena_rejects_short_body() {
        assert_eq!(
            SetRoomArena::decode_body(&[0x07, 0x00, 0x00]),
            Err(Error::TruncatedMessage { need: 4, have: 3 })
        );
    }

    /// seam: strict width policy; exe reads 4 bytes and ignores leftovers
    /// (EV_B `ev_792c43be…`).
    #[test]
    fn set_room_arena_rejects_trailing_bytes() {
        let mut body = SetRoomArena::new(7).encode_body();
        body.push(0x00);
        assert_eq!(
            SetRoomArena::decode_body(&body),
            Err(Error::TrailingBytes(1))
        );
    }

    /// Handler FUN_0055f3c0 (file 0x15f3c0, EV_B `ev_792c43be…`) is the
    /// 4003 arena echo; dispatcher case file 0x158655.
    #[test]
    fn room_arena_echo_command_is_4003() {
        assert_eq!(RoomArenaEcho::COMMAND, 4003);
    }

    /// Exe FUN_0055f3c0 (file 0x15f3c0, EV_B `ev_792c43be…`) reads 4
    /// bytes into global 0x7789dc and forwards the word; no member slot.
    #[test]
    fn room_arena_echo_encodes_plain_stage() {
        // Named decoder #898: `docs/net-protocol.md` §4c 4002/4003 —
        // handler VA `0x55f3c0` (file `0x15f3c0`), size-4 read push
        // `0x15f3c3`, dispatch case `0x158655`; no member slot.
        let echo = RoomArenaEcho::new(7);
        assert_eq!(echo.encode_body(), vec![0x07, 0x00, 0x00, 0x00]);
        let frame = decode_frame(&echo.encode()).unwrap();
        assert_eq!(frame.id, 4003);
        assert_eq!(RoomArenaEcho::decode_frame(&frame), Ok(echo));
    }

    /// Exe FUN_0055f3c0 reads the full i32 word including high flag bits
    /// (EV_B `ev_792c43be…`).
    #[test]
    fn room_arena_echo_round_trips_high_word_flag() {
        let echo = RoomArenaEcho::new(i32::MIN + 4);
        assert_eq!(echo.encode_body(), vec![0x04, 0x00, 0x00, 0x80]);
        let frame = decode_frame(&echo.encode()).unwrap();
        assert_eq!(RoomArenaEcho::decode_frame(&frame), Ok(echo));
    }

    /// seam: both types use the same 4-byte i32 codec; exe 4003 read
    /// anchored at EV_B `ev_792c43be…`.
    #[test]
    fn room_arena_echo_shares_the_request_word() {
        for word in [1, 7, 36, i32::MIN + 4] {
            assert_eq!(
                RoomArenaEcho::new(word).encode_body(),
                SetRoomArena::new(word).encode_body()
            );
        }
    }

    /// Exe FUN_0055f3c0 stores into global 0x7789dc (EV_B
    /// `ev_792c43be…`); seam helper mirrors that store.
    #[test]
    fn room_arena_echo_applies_to_store() {
        let mut store = 0;
        RoomArenaEcho::new(9).apply_to_store(&mut store);
        assert_eq!(store, 9);
    }

    /// seam: strict 4-byte guard; exe FUN_0055f3c0 reads 4 bytes (EV_B
    /// `ev_792c43be…`).
    #[test]
    fn room_arena_echo_rejects_short_body() {
        assert_eq!(
            RoomArenaEcho::decode_body(&[0x07, 0x00, 0x00]),
            Err(Error::TruncatedMessage { need: 4, have: 3 })
        );
    }

    /// seam: strict width policy; exe handler reads 4 bytes and ignores
    /// leftovers (EV_B `ev_792c43be…`).
    #[test]
    fn room_arena_echo_rejects_trailing_bytes() {
        let mut body = RoomArenaEcho::new(7).encode_body();
        body.push(0x00);
        assert_eq!(
            RoomArenaEcho::decode_body(&body),
            Err(Error::TrailingBytes(1))
        );
    }

    /// seam: frame-id guard in the codec; handler 4003 anchor EV_B
    /// `ev_792c43be…`.
    #[test]
    fn room_arena_echo_rejects_foreign_frame() {
        let request_frame = decode_frame(&SetRoomArena::new(7).encode()).unwrap();
        assert_eq!(
            RoomArenaEcho::decode_frame(&request_frame),
            Err(Error::UnknownCommand(4002))
        );
        let echo_frame = decode_frame(&RoomArenaEcho::new(7).encode()).unwrap();
        assert_eq!(
            SetRoomArena::decode_frame(&echo_frame),
            Err(Error::UnknownCommand(4003))
        );
    }

    /// Exe builder cases 0xfb5 (4021) and 0xfc9 (4041) emit empty bodies
    /// (VA 0x4dd460, EV_H `ev_2aa8fa32…`); 4010/4030 are empty requests
    /// in the request census (EV_ID `ev_ae7bfbe6…`).
    #[test]
    fn empty_song_requests_encode_bare_frames() {
        assert_eq!(StartGame.encode(), vec![0x04, 0x00, 0xAA, 0x0F]);
        assert_eq!(ExitPlaying.encode(), vec![0x04, 0x00, 0xB5, 0x0F]);
        assert_eq!(GetMusicList.encode(), vec![0x04, 0x00, 0xBE, 0x0F]);
        assert_eq!(FinalizeRank.encode(), vec![0x04, 0x00, 0xC9, 0x0F]);
    }

    /// seam: empty-body codec guards; builder anchor EV_H
    /// `ev_2aa8fa32…`.
    #[test]
    fn empty_song_requests_reject_payload() {
        let frame = decode_frame(&StartGame.encode()).unwrap();
        assert_eq!(
            StartGame::decode_body(&[0x01]),
            Err(Error::TrailingBytes(1))
        );
        assert_eq!(
            ExitPlaying::decode_frame(&frame),
            Err(Error::UnknownCommand(4010))
        );
    }

    /// OPEN DEVIATION: 4012 body width is Memoryer-corroborated; no exe
    /// 4012 builder was read this pass (EV_ID `ev_ae7bfbe6…`). Next step:
    /// locate the 4012 send arm.
    #[test]
    fn confirm_music_loaded_round_trips() {
        let loaded = ConfirmMusicLoaded {
            power_skill_id: 0x0102_0304,
            speed: 5,
        };
        assert_eq!(loaded.encode_body(), vec![0x04, 0x03, 0x02, 0x01, 0x05]);
        let frame = decode_frame(&loaded.encode()).unwrap();
        assert_eq!(frame.id, 4012);
        assert_eq!(ConfirmMusicLoaded::decode_frame(&frame), Ok(loaded));
    }

    /// seam: strict 5-byte guard over the 4012 shape (EV_ID
    /// `ev_ae7bfbe6…`).
    #[test]
    fn confirm_music_loaded_rejects_short_body() {
        assert_eq!(
            ConfirmMusicLoaded::decode_body(&[0x01, 0x02]),
            Err(Error::TruncatedMessage { need: 5, have: 2 })
        );
    }

    fn jam_tick() -> UpdateGameStats {
        UpdateGameStats {
            kind: StatKind::Jam,
            value: 0x1234,
            sequence: 0x0102_0304,
            score: 0x0506_0708,
            long_note_score: 0x090A_0B0C,
        }
    }

    /// Exe 4014 builder case 0xfae (VA 0x4dd460, EV_H `ev_2aa8fa32…`)
    /// writes u16 kind, u16 value, then three 4-byte words.
    #[test]
    fn update_game_stats_encodes_documented_order() {
        assert_eq!(
            jam_tick().encode_body(),
            vec![
                0x01, 0x00, 0x34, 0x12, 0x04, 0x03, 0x02, 0x01, 0x08, 0x07, 0x06, 0x05, 0x0C, 0x0B,
                0x0A, 0x09,
            ]
        );
    }

    /// Exe 4014 builder case 0xfae (EV_H `ev_2aa8fa32…`) pins the
    /// 16-byte field order.
    #[test]
    fn update_game_stats_round_trips_through_frame() {
        let frame = decode_frame(&jam_tick().encode()).unwrap();
        assert_eq!(frame.id, 4014);
        assert_eq!(UpdateGameStats::decode_frame(&frame), Ok(jam_tick()));
    }

    /// seam: strict StatKind enum guard; exe 4014 builder branches kind
    /// 0/1 (EV_H `ev_2aa8fa32…`).
    #[test]
    fn update_game_stats_rejects_bad_channel() {
        let mut body = jam_tick().encode_body();
        body[0] = 0x09;
        assert_eq!(
            UpdateGameStats::decode_body(&body),
            Err(Error::InvalidField {
                field: "stat kind",
                reason: "not 0 or 1"
            })
        );
    }

    /// Exe FUN_0055fa20 (file 0x15fa20, EV_B `ev_792c43be…`) reads member
    /// u8, selector u16, u16 value for selector 0/1, then 8 rank bytes.
    #[test]
    fn game_stats_update_decodes_peer_bar() {
        let body = vec![
            0x02, 0x00, 0x00, 0xE8, 0x03, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08,
        ];
        let update = GameStatsUpdate::decode_body(&body).unwrap();
        assert_eq!(update.member_id, 2);
        assert_eq!(update.kind(), Some(StatKind::Life));
        assert_eq!(update.value, 1000);
        assert_eq!(update.ranks, [1, 2, 3, 4, 5, 6, 7, 8]);
        let frame = decode_frame(&update.encode()).unwrap();
        assert_eq!(frame.id, 4015);
        assert_eq!(GameStatsUpdate::decode_frame(&frame), Ok(update));
    }

    /// Exe FUN_0055fa20 (file 0x15fa20, EV_B `ev_792c43be…`) reads the
    /// 13-byte member/selector/value/ranks body; live solo/duo bodies
    /// match.
    #[test]
    fn game_stats_update_decodes_live_capture() {
        // Solo echo against local Memoryer (score 210, jam 3): the
        // leader plus empty places, `0xff`-padded.
        let solo = decode_frame(&[
            0x11, 0x00, 0xaf, 0x0f, 0x00, 0x01, 0x00, 0x03, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff,
        ])
        .unwrap();
        assert_eq!(solo.id, 4015);
        let update = GameStatsUpdate::decode_frame(&solo).unwrap();
        assert_eq!(update.member_id, 0);
        assert_eq!(update.kind(), Some(StatKind::Jam));
        assert_eq!(update.value, 3);
        assert_eq!(
            update.ranks,
            [0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
        );

        // Duo lead flip: A leads at 9000, then B's 9500 retakes it.
        let leading = decode_frame(&[
            0x11, 0x00, 0xaf, 0x0f, 0x00, 0x01, 0x00, 0x07, 0x00, 0x00, 0x01, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff,
        ])
        .unwrap();
        let flipped = decode_frame(&[
            0x11, 0x00, 0xaf, 0x0f, 0x01, 0x01, 0x00, 0x04, 0x00, 0x01, 0x00, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff,
        ])
        .unwrap();
        let before = GameStatsUpdate::decode_frame(&leading).unwrap();
        let after = GameStatsUpdate::decode_frame(&flipped).unwrap();
        assert_eq!(
            before.rank_packet(),
            [0, 1, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
        );
        assert_eq!(
            after.rank_packet(),
            [1, 0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
        );
        assert_eq!(after.stats_channel(), Some((1, StatKind::Jam, 4)));
    }

    // Exe handler FUN_0055fa20 (file 0x15fa20, EV_4015) reads the u16
    // value only for selector 0/1; any other selector is the 11-byte
    // RankExchange form, so a 13-byte unknown-selector body is invalid.
    /// Exe FUN_0055fa20 (fresh batch EV_QA `ev_d1cd9c25…`, QA pin
    /// `ev_47a06c90…`) checks member < 8 at 0x55fa42 before reading the
    /// value word or eight rank bytes; a 13-byte selector-0/1 frame with
    /// member 8 is invalid.
    #[test]
    fn game_stats_update_rejects_member_slot_at_bound() {
        let mut body = [0u8; 13];
        body[0] = 8;
        body[3] = 7;
        assert_eq!(
            GameStatsUpdate::decode_body(&body),
            Err(Error::InvalidField {
                field: "game stats member slot",
                reason: "not below 8",
            })
        );
        body[0] = 7;
        assert!(GameStatsUpdate::decode_body(&body).is_ok());
    }

    /// Exe FUN_0055fa20 (fresh batch EV_QA `ev_d1cd9c25…`, EV_B
    /// `ev_792c43be…`) reads the u16 value only for selector 0/1; any
    /// other selector reads eight rank bytes at offsets 3..11 and has
    /// the 11-byte RankExchange body.
    #[test]
    fn game_stats_update_rejects_unknown_selector_in_the_thirteen_byte_form() {
        let update = GameStatsUpdate {
            member_id: 1,
            kind_code: 9,
            value: 7,
            ranks: [0; 8],
        };
        assert_eq!(
            GameStatsUpdate::decode_body(&update.encode_body()),
            Err(Error::InvalidField {
                field: "stat kind",
                reason: "not 0 or 1"
            })
        );
        let exchange = RankExchange {
            member_id: 1,
            rank: 9,
            ranked_members: [0; 8],
        };
        assert_eq!(
            RankExchange::decode_body(&exchange.encode_body()),
            Ok(exchange)
        );
    }

    /// seam: strict 13-byte guard; exe FUN_0055fa20 reads member,
    /// selector, value (0/1), then 8 bytes (EV_B `ev_792c43be…`).
    #[test]
    fn game_stats_update_rejects_short_body() {
        assert_eq!(
            GameStatsUpdate::decode_body(&[0x01; 12]),
            Err(Error::TruncatedMessage { need: 13, have: 12 })
        );
    }

    /// Live chain: `main.rs::run_play` -> `assemble_online_session` ->
    /// `OnlineSession::paint` -> `apply_4015_frame` ->
    /// `RankExchange::decode_body`; exe FUN_0055fa20 (EV_B
    /// `ev_792c43be…`) reads member u8, selector u16, 8 rank bytes for
    /// non-0/1 selectors.
    #[test]
    fn rank_exchange_round_trips_the_pinned_handler_body() {
        // Live caller chain: main.rs::run_play -> assemble_online_session
        // -> OnlineSession::paint -> poll_wire_at -> poll_stats ->
        // drain_peer_echoes -> apply_4015_frame ->
        // RankExchange::decode_body (handler VA `0x55fa20`,
        // file `0x15fa20`, ev `f5391cd3…`).
        let body = [3u8, 2, 0, 2, 1, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff];
        let exchange = RankExchange::decode_body(&body).unwrap();
        assert_eq!(exchange.member_id, 3);
        assert_eq!(exchange.rank, 2);
        assert_eq!(
            exchange.ranked_members,
            [2, 1, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
        );
        assert_eq!(exchange.encode_body(), body);
        let frame = decode_frame(&exchange.encode()).unwrap();
        assert_eq!(frame.id, 4015);
        assert_eq!(RankExchange::decode_frame(&frame), Ok(exchange));
    }

    /// Seam: handler FUN_0055fa20 (EV_B `ev_792c43be…`) advances two more
    /// bytes through the Life/Jam setters for selectors 0/1 before the
    /// eight rank bytes.
    #[test]
    fn tier0_rank_exchange_rejects_a_handled_selector_without_its_value_word() {
        // Seam: RankExchange::decode_body. Handler `FUN_0055fa20`
        // (VA `0x55fa20`, file `0x15fa20`, ev `f5391cd3…`) advances the
        // packet cursor two bytes through the Life/Jam setters before
        // the eight rank bytes, so a selector of 0 or 1 cannot be an
        // 11-byte rank exchange.
        let mut body = [0xffu8; RANK_EXCHANGE_BODY_LEN];
        body[0] = 2;
        body[1] = 1;
        body[2] = 0;
        assert_eq!(
            RankExchange::decode_body(&body),
            Err(Error::InvalidField {
                field: "rank-exchange selector",
                reason: "handled selectors carry a value word and need 13 bytes",
            })
        );
    }

    /// Live chain: `main.rs::run_play` -> `assemble_online_session` ->
    /// `OnlineSession::paint` -> `apply_4015_frame` ->
    /// `RankExchange::decode_body`; exe FUN_0055fa20 skips member slots
    /// >= 8 (EV_B `ev_792c43be…`).
    #[test]
    fn rank_exchange_rejects_member_slot_outside_the_seat_table() {
        // Live caller chain: main.rs::run_play -> assemble_online_session
        // -> OnlineSession::paint -> poll_wire_at -> poll_stats ->
        // drain_peer_echoes -> apply_4015_frame ->
        // RankExchange::decode_body (member-seat guard).
        let mut body = [0u8; RANK_EXCHANGE_BODY_LEN];
        body[0] = 8;
        assert_eq!(
            RankExchange::decode_body(&body),
            Err(Error::InvalidField {
                field: "rank-exchange member slot",
                reason: "not below 8",
            })
        );
    }

    /// Live chain: `main.rs::run_play` -> `assemble_online_session` ->
    /// `OnlineSession::paint` -> `apply_4015_frame` ->
    /// `RankExchange::decode_body`; seam width guard over EV_B
    /// `ev_792c43be…`.
    #[test]
    fn rank_exchange_rejects_short_body() {
        // Live caller chain: main.rs::run_play -> assemble_online_session
        // -> OnlineSession::paint -> poll_wire_at -> poll_stats ->
        // drain_peer_echoes -> apply_4015_frame ->
        // RankExchange::decode_body (body-width guard).
        assert_eq!(
            RankExchange::decode_body(&[0u8; RANK_EXCHANGE_BODY_LEN - 1]),
            Err(Error::TruncatedMessage {
                need: RANK_EXCHANGE_BODY_LEN,
                have: RANK_EXCHANGE_BODY_LEN - 1,
            })
        );
    }

    /// Live chain: `main.rs::run_play` -> `assemble_online_session` ->
    /// `OnlineSession::paint` -> `apply_4015_frame` ->
    /// `RankExchange::decode_body`; exe handler ignores trailing bytes
    /// (EV_B `ev_792c43be…`).
    #[test]
    fn rank_exchange_rejects_trailing_bytes() {
        // Live caller chain: main.rs::run_play -> assemble_online_session
        // -> OnlineSession::paint -> poll_wire_at -> poll_stats ->
        // drain_peer_echoes -> apply_4015_frame ->
        // RankExchange::decode_body (body-width guard).
        let body = [0u8; RANK_EXCHANGE_BODY_LEN + 1];
        assert_eq!(
            RankExchange::decode_body(&body),
            Err(Error::TrailingBytes(1))
        );
    }

    /// Live chain: `main.rs::run_play` -> `assemble_online_session` ->
    /// `OnlineSession::paint` -> `apply_4015_frame` ->
    /// `RankExchange::decode_body`; exe FUN_0055fa20 reads no value word
    /// for a selector other than 0/1 (EV_B `ev_792c43be…`).
    #[test]
    fn rank_exchange_keeps_an_unhandled_rank_word_raw() {
        // Live caller chain: main.rs::run_play -> assemble_online_session
        // -> OnlineSession::paint -> poll_wire_at -> poll_stats ->
        // drain_peer_echoes -> apply_4015_frame ->
        // RankExchange::decode_body. The handler ignores ranks other
        // than 0/1, so the codec reports the raw word.
        let mut body = [0xffu8; RANK_EXCHANGE_BODY_LEN];
        body[0] = 0;
        body[1] = 2;
        body[2] = 0;
        assert_eq!(
            RankExchange::decode_body(&body).unwrap(),
            RankExchange {
                member_id: 0,
                rank: 2,
                ranked_members: [0xff; 8],
            }
        );
    }

    /// Exe 4014 builder branches kind 0/1 into two values and writes 16
    /// bytes (case 0xfae, EV_H `ev_2aa8fa32…`).
    #[test]
    fn stat_ticks_name_their_channel() {
        let life = UpdateGameStats::life_tick(1000, 7, 2210, 0);
        assert_eq!(life.kind, StatKind::Life);
        assert_eq!(life.value, 1000);
        assert_eq!(life.sequence, 7);
        let jam = UpdateGameStats::jam_tick(3, 1, 210, 0);
        assert_eq!(jam.kind, StatKind::Jam);
        let frame = decode_frame(&jam.encode()).unwrap();
        assert_eq!(frame.id, 4014);
        assert_eq!(UpdateGameStats::decode_frame(&frame), Ok(jam));
    }

    /// Exe FUN_0055fa20 selector 0/1 dispatches the value setter
    /// (EV_B `ev_792c43be…`, 13-byte shape).
    #[test]
    fn stats_channel_types_the_peer_mirror_write() {
        let update = GameStatsUpdate {
            member_id: 2,
            kind_code: StatKind::Jam.as_u16(),
            value: 42,
            ranks: [1, 2, 3, 4, 5, 6, 7, 8],
        };
        assert_eq!(update.stats_channel(), Some((2, StatKind::Jam, 42)));
        assert_eq!(update.rank_packet(), [1, 2, 3, 4, 5, 6, 7, 8]);
    }

    // Exe handler FUN_0055fa20 (file 0x15fa20, EV_4015) reads the value
    // only for selectors 0/1; an unknown selector triggers no setter.
    /// Exe FUN_0055fa20 reads no value word and calls no setter for a
    /// selector other than 0/1 (EV_B `ev_792c43be…`).
    #[test]
    fn stats_channel_stays_empty_on_unknown_kind() {
        let update = GameStatsUpdate {
            member_id: 1,
            kind_code: 9,
            value: 7,
            ranks: [0; 8],
        };
        assert_eq!(update.stats_channel(), None);
        assert_eq!(update.rank_packet(), [0; 8]);
    }

    fn final_tally() -> SubmitScore {
        SubmitScore {
            cool: 1,
            good: 2,
            bad: 3,
            miss: 4,
            max_combo: 5,
            jam: 6,
            max_jam: 7,
            score: 0x1122_3344,
            life: 100,
            speed: 3,
            long_note_score: 0x5566_7788,
        }
    }

    /// Exe 4016 builder case 0xfb0 (VA 0x4dd460, EV_H `ev_2aa8fa32…`)
    /// appends seven u16 tallies, u32 score, life byte, speed byte and
    /// i32 long-note score in this order.
    #[test]
    fn submit_score_encodes_documented_order() {
        assert_eq!(
            final_tally().encode_body(),
            vec![
                0x01, 0x00, 0x02, 0x00, 0x03, 0x00, 0x04, 0x00, 0x05, 0x00, 0x06, 0x00, 0x07, 0x00,
                0x44, 0x33, 0x22, 0x11, 0x64, 0x03, 0x88, 0x77, 0x66, 0x55,
            ]
        );
    }

    /// Exe 4016 builder case 0xfb0 (EV_H `ev_2aa8fa32…`) pins the 24-byte
    /// field order.
    #[test]
    fn submit_score_round_trips_through_frame() {
        let frame = decode_frame(&final_tally().encode()).unwrap();
        assert_eq!(frame.id, 4016);
        assert_eq!(SubmitScore::decode_frame(&frame), Ok(final_tally()));
    }

    /// seam: strict 24-byte guard; exe builder writes exactly 24 bytes
    /// (EV_H `ev_2aa8fa32…`).
    #[test]
    fn submit_score_rejects_trailing_bytes() {
        let mut body = final_tally().encode_body();
        body.push(0x00);
        assert_eq!(
            SubmitScore::decode_body(&body),
            Err(Error::TrailingBytes(1))
        );
    }

    // Exe pin: builder `FUN_004dd460` life read at file `0xddb83`
    // (`[ECX+0x2150]`), truncating `((word * 100) - 0.5) / 1000.0`.
    /// Exe 4016 builder (VA 0x4dd460, EV_H `ev_2aa8fa32…`) computes
    /// `((word*100)-0.5)/1000` with the x87 control word OR 0x0c00
    /// (round-toward-zero/truncate; bytes at 0x4ddbbd..0x4ddbe5, EV_LIFE
    /// `ev_2f8f7669…`, FISTP EV_FISTP `ev_121371c5…`).
    #[test]
    fn submit_life_byte_truncates_the_scaled_word() {
        assert_eq!(SubmitScore::life_wire_byte(0), 0);
        assert_eq!(SubmitScore::life_wire_byte(10), 0);
        assert_eq!(SubmitScore::life_wire_byte(11), 1);
        assert_eq!(SubmitScore::life_wire_byte(15), 1);
        assert_eq!(SubmitScore::life_wire_byte(999), 99);
        assert_eq!(SubmitScore::life_wire_byte(1000), 99);
    }

    /// OPEN DEVIATION: 4036 body is one member byte in Memoryer/docs; the
    /// exe 4036 send site was not read this pass (handler family EV_D
    /// `ev_dbceb0c0…`). Next step: locate the 4036 send arm.
    #[test]
    fn sync_member_music_state_round_trips() {
        let state = SyncMemberMusicState { member_id: 2 };
        assert_eq!(state.encode_body(), vec![0x02]);
        let frame = decode_frame(&state.encode()).unwrap();
        assert_eq!(frame.id, 4036);
        assert_eq!(SyncMemberMusicState::decode_frame(&frame), Ok(state));
    }

    /// Exe VA 0x4be690 computes the state byte for the room song (EV_H
    /// `ev_2aa8fa32…`, values 0/1/2); state 4 `Downloading` is not in
    /// this function and remains OPEN. Next step: find the writer of 4.
    #[test]
    fn update_music_state_carries_one_state_byte() {
        // §2: the 4025 body is the byte VA `0x4be690` computes —
        // `Ready 0` when the chart file is on disk, `NoMusic 1`
        // otherwise. One byte, nothing else.
        let ready = UpdateMusicState {
            state: MusicState::Ready,
        };
        assert_eq!(ready.encode_body(), vec![0x00]);
        let frame = decode_frame(&ready.encode()).unwrap();
        assert_eq!(frame.id, 4025);
        assert_eq!(UpdateMusicState::decode_frame(&frame), Ok(ready));
        let missing = UpdateMusicState {
            state: MusicState::NoMusic,
        };
        assert_eq!(missing.encode_body(), vec![0x01]);
        assert_eq!(
            UpdateMusicState::decode_body(&missing.encode_body()),
            Ok(missing)
        );
        // The whole enum a peer can send (§2's four states).
        for state in [
            MusicState::Ready,
            MusicState::NoMusic,
            MusicState::NoAccess,
            MusicState::Downloading,
        ] {
            assert_eq!(MusicState::from_code(state.code()), Ok(state));
        }
        // A fifth value would be a wire change, not a state we stage.
        assert!(MusicState::from_code(3).is_err());
        assert!(UpdateMusicState::decode_body(&[0x03]).is_err());
        assert!(UpdateMusicState::decode_body(&[]).is_err());
        assert!(UpdateMusicState::decode_body(&[0x00, 0x00]).is_err());
    }

    /// OPEN DEVIATION: exe VA 0x4be690 computes state from room/song table
    /// flags (EV_H `ev_2aa8fa32…`), not from a direct installed bool;
    /// mapping chart-on-disk to Ready/NoMusic is our helper. Next step:
    /// map the table 0x15c bit 8 to file presence.
    #[test]
    fn music_state_for_installed_follows_the_exe_two_way_answer() {
        // §2 VA `0x4be808`: chart bits set -> bit `0x8` picks
        // Ready/NoMusic; our install scan answers the bit directly.
        assert_eq!(MusicState::for_installed(true), MusicState::Ready);
        assert_eq!(MusicState::for_installed(false), MusicState::NoMusic);
    }

    /// Exe FUN_00559990 (file 0x159990, EV_D `ev_dbceb0c0…`) reads member
    /// byte then state byte.
    #[test]
    fn sync_member_music_state_event_reads_member_then_state() {
        // §2, handler VA `0x559990`: two one-byte reads, the first
        // matched against the local member id, the second stored into
        // the seat's `+0x217c` — so the wire order is member, state.
        let state = SyncMemberMusicStateEvent {
            member_id: 3,
            state: MusicState::NoMusic,
        };
        assert_eq!(state.encode_body(), vec![0x03, 0x01]);
        let frame = decode_frame(&state.encode()).unwrap();
        assert_eq!(frame.id, 4037);
        assert_eq!(SyncMemberMusicStateEvent::decode_frame(&frame), Ok(state));
        assert!(SyncMemberMusicStateEvent::decode_body(&[0x03]).is_err());
        assert!(SyncMemberMusicStateEvent::decode_body(&[0x03, 0x01, 0x00]).is_err());
        assert!(SyncMemberMusicStateEvent::decode_body(&[0x03, 0x09]).is_err());
    }

    /// Exe FUN_005598b0 (file 0x1598b0, EV_D `ev_dbceb0c0…`) reads a
    /// one-byte count then member/state pairs.
    #[test]
    fn acquire_music_counts_member_state_pairs() {
        // §2 (handler VA `0x5598f7`-area) reads a counted list whose
        // entries forward `(member, state)`; §4 says a START hands the
        // members their states through it.
        let event = AcquireMusic {
            members: vec![
                MemberMusicState {
                    member_id: 0,
                    state: MusicState::Downloading,
                },
                MemberMusicState {
                    member_id: 2,
                    state: MusicState::Ready,
                },
            ],
        };
        assert_eq!(event.encode_body(), vec![0x02, 0x00, 0x04, 0x02, 0x00]);
        let frame = decode_frame(&event.encode()).unwrap();
        assert_eq!(frame.id, 4035);
        assert_eq!(AcquireMusic::decode_frame(&frame), Ok(event));
        // An empty list is a count of zero, not an error.
        let empty = AcquireMusic { members: vec![] };
        assert_eq!(empty.encode_body(), vec![0x00]);
        assert_eq!(AcquireMusic::decode_body(&empty.encode_body()), Ok(empty));
        // Truncated pair and trailing bytes both reject.
        assert!(AcquireMusic::decode_body(&[0x02, 0x00, 0x04, 0x02]).is_err());
        assert!(AcquireMusic::decode_body(&[]).is_err());
        assert!(AcquireMusic::decode_body(&[0x01, 0x00, 0x04, 0x00]).is_err());
    }

    /// OPEN DEVIATION: acquire ping is an empty request from gate
    /// verdict -2 at send site file 0xb23d2, not re-read this pass
    /// (EV_ID `ev_ae7bfbe6…`). Next evidence step: decompile the 0xb23d2
    /// send arm and pin the empty body.
    #[test]
    fn acquire_music_request_carries_no_body() {
        // §4: the master's acquire ping is an empty request (gate
        // verdict -2, send site file `0xb23d2`).
        assert_eq!(
            AcquireMusicRequest::COMMAND,
            Request::AcquireMusicRequest as u16
        );
        assert!(AcquireMusicRequest.encode_body().is_empty());
        assert_eq!(
            <AcquireMusicRequest as WireMessage>::decode_body(&[]),
            Ok(AcquireMusicRequest)
        );
        let frame = decode_frame(&AcquireMusicRequest.encode()).unwrap();
        assert_eq!(frame.id, 4034);
        assert!(<AcquireMusicRequest as WireMessage>::decode_body(&[0x00]).is_err());
    }

    /// Exe FUN_0055f2d0 (file 0x15f2d0, EV_B `ev_792c43be…`) reads u16 id,
    /// u8 difficulty, u8 speed.
    #[test]
    fn waiting_music_changed_reads_id_then_difficulty_then_speed() {
        // §2: handler VA `0x55f2d0` reads a `u16` id, a difficulty
        // byte and a speed byte, and stores the id in the staged room
        // song — the same order `SetRoomMusic` sends.
        let event = WaitingMusicChanged {
            music_id: 757,
            difficulty: 2,
            speed: 5,
            tail: vec![],
        };
        assert_eq!(event.encode_body(), vec![0xF5, 0x02, 0x02, 0x05]);
        let frame = decode_frame(&event.encode()).unwrap();
        assert_eq!(frame.id, 4001);
        assert_eq!(WaitingMusicChanged::decode_frame(&frame), Ok(event));
        assert!(WaitingMusicChanged::decode_body(&[0xF5, 0x02, 0x02]).is_err());
        let wide = WaitingMusicChanged::decode_body(&[0xF5, 0x02, 0x02, 0x05, 0x00]).unwrap();
        assert_eq!(wide.tail, vec![0]);
    }

    /// Exe FUN_00559a10 (file 0x159a10, EV_D `ev_dbceb0c0…`) reads
    /// percentage byte then member byte.
    #[test]
    fn download_progress_changed_reads_percentage_then_member() {
        // §2, handler VA `0x559a10` forwards `(percentage, member)`.
        let event = DownloadProgressChanged {
            percentage: 42,
            member_id: 5,
        };
        assert_eq!(event.encode_body(), vec![42, 5]);
        let frame = decode_frame(&event.encode()).unwrap();
        assert_eq!(frame.id, 4039);
        assert_eq!(DownloadProgressChanged::decode_frame(&frame), Ok(event));
        assert!(DownloadProgressChanged::decode_body(&[42]).is_err());
        assert!(DownloadProgressChanged::decode_body(&[42, 5, 0]).is_err());
    }

    /// OPEN DEVIATION: 5012 is a u16 music id in Memoryer/docs; the exe
    /// send site is OPEN. Next evidence step: locate the promote-leg send
    /// (EV_ID `ev_ae7bfbe6…`).
    #[test]
    fn sync_music_download_carries_the_song_id() {
        // `docs/net-protocol.md` §4c / §4: one `u16` music id
        // announces a finished transfer (exe send site OPEN, §5.3).
        let announce = SyncMusicDownload { music_id: 757 };
        assert_eq!(announce.encode_body(), vec![0xF5, 0x02]);
        let frame = decode_frame(&announce.encode()).unwrap();
        assert_eq!(frame.id, 5012);
        assert_eq!(SyncMusicDownload::decode_frame(&frame), Ok(announce));
        assert!(SyncMusicDownload::decode_body(&[0xF5]).is_err());
        assert!(SyncMusicDownload::decode_body(&[0xF5, 0x02, 0x00]).is_err());
    }

    /// Exe FUN_005593b0 (file 0x1593b0, EV_D `ev_dbceb0c0…`) reads u16
    /// count, four u16 per row, then one flag byte.
    #[test]
    fn music_list_answer_round_trips() {
        let answer = MusicListAnswer {
            entries: vec![
                MusicListEntry {
                    id: 757,
                    notes_ex: 100,
                    notes_nx: 200,
                    notes_hx: 300,
                },
                MusicListEntry {
                    id: 758,
                    notes_ex: 0,
                    notes_nx: 0,
                    notes_hx: 0,
                },
            ],
            free_music: true,
        };
        let frame = decode_frame(&answer.encode()).unwrap();
        assert_eq!(frame.id, 4031);
        assert_eq!(MusicListAnswer::decode_frame(&frame), Ok(answer));
    }

    /// Exe FUN_005593b0 reads count u16, 8-byte rows, then flag byte
    /// (EV_D `ev_dbceb0c0…`).
    #[test]
    fn music_list_answer_reads_count_then_flag() {
        let body = vec![
            0x01, 0x00, 0xF5, 0x02, 0x64, 0x00, 0xC8, 0x00, 0x2C, 0x01, 0x01,
        ];
        let answer = MusicListAnswer::decode_body(&body).unwrap();
        assert_eq!(answer.entries.len(), 1);
        assert_eq!(answer.entries[0].id, 757);
        assert_eq!(answer.entries[0].notes_hx, 300);
        assert!(answer.free_music);
    }

    // Exe handler FUN_005593b0 (file 0x1593b0, EV_4031) reads a ushort
    // count and compares the loop index unsigned; 0xFFFF asks for 65535
    // rows and the body is therefore truncated, never an InvalidField.
    /// Exe FUN_005593b0 loop compares ushort count unsigned (file
    /// 0x1593b0, EV_D `ev_dbceb0c0…`); 0xFFFF asks for 65535 rows, so the
    /// body is truncated rather than rejected as negative.
    #[test]
    fn music_list_answer_reads_the_count_as_unsigned_u16() {
        assert_eq!(
            MusicListAnswer::decode_body(&[0xFF, 0xFF]),
            Err(Error::TruncatedMessage {
                need: 2 + usize::from(u16::MAX) * 8 + 1,
                have: 2,
            })
        );
    }

    /// seam: strict row-width plan; exe reader has no bounds check
    /// (EV_D `ev_dbceb0c0…`).
    #[test]
    fn music_list_answer_rejects_truncated_row() {
        assert_eq!(
            MusicListAnswer::decode_body(&[0x01, 0x00, 0xF5]),
            Err(Error::TruncatedMessage { need: 11, have: 3 })
        );
    }

    /// OPEN DEVIATION: 4038 body order progress/member is docs-derived;
    /// exe 4038 send site not read this pass (EV_ID `ev_ae7bfbe6…`).
    /// Next step: locate the 4038 send arm.
    #[test]
    fn set_download_progress_encodes_progress_first() {
        let progress = SetDownloadProgress {
            progress: 75,
            member_id: 3,
        };
        assert_eq!(progress.encode_body(), vec![75, 3]);
        let frame = decode_frame(&progress.encode()).unwrap();
        assert_eq!(frame.id, 4038);
        assert_eq!(SetDownloadProgress::decode_frame(&frame), Ok(progress));
    }

    /// OPEN DEVIATION: 4004 is a one-byte team in the client model; the
    /// exe builder width (byte vs dword) is OPEN in the type doc
    /// (EV_ID `ev_ae7bfbe6…`). Next step: builder-switch dossier for 0xfa4.
    #[test]
    fn set_room_team_round_trips_team_byte() {
        let team = SetRoomTeam { team: 3 };
        assert_eq!(team.encode_body(), vec![0x03]);
        let frame = decode_frame(&team.encode()).unwrap();
        assert_eq!(frame.id, 4004);
        assert_eq!(SetRoomTeam::decode_frame(&frame), Ok(team));
    }

    /// OPEN DEVIATION: strict team<8 guard over the untraced 4004 width
    /// (EV_ID `ev_ae7bfbe6…`). Next step: 0xfa4 builder dossier.
    #[test]
    fn set_room_team_rejects_wide_team() {
        assert_eq!(
            SetRoomTeam::decode_body(&[0x08]),
            Err(Error::InvalidField {
                field: "room team",
                reason: "not below 8",
            })
        );
    }

    /// Exe FUN_0055f470 (file 0x15f470, EV_B `ev_792c43be…`) reads one
    /// slot byte then i32 member key.
    #[test]
    fn room_team_changed_round_trips_slot_and_key() {
        // Named decoder #898: handler file `0x15f470` (repeated in the
        // `RoomTeamChanged` type doc), slot/key reads then UI forward
        // `0x478d50`; the doc list in §4e pins this anchor.
        let changed = RoomTeamChanged {
            slot: 2,
            member_key: -7,
        };
        assert_eq!(changed.encode_body(), vec![0x02, 0xF9, 0xFF, 0xFF, 0xFF]);
        let frame = decode_frame(&changed.encode()).unwrap();
        assert_eq!(frame.id, 4007);
        assert_eq!(RoomTeamChanged::decode_frame(&frame), Ok(changed));
    }

    /// Exe FUN_0055f470 forwards only slots below 8 (EV_B
    /// `ev_792c43be…`); codec rejects wider slots.
    #[test]
    fn room_team_changed_rejects_wide_slot() {
        let mut body = Vec::from([0x08]);
        body.extend_from_slice(&0i32.to_le_bytes());
        assert_eq!(
            RoomTeamChanged::decode_body(&body),
            Err(Error::InvalidField {
                field: "team slot",
                reason: "not below 8",
            })
        );
    }

    /// OPEN DEVIATION: 4008 empty-body send sites (five `push 0; push
    /// 0xfa8` sites) are documented but not re-read this pass (EV_ID
    /// `ev_ae7bfbe6…`). Next step: decompile one send site (file 0xacebe).
    #[test]
    fn ready_sends_an_empty_body() {
        assert!(Ready.encode_body().is_empty());
        assert_eq!(Ready.encode(), vec![0x04, 0x00, 0xA8, 0x0F]);
        let frame = decode_frame(&Ready.encode()).unwrap();
        assert_eq!(frame.id, 4008);
        assert_eq!(Ready::decode_frame(&frame), Ok(Ready));
    }

    /// seam: empty-body codec guard; 4008 send anchor OPEN (EV_ID
    /// `ev_ae7bfbe6…`).
    #[test]
    fn ready_rejects_payload() {
        assert_eq!(Ready::decode_body(&[0x01]), Err(Error::TrailingBytes(1)));
    }

    /// Exe FUN_0055f5b0 (file 0x15f5b0, EV_B `ev_792c43be…`) reads member
    /// byte then calls helper FUN_00540d70 which reads the ready byte
    /// into slot +0x32 (EV_F `ev_85b5c26e…`).
    #[test]
    fn member_ready_state_changed_encodes_member_then_flag() {
        // Named decoder #898: handler file `0x15f5b0`, seat store
        // `0x140d77`, START gate `0xb5560` (repeated in the type doc
        // and the §4e list); two one-byte reads.
        let ready = MemberReadyStateChanged {
            member_id: 1,
            ready: true,
        };
        assert_eq!(ready.encode_body(), vec![0x01, 0x01]);
        let frame = decode_frame(&ready.encode()).unwrap();
        assert_eq!(frame.id, 4009);
        assert_eq!(frame.id, Event::UserReadyStateChanged as u16);
        assert_eq!(MemberReadyStateChanged::decode_frame(&frame), Ok(ready));
    }

    /// Exe FUN_0055f5b0 + FUN_00540d70 read member then one ready byte
    /// (EV_B `ev_792c43be…`, EV_F `ev_85b5c26e…`); zero clears.
    #[test]
    fn member_ready_state_changed_decodes_cleared_flag() {
        let cleared = MemberReadyStateChanged::decode_body(&[0x02, 0x00]).unwrap();
        assert_eq!(cleared.member_id, 2);
        assert!(!cleared.ready);
    }

    /// seam: strict two-byte guard; exe reads member then ready byte
    /// (EV_B `ev_792c43be…`).
    #[test]
    fn member_ready_state_changed_rejects_short_body() {
        assert_eq!(
            MemberReadyStateChanged::decode_body(&[0x01]),
            Err(Error::TruncatedMessage { need: 2, have: 1 })
        );
    }

    /// seam: strict width policy; exe reads two bytes and ignores tail
    /// (EV_B `ev_792c43be…`).
    #[test]
    fn member_ready_state_changed_rejects_trailing_bytes() {
        assert_eq!(
            MemberReadyStateChanged::decode_body(&[0x01, 0x01, 0x00]),
            Err(Error::TrailingBytes(1))
        );
    }

    /// Exe FUN_0055f5b0 forwards only member slots below 8 (EV_B
    /// `ev_792c43be…`); codec rejects wider members.
    #[test]
    fn member_ready_state_changed_rejects_wide_member() {
        assert_eq!(
            MemberReadyStateChanged::decode_body(&[0x08, 0x01]),
            Err(Error::InvalidField {
                field: "ready member",
                reason: "not below 8"
            })
        );
    }

    /// seam: strict 0/1 bool policy; exe FUN_00540d70 stores the raw byte
    /// and the START gate tests nonzero (EV_F `ev_85b5c26e…`).
    #[test]
    fn member_ready_state_changed_rejects_bad_flag() {
        assert_eq!(
            MemberReadyStateChanged::decode_body(&[0x01, 0x02]),
            Err(Error::InvalidField {
                field: "ready flag",
                reason: "not 0 or 1"
            })
        );
    }
}
