//! Phase-1 message layouts (Memoryer field orders).
//!
//! Fixed-size bodies only for now: `Authorize` (1000) carries
//! strings whose encoding is not yet exe-verified, so it stays
//! out until the string codec is pinned down.

use std::net::{Ipv4Addr, SocketAddrV4};

use super::command::Request;
use super::error::Error;
use super::frame::{encode_frame, Frame};
use super::reader::Reader;
use super::rows::rows_reject_negative_exact;
use super::strings::{decode_null_terminated, encode_null_terminated, MAX_STRING_LEN};

/// Room-list and room-row codecs live in the split `rooms/list.rs`.
/// The module is compiled here until the `rooms/` split is wired, so its
/// codec guards run with the rest of the net suite (lane room-wire).
#[path = "rooms/list.rs"]
pub mod room_wire;
pub use room_wire::{
    RoomDescriptorChanged, RoomParameterChanged, RoomSkillChanged, RoomStateChanged,
    RoomUserCountChanged, RoomUserList, RoomUserListEntry,
};

/// Encode/decode contract for one command's body.
pub trait WireMessage: Sized {
    /// Command id this body travels under.
    const COMMAND: u16;
    /// Body bytes after the 4-byte header.
    fn encode_body(&self) -> Vec<u8>;
    /// Parse exactly the body bytes (no header).
    ///
    /// # Errors
    ///
    /// Whatever the command layout reports for malformed bodies.
    fn decode_body(body: &[u8]) -> Result<Self, Error>;

    /// Full frame bytes ready to send.
    fn encode(&self) -> Vec<u8> {
        encode_frame(Self::COMMAND, &self.encode_body())
    }

    /// Parse a received frame, checking its command first.
    ///
    /// # Errors
    ///
    /// `Error::UnknownCommand` on a foreign id, plus body errors.
    fn decode_frame(frame: &Frame) -> Result<Self, Error> {
        if frame.id != Self::COMMAND {
            return Err(Error::UnknownCommand(frame.id));
        }
        let message = Self::decode_body(&frame.payload)?;
        Ok(message)
    }
}

/// Empty body shared by id-only requests.
pub(crate) fn decode_empty(body: &[u8]) -> Result<(), Error> {
    if body.is_empty() {
        Ok(())
    } else {
        Err(Error::TrailingBytes(body.len()))
    }
}

/// Marker for empty-body messages; each unit struct below names
/// the command it travels under.
pub trait EmptyMessage {
    /// Command id this empty body travels under.
    const COMMAND: u16;
}

/// Encode an empty body under the type's command.
pub(crate) fn encode_empty<T: EmptyMessage>() -> Vec<u8> {
    encode_frame(T::COMMAND, &[])
}

/// Decode an empty body, rejecting any payload bytes.
pub(crate) fn decode_empty_frame<T: EmptyMessage>(frame: &Frame) -> Result<(), Error> {
    if frame.id != T::COMMAND {
        return Err(Error::UnknownCommand(frame.id));
    }
    decode_empty(&frame.payload)
}

macro_rules! empty_message {
    ($name:ident, $command:expr) => {
        #[doc = concat!("Empty-body message, command `", stringify!($command), "`")]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name;

        impl EmptyMessage for $name {
            const COMMAND: u16 = $command;
        }

        impl $name {
            /// Full frame bytes ready to send.
            #[must_use]
            pub fn encode(&self) -> Vec<u8> {
                encode_empty::<Self>()
            }

            /// Parse a received frame, checking command and emptiness.
            ///
            /// # Errors
            ///
            /// `Error::UnknownCommand` on a foreign id,
            /// `Error::TrailingBytes` on any payload.
            pub fn decode_frame(frame: &Frame) -> Result<Self, Error> {
                decode_empty_frame::<Self>(frame)?;
                Ok(Self)
            }
        }
    };
}

empty_message!(GetChannelList, 1002);
empty_message!(SessionKeysRequest, 1007);
empty_message!(Terminate, 65520);
empty_message!(LegacyPing, 6000);
empty_message!(Ping, 6001);
// Session alerts: Memoryer defines 51/52 as empty classes and has no
// message class at all for 50 (bare opcode, never sent by its server
// code); the exe handler for all three is still open, so empty bodies
// are Memoryer corroboration, not exe-verified behavior.
empty_message!(SubscriptionAlert, 50);
empty_message!(ForceReauthorize, 51);
empty_message!(MultiSessionError, 52);
// `GetCharacterInfo` 2000 takes no parameters (its Memoryer handler
// reads nothing but the session), so the request is an empty body.
empty_message!(GetCharacterInfo, 2000);
empty_message!(GetChannelInfo, 2002);
empty_message!(GetUserList, 2010);

/// Client's installed catalog ids (`SendMusicList` 2024, #341).
///
/// Memoryer `MusicListRequest` carries an `i32` count then one `u16`
/// per id; the exe sets the high nibble `0xf000` as the "New" label
/// (`Source/Memoryer/Memoryer/Controllers/MainRoomController.cs:144-167`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendMusicList {
    /// Installed catalog ids, high nibble already flagged.
    pub music_ids: Vec<u16>,
}

impl WireMessage for SendMusicList {
    const COMMAND: u16 = Request::SendMusicList as u16;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(4 + self.music_ids.len() * 2);
        body.extend_from_slice(
            &i32::try_from(self.music_ids.len())
                .unwrap_or(i32::MAX)
                .to_le_bytes(),
        );
        for id in &self.music_ids {
            body.extend_from_slice(&id.to_le_bytes());
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let mut reader = Reader::new(body);
        let count = reader.read_count("music ids", true)?;
        let mut music_ids = Vec::with_capacity(count);
        for _ in 0..count {
            music_ids.push(reader.read_u16()?);
        }
        reader.finish()?;
        Ok(Self { music_ids })
    }
}

/// Client identifier every 7.55 client sends (Memoryer `AuthRequest.Id`,
/// byte-identical to the in-exe constant at file `0x2472c8`).
pub const MEMORYER_CLIENT_ID: &str = "726PNA-B1YW-28ZG9M-I5SC-Q0OPM6";

/// Gender as the wire carries it: a null-terminated string (Memoryer
/// `AuthGenderCodec` is decode-only and reads `"m"`/`"1"`, `"f"`/`"0"`,
/// else `Any`). A tapped 1000 from the exe sends the launch blob's
/// gender word verbatim (`"1"` for the male tester account, 2026-11-18),
/// so both spellings decode and we send the numeric one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Gender {
    /// `"0"` on the wire.
    Female,
    /// `"1"` on the wire.
    Male,
    /// Empty string on the wire (decodes back to `Any`).
    #[default]
    Any,
}

impl Gender {
    /// Wire spelling we send.
    #[must_use]
    pub fn as_code(self) -> &'static str {
        match self {
            Self::Female => "0",
            Self::Male => "1",
            Self::Any => "",
        }
    }

    /// Byte form (`Encore.Metadata.Gender`: Female 0, Male 1, Any 2).
    #[must_use]
    pub fn as_byte(self) -> u8 {
        match self {
            Self::Female => 0,
            Self::Male => 1,
            Self::Any => 2,
        }
    }

    /// Interpret a gender byte. `None` means out of range.
    #[must_use]
    pub fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Female),
            1 => Some(Self::Male),
            2 => Some(Self::Any),
            _ => None,
        }
    }

    /// Wire spelling Memoryer accepts (case-insensitive).
    #[must_use]
    pub fn from_code(code: &str) -> Self {
        if code.eq_ignore_ascii_case("m") || code == "1" {
            Self::Male
        } else if code.eq_ignore_ascii_case("f") || code == "0" {
            Self::Female
        } else {
            Self::Any
        }
    }
}

/// One IPv4 endpoint as Memoryer frames it: 4 address bytes then the
/// port as little-endian u16 (6 bytes total — same as the exe's two
/// inline 6-byte blocks at the `Authorize` builder).
fn encode_endpoint(endpoint: SocketAddrV4, body: &mut Vec<u8>) {
    body.extend_from_slice(&endpoint.ip().octets());
    body.extend_from_slice(&endpoint.port().to_le_bytes());
}

/// Split 6 endpoint bytes off the front of `body`.
fn decode_endpoint(body: &[u8]) -> Result<(SocketAddrV4, &[u8]), Error> {
    if body.len() < 6 {
        return Err(Error::TruncatedMessage {
            need: 6,
            have: body.len(),
        });
    }
    let ip = Ipv4Addr::new(body[0], body[1], body[2], body[3]);
    let port = u16::from_le_bytes([body[4], body[5]]);
    Ok((SocketAddrV4::new(ip, port), &body[6..]))
}

/// `Authorize` 1000 request in Memoryer's field order: marker, relay
/// keys, public + local endpoints, user id, token, gender, marker,
/// client id. This is the order our client sends to Memoryer; the
/// exe's builder emits the same shape (its second runtime string now
/// reads as the gender string), with byte-level proof still open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizeRequest {
    /// Relay session key 1.
    pub relay_key1: i32,
    /// Relay session key 2.
    pub relay_key2: i32,
    /// Client's public address.
    pub public_endpoint: SocketAddrV4,
    /// Client's LAN address.
    pub local_endpoint: SocketAddrV4,
    /// Account id.
    pub user_id: i32,
    /// Username.
    pub token: String,
    /// Account gender.
    pub gender: Gender,
    /// Client id; defaults to [`MEMORYER_CLIENT_ID`].
    pub client_id: String,
}

impl AuthorizeRequest {
    /// Request with the standard client id filled in.
    #[must_use]
    pub fn new(
        relay_key1: i32,
        relay_key2: i32,
        public_endpoint: SocketAddrV4,
        local_endpoint: SocketAddrV4,
        user_id: i32,
        token: String,
        gender: Gender,
    ) -> Self {
        Self {
            relay_key1,
            relay_key2,
            public_endpoint,
            local_endpoint,
            user_id,
            token,
            gender,
            client_id: MEMORYER_CLIENT_ID.to_owned(),
        }
    }
}

impl WireMessage for AuthorizeRequest {
    const COMMAND: u16 = 1000;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::new();
        body.push(1);
        body.extend_from_slice(&self.relay_key1.to_le_bytes());
        body.extend_from_slice(&self.relay_key2.to_le_bytes());
        encode_endpoint(self.public_endpoint, &mut body);
        encode_endpoint(self.local_endpoint, &mut body);
        body.extend_from_slice(&self.user_id.to_le_bytes());
        body.extend_from_slice(&encode_null_terminated(&self.token, MAX_STRING_LEN));
        body.extend_from_slice(&encode_null_terminated(
            self.gender.as_code(),
            MAX_STRING_LEN,
        ));
        body.push(1);
        body.extend_from_slice(&encode_null_terminated(&self.client_id, MAX_STRING_LEN));
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < 25 {
            return Err(Error::TruncatedMessage {
                need: 25,
                have: body.len(),
            });
        }
        let rest = &body[1..];
        let relay_key1 = i32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]]);
        let relay_key2 = i32::from_le_bytes([rest[4], rest[5], rest[6], rest[7]]);
        let (public_endpoint, tail) = decode_endpoint(&rest[8..])?;
        let (local_endpoint, tail) = decode_endpoint(tail)?;
        let user_id = i32::from_le_bytes([tail[0], tail[1], tail[2], tail[3]]);
        let (token, token_used) = decode_null_terminated(&tail[4..], MAX_STRING_LEN)?;
        let after_token = &tail[4 + token_used..];
        let (gender_code, gender_used) = decode_null_terminated(after_token, MAX_STRING_LEN)?;
        let after_gender = &after_token[gender_used..];
        if after_gender.len() < 2 {
            return Err(Error::TruncatedMessage {
                need: 2,
                have: after_gender.len(),
            });
        }
        let (client_id, client_used) = decode_null_terminated(&after_gender[1..], MAX_STRING_LEN)?;
        let rest = &after_gender[1 + client_used..];
        if !rest.is_empty() {
            return Err(Error::TrailingBytes(rest.len()));
        }
        Ok(Self {
            relay_key1,
            relay_key2,
            public_endpoint,
            local_endpoint,
            user_id,
            token,
            gender: Gender::from_code(&gender_code),
            client_id,
        })
    }
}

/// `ChannelLogin` 1004: two little-endian shorts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelLogin {
    /// Gateway from the channel list (`short`).
    pub gateway_id: i16,
    /// Channel from the channel list (`short`).
    pub channel_id: i16,
}

impl WireMessage for ChannelLogin {
    const COMMAND: u16 = 1004;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(4);
        body.extend_from_slice(&self.gateway_id.to_le_bytes());
        body.extend_from_slice(&self.channel_id.to_le_bytes());
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < 4 {
            return Err(Error::TruncatedMessage {
                need: 4,
                have: body.len(),
            });
        }
        if body.len() > 4 {
            return Err(Error::TrailingBytes(body.len() - 4));
        }
        Ok(Self {
            gateway_id: i16::from_le_bytes([body[0], body[1]]),
            channel_id: i16::from_le_bytes([body[2], body[3]]),
        })
    }
}

/// `ChannelLogin` result codes (Memoryer `ChannelLoginResult`, `uint`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ChannelLoginResult {
    /// Channel entered.
    Success = 0,
    /// Channel needs a premium subscription.
    PremiumNotAuthorized = 1,
    /// Channel info lookup failed.
    ChannelInfoUnavailable = 6,
    /// Channel is closed or full.
    ChannelUnavailable = 7,
}

impl ChannelLoginResult {
    /// Interpret a raw result code. `None` means a code the 7.55
    /// server never sends (kept extensible, never guessed).
    #[must_use]
    pub fn from_code(code: u32) -> Option<Self> {
        match code {
            0 => Some(Self::Success),
            1 => Some(Self::PremiumNotAuthorized),
            6 => Some(Self::ChannelInfoUnavailable),
            7 => Some(Self::ChannelUnavailable),
            _ => None,
        }
    }
}

/// `ChannelLogin` 1005 response: `u32` result plus an optional
/// trailing `i32` restricted flag (Memoryer `bool? Restricted` —
/// Encore skips trailing-nullable members when the stream is
/// exhausted, so a 4-byte body means "no restriction info").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelLoginResponse {
    /// Raw result code; see [`ChannelLoginResult::from_code`].
    pub result_code: u32,
    /// Account restriction flag; `None` when the server sent none.
    pub restricted: Option<bool>,
}

/// Body length without the optional flag.
const CHANNEL_LOGIN_RESPONSE_MIN_LEN: usize = 4;
/// Body length with the optional flag.
const CHANNEL_LOGIN_RESPONSE_MAX_LEN: usize = 8;

impl WireMessage for ChannelLoginResponse {
    const COMMAND: u16 = 1005;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(CHANNEL_LOGIN_RESPONSE_MAX_LEN);
        body.extend_from_slice(&self.result_code.to_le_bytes());
        if let Some(restricted) = self.restricted {
            body.extend_from_slice(&i32::from(restricted).to_le_bytes());
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < CHANNEL_LOGIN_RESPONSE_MIN_LEN {
            return Err(Error::TruncatedMessage {
                need: CHANNEL_LOGIN_RESPONSE_MIN_LEN,
                have: body.len(),
            });
        }
        if body.len() != CHANNEL_LOGIN_RESPONSE_MIN_LEN
            && body.len() != CHANNEL_LOGIN_RESPONSE_MAX_LEN
        {
            return Err(Error::TrailingBytes(
                body.len() - CHANNEL_LOGIN_RESPONSE_MIN_LEN,
            ));
        }
        // Exe handler FUN_0055a110 (file 0x15a110, EV_HDR) reads the second
        // word for results 0 and 1 only; a value other than 1 is stored as 0
        // rather than rejected. The codec therefore clamps to bool.
        let restricted = if body.len() == CHANNEL_LOGIN_RESPONSE_MAX_LEN {
            Some(i32::from_le_bytes([body[4], body[5], body[6], body[7]]) == 1)
        } else {
            None
        };
        Ok(Self {
            result_code: u32::from_le_bytes([body[0], body[1], body[2], body[3]]),
            restricted,
        })
    }
}

/// `ChannelLogout` 2022 response: one `i32` result word (`0` on
/// success). The exe reads only that word; trailing bytes are kept
/// untouched so a future optional field cannot reject a legal frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelLogoutResponse {
    /// Raw result code: zero means the channel leave succeeded.
    pub result_code: i32,
    /// Bytes after the result, kept opaque.
    pub tail: Vec<u8>,
}

/// Width of the result word read by the 2022 handler.
const CHANNEL_LOGOUT_RESULT_LEN: usize = 4;

impl WireMessage for ChannelLogoutResponse {
    const COMMAND: u16 = 2022;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(CHANNEL_LOGOUT_RESULT_LEN + self.tail.len());
        body.extend_from_slice(&self.result_code.to_le_bytes());
        body.extend_from_slice(&self.tail);
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < CHANNEL_LOGOUT_RESULT_LEN {
            return Err(Error::TruncatedMessage {
                need: CHANNEL_LOGOUT_RESULT_LEN,
                have: body.len(),
            });
        }
        Ok(Self {
            result_code: i32::from_le_bytes([body[0], body[1], body[2], body[3]]),
            tail: body[CHANNEL_LOGOUT_RESULT_LEN..].to_vec(),
        })
    }
}

/// `Authorize` result codes (Memoryer `AuthResult`, `uint`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum AuthResult {
    /// Login accepted.
    Success = 0,
    /// Bad credentials.
    InvalidLogin = 0xFFFF_FFFF,
    /// Account already online.
    AlreadyConnected = 0xFFFF_FFFE,
    /// Region mismatch.
    RegionError = 0xFFFF_FFFD,
    /// PC-room authorization missing.
    UnauthorizedPc = 0xFFFF_FFFC,
    /// Account banned.
    Banned = 0xFFFF_FFFB,
    /// Play time exhausted.
    TimeExceeded = 0xFFFF_FFFA,
    /// Server database failure.
    DatabaseError = 0xFFFF_FF9B,
}

impl AuthResult {
    /// Interpret a raw result code. `None` means a code the 7.55
    /// server never sends (kept extensible, never guessed).
    #[must_use]
    pub fn from_code(code: u32) -> Option<Self> {
        match code {
            0 => Some(Self::Success),
            0xFFFF_FFFF => Some(Self::InvalidLogin),
            0xFFFF_FFFE => Some(Self::AlreadyConnected),
            0xFFFF_FFFD => Some(Self::RegionError),
            0xFFFF_FFFC => Some(Self::UnauthorizedPc),
            0xFFFF_FFFB => Some(Self::Banned),
            0xFFFF_FFFA => Some(Self::TimeExceeded),
            0xFFFF_FF9B => Some(Self::DatabaseError),
            _ => None,
        }
    }
}

/// `Authorize` 1001 response: `u32` result plus the pass-info tail
/// kept opaque (Memoryer `PassesInfo?` — nested submessages with
/// formatted durations; full decode deferred until the login flow
/// needs subscription display. Encore skips trailing-nullable
/// members when the stream is exhausted, so a 4-byte body is a
/// complete result-only response).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthResponse {
    /// Raw result code; see [`AuthResult::from_code`].
    pub result_code: u32,
    /// Bytes after the result (pass-info when present); untouched.
    pub tail: Vec<u8>,
}

/// Body length of a result-only [`AuthResponse`].
const AUTH_RESPONSE_MIN_LEN: usize = 4;

impl WireMessage for AuthResponse {
    const COMMAND: u16 = 1001;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(AUTH_RESPONSE_MIN_LEN + self.tail.len());
        body.extend_from_slice(&self.result_code.to_le_bytes());
        body.extend_from_slice(&self.tail);
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < AUTH_RESPONSE_MIN_LEN {
            return Err(Error::TruncatedMessage {
                need: AUTH_RESPONSE_MIN_LEN,
                have: body.len(),
            });
        }
        Ok(Self {
            result_code: u32::from_le_bytes([body[0], body[1], body[2], body[3]]),
            tail: body[AUTH_RESPONSE_MIN_LEN..].to_vec(),
        })
    }
}

/// Fixed 51-byte `SessionKeys` 1008 body: seed, prefix, 32 random
/// bytes, 16 random bytes (Memoryer `SessionKeysResponse`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionKeys {
    /// Seed for key generation (not the key itself).
    pub seed: i16,
    /// First byte of the primary XOR table (always 0).
    pub prefix: u8,
    /// 32-byte primary XOR key.
    pub primary_key: [u8; 32],
    /// 16-byte secondary XOR key.
    pub secondary_key: [u8; 16],
}

/// Body length of [`SessionKeys`]: 2 + 1 + 32 + 16.
const SESSION_KEYS_BODY_LEN: usize = 51;

impl WireMessage for SessionKeys {
    const COMMAND: u16 = 1008;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(SESSION_KEYS_BODY_LEN);
        body.extend_from_slice(&self.seed.to_le_bytes());
        body.push(self.prefix);
        body.extend_from_slice(&self.primary_key);
        body.extend_from_slice(&self.secondary_key);
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < SESSION_KEYS_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: SESSION_KEYS_BODY_LEN,
                have: body.len(),
            });
        }
        if body.len() > SESSION_KEYS_BODY_LEN {
            return Err(Error::TrailingBytes(body.len() - SESSION_KEYS_BODY_LEN));
        }
        let mut primary_key = [0u8; 32];
        primary_key.copy_from_slice(&body[3..35]);
        let mut secondary_key = [0u8; 16];
        secondary_key.copy_from_slice(&body[35..51]);
        Ok(Self {
            seed: i16::from_le_bytes([body[0], body[1]]),
            prefix: body[2],
            primary_key,
            secondary_key,
        })
    }
}

/// One row of the `GetChannelList` 1003 response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelState {
    /// Gateway id (`ushort`).
    pub gateway_id: u16,
    /// Channel id (`ushort`).
    pub channel_id: u16,
    /// Slot capacity (`int`).
    pub capacity: i32,
    /// Current population (`int`).
    pub population: i32,
    /// Listed as joinable (`bool` byte).
    pub active: bool,
}

/// Serialized size of one [`ChannelState`] row: 2+2+4+4+1.
const CHANNEL_ROW_LEN: usize = 13;

/// `GetChannelList` 1003 response: `i32` count + rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelList {
    /// Channels in list order.
    pub channels: Vec<ChannelState>,
}

impl WireMessage for ChannelList {
    const COMMAND: u16 = 1003;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(4 + self.channels.len() * CHANNEL_ROW_LEN);
        body.extend_from_slice(&(self.channels.len() as i32).to_le_bytes());
        for channel in &self.channels {
            body.extend_from_slice(&channel.gateway_id.to_le_bytes());
            body.extend_from_slice(&channel.channel_id.to_le_bytes());
            body.extend_from_slice(&channel.capacity.to_le_bytes());
            body.extend_from_slice(&channel.population.to_le_bytes());
            body.push(u8::from(channel.active));
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let channels = rows_reject_negative_exact(
            body,
            4,
            0,
            4,
            CHANNEL_ROW_LEN,
            0,
            "channel count",
            "negative",
            "row bytes overflow address space",
            |row| {
                // Exe join path FUN_00475260 (file 0x75260, EV_JOIN) tests the
                // staged active byte for zero only: any nonzero byte admits the
                // channel, including 2..255.
                let active = row[12] != 0;
                Ok(ChannelState {
                    gateway_id: u16::from_le_bytes([row[0], row[1]]),
                    channel_id: u16::from_le_bytes([row[2], row[3]]),
                    capacity: i32::from_le_bytes([row[4], row[5], row[6], row[7]]),
                    population: i32::from_le_bytes([row[8], row[9], row[10], row[11]]),
                    active,
                })
            },
        )?;
        Ok(Self { channels })
    }
}

/// Key mode: 3/5/7-key play (one byte on the wire).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum KeyMode {
    ThreeKeys = 0,
    FiveKeys = 1,
    SevenKeys = 2,
}

impl KeyMode {
    /// Numeric wire value.
    #[must_use]
    pub fn as_u8(self) -> u8 {
        self as u8
    }

    /// Parse a wire byte; unknown values are an error.
    ///
    /// # Errors
    ///
    /// `Error::InvalidField` outside 0–2.
    pub fn from_u8(value: u8) -> Result<Self, Error> {
        match value {
            0 => Ok(Self::ThreeKeys),
            1 => Ok(Self::FiveKeys),
            2 => Ok(Self::SevenKeys),
            _ => Err(Error::InvalidField {
                field: "key mode",
                reason: "not 0, 1, or 2",
            }),
        }
    }
}

/// Game mode: normal play or Live PvP (one byte on the wire).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum GameMode {
    Normal = 0,
    Live = 1,
}

impl GameMode {
    /// Numeric wire value.
    #[must_use]
    pub fn as_u8(self) -> u8 {
        self as u8
    }

    /// Parse a wire byte; unknown values are an error.
    ///
    /// # Errors
    ///
    /// `Error::InvalidField` outside 0–1.
    pub fn from_u8(value: u8) -> Result<Self, Error> {
        match value {
            0 => Ok(Self::Normal),
            1 => Ok(Self::Live),
            _ => Err(Error::InvalidField {
                field: "game mode",
                reason: "not 0 or 1",
            }),
        }
    }
}

/// One `0`/`1` byte as bool.
pub(crate) fn read_flag<'body>(
    body: &'body [u8],
    field: &'static str,
) -> Result<(bool, &'body [u8]), Error> {
    let (&first, rest) = body
        .split_first()
        .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?;
    match first {
        0 => Ok((false, rest)),
        1 => Ok((true, rest)),
        _ => Err(Error::InvalidField {
            field,
            reason: "not 0 or 1",
        }),
    }
}

/// `bool` as little-endian `i16` (`MessageFieldCodec<short>`).
fn encode_short_flag(value: bool, body: &mut Vec<u8>) {
    body.extend_from_slice(&i16::from(value).to_le_bytes());
}

/// Parse an `i16` `0`/`1` as bool.
fn decode_short_flag<'body>(
    body: &'body [u8],
    field: &'static str,
) -> Result<(bool, &'body [u8]), Error> {
    if body.len() < 2 {
        return Err(Error::TruncatedMessage {
            need: 2,
            have: body.len(),
        });
    }
    match i16::from_le_bytes([body[0], body[1]]) {
        0 => Ok((false, &body[2..])),
        1 => Ok((true, &body[2..])),
        _ => Err(Error::InvalidField {
            field,
            reason: "not 0 or 1",
        }),
    }
}

/// Room title cap, bytes including terminator (Memoryer
/// `maxLength: 22`).
pub const ROOM_TITLE_CAP: usize = 22;
/// Room password cap, bytes including terminator (Memoryer
/// `maxLength: 12`).
pub const ROOM_PASSWORD_CAP: usize = 12;

/// `CreateRoom` 2004: title, modes, lock, level band, premium flag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateRoom {
    /// Room title (max 22 bytes).
    pub title: String,
    /// 3/5/7 keys.
    pub key_mode: KeyMode,
    /// Normal or Live.
    pub game_mode: GameMode,
    /// Whether `password` applies.
    pub has_password: bool,
    /// Room password (max 12 bytes).
    pub password: String,
    /// Minimum level limit.
    pub min_level: u8,
    /// Maximum level limit.
    pub max_level: u8,
    /// Premium-only room.
    pub premium: bool,
}

impl WireMessage for CreateRoom {
    const COMMAND: u16 = 2004;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::new();
        body.extend_from_slice(&encode_null_terminated(&self.title, ROOM_TITLE_CAP));
        body.push(self.key_mode.as_u8());
        body.push(self.game_mode.as_u8());
        body.push(u8::from(self.has_password));
        // Exe CREATE arm FUN_00436360 (file 0x436360, EV_CREATE) writes '1'
        // into the password buffer when the lock flag is zero; the wire
        // password string is the one-byte placeholder "1".
        let password = if self.has_password {
            self.password.as_str()
        } else {
            "1"
        };
        body.extend_from_slice(&encode_null_terminated(password, ROOM_PASSWORD_CAP));
        body.push(self.min_level);
        body.push(self.max_level);
        encode_short_flag(self.premium, &mut body);
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let (title, used) = decode_null_terminated(body, ROOM_TITLE_CAP)?;
        let mut tail = &body[used..];
        let (&key_mode, rest) = tail
            .split_first()
            .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?;
        let key_mode = KeyMode::from_u8(key_mode)?;
        tail = rest;
        let (&game_mode, rest) = tail
            .split_first()
            .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?;
        let game_mode = GameMode::from_u8(game_mode)?;
        tail = rest;
        let (has_password, rest) = read_flag(tail, "has password")?;
        let (password, used) = decode_null_terminated(rest, ROOM_PASSWORD_CAP)?;
        tail = &rest[used..];
        let (&min_level, rest) = tail
            .split_first()
            .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?;
        let (&max_level, rest) = rest
            .split_first()
            .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?;
        let (premium, rest) = decode_short_flag(rest, "premium")?;
        if !rest.is_empty() {
            return Err(Error::TrailingBytes(rest.len()));
        }
        Ok(Self {
            title,
            key_mode,
            game_mode,
            has_password,
            password,
            min_level,
            max_level,
            premium,
        })
    }
}

/// `SetRoomParams` 3000: the create sheet's change mode rewrites the
/// room the local player already holds instead of creating one.
///
/// The body shares the first seven fields of
/// [`CreateRoom`] and swaps the 2-byte premium word for the 4-byte
/// room-info word the client keeps at global `0x7789d8`: the low 28
/// bits are the chosen song id, bits 28..31 come from the 3001 answer.
/// The arm builds it in the sheet's dispatch `FUN_00436360` (VA
/// `0x436360`, file `0x36360`, case `0x24200002` when the sheet mode
/// word `+0x238` is `8`) and queues it with timeout `0` (batch
/// `ev_2ae2d0e97c2a3aabb619938bc817bd5bf8aca83dd6261f2dac8a020be45aa457`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetRoomParams {
    /// Room title (max 22 bytes), taken from the sheet's title edit.
    pub title: String,
    /// 3/5/7 keys (the sheet's key byte `+0x20d`).
    pub key_mode: KeyMode,
    /// Normal or Live (the sheet's mode byte `+0x20e`).
    pub game_mode: GameMode,
    /// The sheet's password flag byte `+0x205`; the change arm sends the
    /// password text as it stands, so an unlocked room carries no `1`
    /// placeholder here (unlike the 2004 arm).
    pub has_password: bool,
    /// Room password text (max 12 bytes) from the buffer `+0x1c5`.
    pub password: String,
    /// Minimum level limit (the sheet byte `+0x212`).
    pub min_level: u8,
    /// Maximum level limit (the sheet byte `+0x213`).
    pub max_level: u8,
    /// The client's room-info word (`0x7789d8`), whole dword.
    pub room_info: u32,
}

impl WireMessage for SetRoomParams {
    const COMMAND: u16 = 3000;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::new();
        body.extend_from_slice(&encode_null_terminated(&self.title, ROOM_TITLE_CAP));
        body.push(self.key_mode.as_u8());
        body.push(self.game_mode.as_u8());
        body.push(u8::from(self.has_password));
        body.extend_from_slice(&encode_null_terminated(&self.password, ROOM_PASSWORD_CAP));
        body.push(self.min_level);
        body.push(self.max_level);
        body.extend_from_slice(&self.room_info.to_le_bytes());
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let (title, used) = decode_null_terminated(body, ROOM_TITLE_CAP)?;
        let mut tail = &body[used..];
        let (&key_mode, rest) = tail
            .split_first()
            .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?;
        let key_mode = KeyMode::from_u8(key_mode)?;
        tail = rest;
        let (&game_mode, rest) = tail
            .split_first()
            .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?;
        let game_mode = GameMode::from_u8(game_mode)?;
        tail = rest;
        let (has_password, rest) = read_flag(tail, "has password")?;
        let (password, used) = decode_null_terminated(rest, ROOM_PASSWORD_CAP)?;
        tail = &rest[used..];
        let (&min_level, rest) = tail
            .split_first()
            .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?;
        let (&max_level, rest) = rest
            .split_first()
            .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?;
        if rest.len() < 4 {
            return Err(Error::TruncatedMessage {
                need: 4,
                have: rest.len(),
            });
        }
        let room_info = u32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]]);
        if rest.len() > 4 {
            return Err(Error::TrailingBytes(rest.len() - 4));
        }
        Ok(Self {
            title,
            key_mode,
            game_mode,
            has_password,
            password,
            min_level,
            max_level,
            room_info,
        })
    }
}

/// `CreateRoom` result: success or channel full.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum CreateResult {
    Success = 0,
    ChannelFull = 1,
}

impl CreateResult {
    /// Numeric wire value.
    #[must_use]
    pub fn as_i32(self) -> i32 {
        self as i32
    }

    /// Parse a wire word; unknown values are an error.
    ///
    /// # Errors
    ///
    /// `Error::InvalidField` outside the known codes.
    pub fn from_i32(value: i32) -> Result<Self, Error> {
        match value {
            0 => Ok(Self::Success),
            1 => Ok(Self::ChannelFull),
            _ => Err(Error::InvalidField {
                field: "create result",
                reason: "not 0 or 1",
            }),
        }
    }
}

/// Created-room snapshot inside `CreateRoomResponse` 2006 (Memoryer
/// nests it as `RoomInfo`; renamed here since rooms share one namespace).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedRoom {
    /// Room number.
    pub number: i32,
    /// Premium-only room.
    pub premium: bool,
    /// Room password (may be empty).
    pub password: String,
    /// Whether `password` applies.
    pub has_password: bool,
    /// Minimum level limit.
    pub min_level: u8,
    /// Maximum level limit.
    pub max_level: u8,
}

impl CreatedRoom {
    /// Parse from the front of `body`, returning the value and rest.
    fn decode_prefix(body: &[u8]) -> Result<(Self, &[u8]), Error> {
        if body.len() < 4 {
            return Err(Error::TruncatedMessage {
                need: 4,
                have: body.len(),
            });
        }
        let number = i32::from_le_bytes([body[0], body[1], body[2], body[3]]);
        let (premium, tail) = decode_short_flag(&body[4..], "premium")?;
        let (password, used) = decode_null_terminated(tail, MAX_STRING_LEN)?;
        let tail = &tail[used..];
        let (has_password, tail) = read_flag(tail, "has password")?;
        let (&min_level, tail) = tail
            .split_first()
            .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?;
        let (&max_level, tail) = tail
            .split_first()
            .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?;
        Ok((
            Self {
                number,
                premium,
                password,
                has_password,
                min_level,
                max_level,
            },
            tail,
        ))
    }

    /// Full body for sending (tests and future use).
    fn encode_inner(&self, body: &mut Vec<u8>) {
        body.extend_from_slice(&self.number.to_le_bytes());
        encode_short_flag(self.premium, body);
        body.extend_from_slice(&encode_null_terminated(&self.password, MAX_STRING_LEN));
        body.push(u8::from(self.has_password));
        body.push(self.min_level);
        body.push(self.max_level);
    }
}

/// `CreateRoom` 2006 response: result plus the room slot when
/// creation succeeded (present iff bytes follow the result).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateRoomResponse {
    /// Success or channel-full.
    pub result: CreateResult,
    /// Slot snapshot; `None` when the body ends after `result`.
    pub info: Option<CreatedRoom>,
}

impl WireMessage for CreateRoomResponse {
    const COMMAND: u16 = 2006;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(4);
        body.extend_from_slice(&self.result.as_i32().to_le_bytes());
        if let Some(info) = &self.info {
            info.encode_inner(&mut body);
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
        let result =
            CreateResult::from_i32(i32::from_le_bytes([body[0], body[1], body[2], body[3]]))?;
        let tail = &body[4..];
        let info = if tail.is_empty() {
            None
        } else {
            let (info, rest) = CreatedRoom::decode_prefix(tail)?;
            if !rest.is_empty() {
                return Err(Error::TrailingBytes(rest.len()));
            }
            Some(info)
        };
        Ok(Self { result, info })
    }
}

/// `RoomCreated` 2005 broadcast: the new room's full descriptor
/// (docs/net-protocol.md §4b; 2007 is `RoomRemoved`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomCreated {
    /// Room number.
    pub number: i32,
    /// Room title.
    pub title: String,
    /// 3/5/7 keys.
    pub key_mode: KeyMode,
    /// Normal or Live.
    pub game_mode: GameMode,
    /// Whether a password is set.
    pub has_password: bool,
    /// Minimum level limit.
    pub min_level: u8,
    /// Maximum level limit.
    pub max_level: u8,
    /// Premium-only room.
    pub premium: bool,
    /// Room type tag.
    pub room_type: u8,
}

impl WireMessage for RoomCreated {
    const COMMAND: u16 = 2005;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(4);
        body.extend_from_slice(&self.number.to_le_bytes());
        body.extend_from_slice(&encode_null_terminated(&self.title, MAX_STRING_LEN));
        body.push(self.key_mode.as_u8());
        body.push(self.game_mode.as_u8());
        body.push(u8::from(self.has_password));
        body.push(self.min_level);
        body.push(self.max_level);
        encode_short_flag(self.premium, &mut body);
        body.push(self.room_type);
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < 4 {
            return Err(Error::TruncatedMessage {
                need: 4,
                have: body.len(),
            });
        }
        let number = i32::from_le_bytes([body[0], body[1], body[2], body[3]]);
        let (title, used) = decode_null_terminated(&body[4..], MAX_STRING_LEN)?;
        let mut tail = &body[4 + used..];
        let (&key_mode, rest) = tail
            .split_first()
            .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?;
        let key_mode = KeyMode::from_u8(key_mode)?;
        tail = rest;
        let (&game_mode, rest) = tail
            .split_first()
            .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?;
        let game_mode = GameMode::from_u8(game_mode)?;
        tail = rest;
        let (has_password, rest) = read_flag(tail, "has password")?;
        tail = rest;
        let (&min_level, rest) = tail
            .split_first()
            .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?;
        let (&max_level, rest) = rest
            .split_first()
            .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?;
        let (premium, rest) = decode_short_flag(rest, "premium")?;
        let (&room_type, rest) = rest
            .split_first()
            .ok_or(Error::TruncatedMessage { need: 1, have: 0 })?;
        if !rest.is_empty() {
            return Err(Error::TrailingBytes(rest.len()));
        }
        Ok(Self {
            number,
            title,
            key_mode,
            game_mode,
            has_password,
            min_level,
            max_level,
            premium,
            room_type,
        })
    }
}

/// `RoomRemoved` 2007 broadcast: the disbanded room's number.
///
/// Memoryer `Messages/Events/MainRoom/RoomRemovedEventData.cs` carries
/// one `i32 Number`. The server sends it to the whole channel after
/// `Room.Remove` finds no member slots left
/// (`~/scratch/p380-wire-probe.log`, opcode 0x07D7, 4-byte body
/// `00000000`; #380).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoomRemoved {
    /// Room number that no longer exists.
    pub number: i32,
}

impl WireMessage for RoomRemoved {
    const COMMAND: u16 = 2007;

    fn encode_body(&self) -> Vec<u8> {
        self.number.to_le_bytes().to_vec()
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < 4 {
            return Err(Error::TruncatedMessage {
                need: 4,
                have: body.len(),
            });
        }
        if body.len() > 4 {
            return Err(Error::TrailingBytes(body.len() - 4));
        }
        Ok(Self {
            number: i32::from_le_bytes([body[0], body[1], body[2], body[3]]),
        })
    }
}

/// Waiting wire bodies pinned at 7.55 VA `0x55b6d0` (opcode 2035).
/// The result word gates the one-byte level cap: a non-zero result
/// carries no cap byte. `docs/pins/net-b.md`, REA ev 2a4a.9653…
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FreeMusicStatusAnswer {
    /// Zero means the cap byte follows; any other code omits it.
    pub result: i32,
    /// Byte staged as the Waiting auto-pick level ceiling.
    pub level_cap: Option<u8>,
}

impl WireMessage for FreeMusicStatusAnswer {
    const COMMAND: u16 = 2035;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = self.result.to_le_bytes().to_vec();
        if let Some(cap) = self.level_cap {
            body.push(cap);
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let mut reader = Reader::new(body);
        let result = reader.read_i32()?;
        let level_cap = if result == 0 {
            Some(reader.read_u8()?)
        } else {
            None
        };
        reader.finish()?;
        Ok(Self { result, level_cap })
    }
}

/// ExitWaiting answer 3006: one `i32` result word at `+0`. Handler
/// `FUN_0055d700` (file `0x15d700`, REA
/// `ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`)
/// copies four bytes through the packet reader and clears Waiting state
/// only on zero. It reads no later field, so the tail is opaque.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExitWaitingAnswer {
    /// Zero is the success code in the handler.
    pub result: i32,
    /// Opaque trailing bytes carried through unchanged.
    pub tail: Vec<u8>,
}

/// Width of the result word in [`ExitWaitingAnswer`]: four bytes.
const EXIT_WAITING_RESULT_BODY_LEN: usize = 4;

impl WireMessage for ExitWaitingAnswer {
    const COMMAND: u16 = 3006;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(EXIT_WAITING_RESULT_BODY_LEN + self.tail.len());
        body.extend_from_slice(&self.result.to_le_bytes());
        body.extend_from_slice(&self.tail);
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < EXIT_WAITING_RESULT_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: EXIT_WAITING_RESULT_BODY_LEN,
                have: body.len(),
            });
        }
        let result = i32::from_le_bytes([body[0], body[1], body[2], body[3]]);
        let tail = body[EXIT_WAITING_RESULT_BODY_LEN..].to_vec();
        Ok(Self { result, tail })
    }
}
/// StartGame answer 4011: zero enters state 10; 1..4 and a state
/// mismatch refuse (VA `0x55f630`).
///
/// Exe `FUN_0055f630` reads the i32 result word first (file `0x15f630`);
/// the result-0 arm calls `FUN_00541440`, which reads a second 4-byte
/// word into slot `+0x2178` (VA `0x541440`, fresh batch
/// `ev_d1cd9c25…`). Success bodies are therefore 8 bytes; refusal
/// results 1..4 read no second word and are 4 bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartGameAnswer {
    /// Zero enters state 10; 1..4 and a state mismatch refuse.
    pub result: i32,
}

impl WireMessage for StartGameAnswer {
    const COMMAND: u16 = 4011;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = self.result.to_le_bytes().to_vec();
        if self.result == 0 {
            body.extend_from_slice(&0u32.to_le_bytes());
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
        let expected = if result == 0 { 8 } else { 4 };
        if body.len() < expected {
            return Err(Error::TruncatedMessage {
                need: expected,
                have: body.len(),
            });
        }
        if body.len() > expected {
            return Err(Error::TrailingBytes(body.len() - expected));
        }
        Ok(Self { result })
    }
}

/// ExitPlayingAnswer 4022: the server's answer to a client `ExitPlaying`
/// 4021. The handler at `0x560160` reads the first byte as the leaving
/// seat; only the local seat's answer installs Waiting (state id 5).
/// The remaining twelve bytes carry no exe-evidenced field in the
/// captured 13-byte body, so they stay opaque (OPEN: capture a live tap
/// and RE the handler's reads beyond the seat byte to name them).
#[derive(Debug, Clone, PartialEq, Eq)]
/// Two captured frames carry 12 trailing bytes; the exe handler at
/// `0x560160` reads only the seat byte, and the tail's meaning is OPEN
/// (next evidence step: a capture where the tail varies).
pub struct ExitPlayingAnswer {
    /// Leaving seat index, 0..8.
    pub member_id: u8,
    /// Opaque trailing bytes, carried through unchanged. No width is
    /// required: only the seat byte is evidenced.
    pub tail: Vec<u8>,
}

impl WireMessage for ExitPlayingAnswer {
    const COMMAND: u16 = 4022;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(1 + self.tail.len());
        body.push(self.member_id);
        body.extend_from_slice(&self.tail);
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.is_empty() {
            return Err(Error::TruncatedMessage { need: 1, have: 0 });
        }
        let member_id = body[0];
        if member_id >= 8 {
            return Err(Error::InvalidField {
                field: "member_id",
                reason: "seat index is not below eight",
            });
        }
        Ok(Self {
            member_id,
            tail: body[1..].to_vec(),
        })
    }
}

/// Room-closed event 3010: no body field. Handler `FUN_0055e2f0` (file
/// `0x15e2f0`, REA
/// `ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`)
/// reads globals before choosing a caption; it never calls the packet
/// reader. The caption choice is local, not a wire byte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomClosedNotice {
    /// Opaque trailing bytes carried through unchanged.
    pub tail: Vec<u8>,
}

impl WireMessage for RoomClosedNotice {
    const COMMAND: u16 = 3010;

    fn encode_body(&self) -> Vec<u8> {
        self.tail.clone()
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        Ok(Self {
            tail: body.to_vec(),
        })
    }
}

/// Room-disappeared event 3014: no body field. Handler `FUN_0055f210`
/// (file `0x15f210`, REA
/// `ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`)
/// clears the Waiting seats and posts one fixed caption without reading
/// the packet. Any bytes after the opcode are opaque.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomDisappearedNotice {
    /// Opaque trailing bytes carried through unchanged.
    pub tail: Vec<u8>,
}

impl WireMessage for RoomDisappearedNotice {
    const COMMAND: u16 = 3014;

    fn encode_body(&self) -> Vec<u8> {
        self.tail.clone()
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        Ok(Self {
            tail: body.to_vec(),
        })
    }
}

/// SetRoomMusicEcho 4005: one `u8` seat index at `+0`. Handler
/// `FUN_0055f3f0` (file `0x15f3f0`, REA
/// `ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`)
/// copies one byte, guards it below eight, composes it with the local
/// seat for the per-seat music setter, and forwards it to the UI. Any
/// later bytes are opaque.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetRoomMusicEcho {
    /// Seat index, 0..8.
    pub member_id: u8,
    /// Opaque trailing bytes carried through unchanged.
    pub tail: Vec<u8>,
}

/// Width of the seat field in [`SetRoomMusicEcho`]: one byte.
const SET_ROOM_MUSIC_ECHO_BODY_LEN: usize = 1;

impl WireMessage for SetRoomMusicEcho {
    const COMMAND: u16 = 4005;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = Vec::with_capacity(SET_ROOM_MUSIC_ECHO_BODY_LEN + self.tail.len());
        body.push(self.member_id);
        body.extend_from_slice(&self.tail);
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < SET_ROOM_MUSIC_ECHO_BODY_LEN {
            return Err(Error::TruncatedMessage {
                need: SET_ROOM_MUSIC_ECHO_BODY_LEN,
                have: body.len(),
            });
        }
        let member_id = body[0];
        if member_id >= 8 {
            return Err(Error::InvalidField {
                field: "member_id",
                reason: "seat index is not below eight",
            });
        }
        Ok(Self {
            member_id,
            tail: body[SET_ROOM_MUSIC_ECHO_BODY_LEN..].to_vec(),
        })
    }
}

/// MemberStateChanged 4026: one seat plus the two state bytes the
/// handler writes through `0x541670` (`+0x2130`, playing) and `0x541480`
/// (`+0x217c`, music). The body is `[member][playing][music]`
/// (`docs/pins/net-b.md`, 4026 addendum).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemberStateChanged {
    /// Seat index, 0..8.
    pub member_id: u8,
    /// Playing-state byte stored at the member record `+0x2130`.
    pub playing_state: u8,
    /// Music-state byte stored at the member record `+0x217c`.
    pub music_state: u8,
}

impl WireMessage for MemberStateChanged {
    const COMMAND: u16 = 4026;

    fn encode_body(&self) -> Vec<u8> {
        vec![self.member_id, self.playing_state, self.music_state]
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let mut reader = Reader::new(body);
        let member_id = reader.read_u8()?;
        let playing_state = reader.read_u8()?;
        let music_state = reader.read_u8()?;
        reader.finish()?;
        if member_id >= 8 {
            return Err(Error::InvalidField {
                field: "member_id",
                reason: "seat index is not below eight",
            });
        }
        Ok(Self {
            member_id,
            playing_state,
            music_state,
        })
    }
}

/// One word of the 5027 peer music list: the low twelve bits name the
/// song, the high four are split out by reader `0x540db0`
/// (`docs/pins/net-c1.md`, 5027 pin). The high nibble's meaning stays
/// OPEN; both halves are preserved here without interpretation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemberMusicListEntry {
    /// Song id in the word's low twelve bits.
    pub music_id: u16,
    /// Word's high four bits.
    pub high_nibble: u8,
}

/// SyncMemberMusicList 5027: one member byte, a signed count and that
/// many 16-bit music words (`0x563880`, reader `0x540db0`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncMemberMusicList {
    /// Seat index, 0..8.
    pub member_id: u8,
    /// One split word per owned song.
    pub entries: Vec<MemberMusicListEntry>,
}

impl WireMessage for SyncMemberMusicList {
    const COMMAND: u16 = 5027;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = vec![self.member_id];
        let count = i32::try_from(self.entries.len()).unwrap_or(i32::MAX);
        body.extend_from_slice(&count.to_le_bytes());
        for entry in &self.entries {
            let word = (u16::from(entry.high_nibble & 0x0F) << 12) | (entry.music_id & 0x0FFF);
            body.extend_from_slice(&word.to_le_bytes());
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let mut reader = Reader::new(body);
        let member_id = reader.read_u8()?;
        let raw_count = reader.read_i32()?;
        if member_id >= 8 {
            return Err(Error::InvalidField {
                field: "member_id",
                reason: "seat index is not below eight",
            });
        }
        let count = usize::try_from(raw_count.max(0)).map_err(|_| Error::InvalidField {
            field: "music list count",
            reason: "count exceeds usize",
        })?;
        let mut entries = Vec::with_capacity(count);
        for _ in 0..count {
            let word = reader.read_u16()?;
            entries.push(MemberMusicListEntry {
                music_id: word & 0x0FFF,
                high_nibble: u8::try_from(word >> 12).unwrap_or(0),
            });
        }
        reader.finish()?;
        Ok(Self { member_id, entries })
    }
}

/// MusicLoaded 4013: the named seat's loaded byte (`0x55f950`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MusicLoaded {
    /// Seat index, 0..8.
    pub member_id: u8,
    /// State byte: local seats stage it to the global, peers to the array.
    pub state: u8,
}

impl WireMessage for MusicLoaded {
    const COMMAND: u16 = 4013;

    fn encode_body(&self) -> Vec<u8> {
        vec![self.member_id, self.state]
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let mut reader = Reader::new(body);
        let member_id = reader.read_u8()?;
        let state = reader.read_u8()?;
        reader.finish()?;
        if member_id >= 8 {
            return Err(Error::InvalidField {
                field: "member_id",
                reason: "seat index is not below eight",
            });
        }
        Ok(Self { member_id, state })
    }
}

/// One counted member/value row from WaitingEvent 4029 (`0x55ff00`).
/// The handler reads `u8` member, `i32` value; an in-range member with
/// value == 1 then consumes one 40-byte member record plus one state
/// byte, an out-of-range member consumes the 40-byte record only, and
/// every other row ends after the value word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaitingMemberRow {
    /// Seat index named by the row.
    pub member_id: u8,
    /// Row value; `1` selects the local-record copy arm.
    pub value: u32,
    /// Extra state byte read only by the in-range value-1 arm.
    pub state: Option<u8>,
}

/// WaitingEvent 4029: a signed count followed by member/value rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingMemberRows {
    /// Rows in wire order.
    pub rows: Vec<WaitingMemberRow>,
}

/// Wire size of the member record the 4029 value-1 arm drains through
/// `FUN_005411a0` (15 reads: 6 u16 + u32 + u16 + 2 u32 + u8 + 2 u32 +
/// u8 + u32 = 40 bytes; the 4018 row adds member/active outside it).
const WAITING_MEMBER_RECORD_LEN: usize = 40;

impl WireMessage for WaitingMemberRows {
    const COMMAND: u16 = 4029;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = i32::try_from(self.rows.len())
            .unwrap_or(i32::MAX)
            .to_le_bytes()
            .to_vec();
        for row in &self.rows {
            body.push(row.member_id);
            body.extend_from_slice(&row.value.to_le_bytes());
            if row.member_id >= 8 || row.value == 1 {
                body.extend_from_slice(&[0u8; WAITING_MEMBER_RECORD_LEN]);
            }
            if row.member_id < 8 && row.value == 1 {
                body.push(row.state.unwrap_or(0));
            }
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let mut reader = Reader::new(body);
        let count = reader.read_i32()?;
        let count = usize::try_from(count).unwrap_or(0);
        let mut rows = Vec::with_capacity(count.min(64));
        for _ in 0..count {
            let member_id = reader.read_u8()?;
            let value = reader.read_u32()?;
            if member_id >= 8 || value == 1 {
                reader.take(WAITING_MEMBER_RECORD_LEN)?;
            }
            let state = if member_id < 8 && value == 1 {
                Some(reader.read_u8()?)
            } else {
                None
            };
            rows.push(WaitingMemberRow {
                member_id,
                value,
                state,
            });
        }
        reader.finish()?;
        Ok(Self { rows })
    }
}

/// WaitingEvent 4028: a wide value and one member byte, no seat check
/// in the 7.55 body (`0x560a00`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingValueMemberEvent {
    /// Value staged as the Waiting chrome word.
    pub value: u32,
    /// Member byte carried with the value.
    pub member_id: u8,
    /// Opaque trailing bytes carried through unchanged. The handler
    /// (VA `0x560a00`) reads only the value word and member byte.
    pub tail: Vec<u8>,
}

impl WireMessage for WaitingValueMemberEvent {
    const COMMAND: u16 = 4028;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = self.value.to_le_bytes().to_vec();
        body.push(self.member_id);
        body.extend_from_slice(&self.tail);
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        if body.len() < 5 {
            return Err(Error::TruncatedMessage {
                need: 5,
                have: body.len(),
            });
        }
        let value = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
        let member_id = body[4];
        Ok(Self {
            value,
            member_id,
            tail: body[5..].to_vec(),
        })
    }
}

/// 3001 key-mode change body at VA `0x55ca00` / file `0x15ca00`
/// (REA `ev_ae9d.da90…`, addendum `ev_cd7e22b9…`): two default-cap
/// strings, five raw descriptor bytes, then one u16 flag word. The
/// five bytes have no pinned meaning, so they stay raw; the flag word
/// feeds the high-nibble member-word write in the session drain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyModeDescriptorChanged {
    /// First descriptor string, staged at the room record's `+0x54`.
    pub first_string: String,
    /// Second descriptor string, staged at the room record's `+0x94`.
    pub second_string: String,
    /// Five raw descriptor bytes in wire order; meanings are OPEN.
    pub flag_bytes: [u8; DESCRIPTOR_FLAG_BYTE_COUNT],
    /// Flag word whose high nibble reaches the staged member word.
    pub member_word_flag: u16,
}

/// Count of raw bytes between the two strings and the flag word.
const DESCRIPTOR_FLAG_BYTE_COUNT: usize = 5;

impl WireMessage for KeyModeDescriptorChanged {
    const COMMAND: u16 = 3001;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = encode_null_terminated(&self.first_string, MAX_STRING_LEN);
        body.extend_from_slice(&encode_null_terminated(&self.second_string, MAX_STRING_LEN));
        body.extend_from_slice(&self.flag_bytes);
        body.extend_from_slice(&self.member_word_flag.to_le_bytes());
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let mut reader = Reader::new(body);
        let first_string = reader.read_string()?;
        let second_string = reader.read_string()?;
        let mut flag_bytes = [0u8; DESCRIPTOR_FLAG_BYTE_COUNT];
        flag_bytes.copy_from_slice(reader.take(DESCRIPTOR_FLAG_BYTE_COUNT)?);
        let member_word_flag = reader.read_u16()?;
        reader.finish()?;
        Ok(Self {
            first_string,
            second_string,
            flag_bytes,
            member_word_flag,
        })
    }
}

/// Waiting skill list from 4024 (`0x5602a0`) or 4058 (`0x560600`):
/// a wide item-id count, the ids, then a wide seat value and member
/// byte. The catalog byte lookup behind each id stays OPEN; the raw
/// ids are kept so a caller never invents catalog bytes. Both handlers
/// stop reading after the member byte, so trailing bytes are opaque;
/// a body short of any named field is still rejected.
macro_rules! skill_list_event {
    ($name:ident, $command:expr, $about:expr) => {
        #[doc = $about]
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $name {
            /// Raw item ids in wire order.
            pub item_ids: Vec<u32>,
            /// Wide value written to the seat field.
            pub value: u32,
            /// Seat index named by the event.
            pub member_id: u8,
        }

        impl WireMessage for $name {
            const COMMAND: u16 = $command;

            fn encode_body(&self) -> Vec<u8> {
                let mut body = u32::try_from(self.item_ids.len())
                    .unwrap_or(u32::MAX)
                    .to_le_bytes()
                    .to_vec();
                for id in &self.item_ids {
                    body.extend_from_slice(&id.to_le_bytes());
                }
                body.extend_from_slice(&self.value.to_le_bytes());
                body.push(self.member_id);
                body
            }

            fn decode_body(body: &[u8]) -> Result<Self, Error> {
                let mut reader = Reader::new(body);
                let count = reader.read_u32()?;
                let mut item_ids =
                    Vec::with_capacity(usize::try_from(count).unwrap_or(usize::MAX).min(64));
                for _ in 0..count {
                    item_ids.push(reader.read_u32()?);
                }
                let value = reader.read_u32()?;
                let member_id = reader.read_u8()?;
                Ok(Self {
                    item_ids,
                    value,
                    member_id,
                })
            }
        }
    };
}

skill_list_event!(
    WaitingSkillChanged,
    4024,
    "WaitingSkillChanged 4024: first skill list plus a seat value."
);
skill_list_event!(
    WaitingSkillExChanged,
    4058,
    "WaitingSkillExChanged 4058: extended skill list plus a seat value."
);

/// Gift, shop and wallet packets live in topical modules now;
/// re-exported here so `crate::message::…` paths keep working.
pub use super::gift::{
    CheckGiftFreePass, CheckGiftFreePassResponse, ClaimGift, ClaimGiftResponse, ClaimGiftResult,
    GetGiftMessageList, GetGiftMessageListResponse, GiftMessage, GiftType, ReadGiftMessage,
};
pub use super::shop::{
    ChangeName, ChangeNameResponse, CheckName, CheckNameResponse, EquipItem, EquipItemResponse,
    EquipTail, MusicEntry, RefreshBag, SellItem, SellItemResponse, ShopRestockPair,
    SyncItemPurchase, SyncItemPurchasePrefix, SyncItemPurchaseTail, SyncItemPurchaseWallets,
    SyncMusicPurchase, SyncMusicPurchaseResponse,
};
pub use super::wallet::{
    FreePassType, StartPayment, StartPaymentResponse, SyncCashPoint, SyncCashPointResponse,
    SyncFreePass, SyncFreePassResponse, SyncFreePassResult, UserFreePassInfo,
};

/// Keep [`Request`]/[`Response`]/[`Generic`] ids consistent with
/// the message types above.
#[cfg(test)]
mod command_consistency_tests {
    use super::*;
    use crate::command::{Event, Generic, Request, Response};

    /// seam: enum/codec consistency; 2024 builder EV_K `ev_0e364d33…`,
    /// room-stage ids from the opcode census (EV_ID `ev_ae7bfbe6…`).
    #[test]
    fn room_stage_messages_match_their_opcodes() {
        assert_eq!(GetUserList::COMMAND, Request::GetUserList as u16);
        assert_eq!(SendMusicList::COMMAND, Request::SendMusicList as u16);
    }

    /// seam: enum/codec consistency; handlers EV_HDR `ev_8882cfbf…`, EV_A
    /// `ev_d2fdd795…`, EV_D `ev_dbceb0c0…`, EV_C `ev_23cfe671…`.
    #[test]
    fn command_ids_match_message_types() {
        assert_eq!(AuthorizeRequest::COMMAND, Request::Authorize as u16);
        assert_eq!(ChannelLogin::COMMAND, Request::ChannelLogin as u16);
        assert_eq!(GetChannelList::COMMAND, Request::GetChannelList as u16);
        assert_eq!(SessionKeysRequest::COMMAND, Request::SessionKeys as u16);
        assert_eq!(Terminate::COMMAND, Request::Terminate as u16);
        assert_eq!(LegacyPing::COMMAND, Generic::LegacyPing as u16);
        assert_eq!(Ping::COMMAND, Generic::Ping as u16);
        assert_eq!(SessionKeys::COMMAND, Response::SessionKeys as u16);
        assert_eq!(AuthResponse::COMMAND, Response::Authorize as u16);
        assert_eq!(ChannelList::COMMAND, Response::GetChannelList as u16);
        assert_eq!(ChannelLoginResponse::COMMAND, Response::ChannelLogin as u16);
        assert_eq!(
            SubscriptionAlert::COMMAND,
            Response::SubscriptionAlert as u16
        );
        assert_eq!(ForceReauthorize::COMMAND, Response::ForceReauthorize as u16);
        assert_eq!(
            MultiSessionError::COMMAND,
            Response::MultiSessionError as u16
        );
        assert_eq!(GetCharacterInfo::COMMAND, Request::GetCharacterInfo as u16);
        assert_eq!(crate::rooms::JoinRoom::COMMAND, Request::JoinWaiting as u16);
        assert_eq!(
            crate::rooms::JoinRoomResponse::COMMAND,
            Response::JoinRoom as u16
        );
        assert_eq!(GetChannelInfo::COMMAND, Request::GetChannelInfo as u16);
        assert_eq!(crate::rooms::RoomList::COMMAND, Response::RoomList as u16);
        assert_eq!(CreateRoom::COMMAND, Request::CreateRoom as u16);
        assert_eq!(CreateRoomResponse::COMMAND, Response::CreateRoom as u16);
        assert_eq!(RoomCreated::COMMAND, Event::RoomCreated as u16);
        assert_eq!(
            crate::rooms::SendMainRoomMessage::COMMAND,
            Request::SendMainRoomMessage as u16
        );
        assert_eq!(
            crate::rooms::MainRoomUserMessage::COMMAND,
            Response::MainRoomUserMessage as u16
        );
        assert_eq!(
            crate::rooms::MainRoomAdminMessage::COMMAND,
            Response::MainRoomAdminMessage as u16
        );
        assert_eq!(
            crate::rooms::SendWhisper::COMMAND,
            Request::SendWhisper as u16
        );
        assert_eq!(crate::rooms::Announce::COMMAND, Request::Announce as u16);
        assert_eq!(
            crate::rooms::Announcement::COMMAND,
            Response::Announcement as u16
        );
        assert_eq!(
            crate::rooms::RankNotification::COMMAND,
            Event::RankNotification as u16
        );
        assert_eq!(
            crate::rooms::SendWhisperResponse::COMMAND,
            Response::SendWhisper as u16
        );
        assert_eq!(
            crate::rooms::ReceiveWhisper::COMMAND,
            Event::ReceiveWhisper as u16
        );
        assert_eq!(
            crate::character::CharacterInfo::COMMAND,
            Response::GetCharacterInfo as u16
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::decode_frame;

    /// Exe 2024 builder `FUN_00492980` (VA `0x492980`, EV_K
    /// `ev_0e364d33…`) appends i32 count then u16 ids; live tap body
    /// matches the 13-id frame. CONFIRMED.
    #[test]
    fn send_music_list_encodes_the_exe_thirteen_id_body() {
        // Live exe tap (#339): `C2S 2024 len=30` with a 13-word list.
        let body = hex_body("0d00000061f360f35df35cf3fdf202f301f300f3fff2fef2fbf2f6f2f5f2");
        let report = SendMusicList::decode_body(&body).unwrap();
        assert_eq!(report.music_ids.len(), 13);
        assert_eq!(report.music_ids[0], 0xf361);
        assert_eq!(report.music_ids[12], 0xf2f5);
        assert_eq!(report.encode_body(), body);
    }

    fn hex_body(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap())
            .collect()
    }

    /// OPEN DEVIATION: field order is Memoryer `AuthRequest` corroborated by
    /// the 2026-11-18 live exe tap; the 1000 builder call site is not
    /// located statically (EV_ID `ev_ae7bfbe6…`). Next evidence step: name
    /// the 1000 builder in the net-init district.
    #[test]
    fn authorize_encodes_memoryer_field_order() {
        use std::net::{Ipv4Addr, SocketAddrV4};
        let request = AuthorizeRequest::new(
            0x0102_0304,
            0,
            SocketAddrV4::new(Ipv4Addr::new(1, 2, 3, 4), 5678),
            SocketAddrV4::new(Ipv4Addr::new(192, 168, 0, 2), 0),
            42,
            "ab".to_owned(),
            Gender::Male,
        );
        let mut expected = vec![
            0x01, 0x04, 0x03, 0x02, 0x01, 0x00, 0x00, 0x00, 0x00, 0x01, 0x02, 0x03, 0x04, 0x2E,
            0x16, 0xC0, 0xA8, 0x00, 0x02, 0x00, 0x00, 0x2A, 0x00, 0x00, 0x00, 0x61, 0x62, 0x00,
            0x31, 0x00, 0x01,
        ];
        expected.extend_from_slice(MEMORYER_CLIENT_ID.as_bytes());
        expected.push(0x00);
        assert_eq!(request.encode_body(), expected);
    }

    /// seam: pure codec round trip; field-order source is OPEN as in
    /// `authorize_encodes_memoryer_field_order` (EV_ID `ev_ae7bfbe6…`).
    #[test]
    fn authorize_round_trips_through_frame() {
        use std::net::{Ipv4Addr, SocketAddrV4};
        let request = AuthorizeRequest::new(
            7,
            8,
            SocketAddrV4::new(Ipv4Addr::new(10, 0, 0, 1), 15010),
            SocketAddrV4::new(Ipv4Addr::LOCALHOST, 15010),
            99,
            "player".to_owned(),
            Gender::Female,
        );
        let frame = decode_frame(&request.encode()).unwrap();
        assert_eq!(frame.id, 1000);
        assert_eq!(AuthorizeRequest::decode_frame(&frame), Ok(request));
    }

    /// OPEN DEVIATION: `m`/`1`/`f`/`0` gender spellings are Memoryer
    /// `AuthGenderCodec`; the exe tap only shows `"1"` sent verbatim.
    /// Next evidence step: find the exe gender decode/encode site
    /// (EV_ID `ev_ae7bfbe6…`).
    #[test]
    fn gender_accepts_memoryer_spellings() {
        assert_eq!(Gender::from_code("m"), Gender::Male);
        assert_eq!(Gender::from_code("1"), Gender::Male);
        assert_eq!(Gender::from_code("M"), Gender::Male);
        assert_eq!(Gender::from_code("f"), Gender::Female);
        assert_eq!(Gender::from_code("0"), Gender::Female);
        assert_eq!(Gender::from_code("anything-else"), Gender::Any);
        assert_eq!(Gender::from_code(""), Gender::Any);
        assert_eq!(Gender::Male.as_code(), "1");
        assert_eq!(Gender::Female.as_code(), "0");
    }

    /// seam: strict codec minimum-length guard; shape source OPEN (EV_ID
    /// `ev_ae7bfbe6…`).
    #[test]
    fn authorize_rejects_short_body() {
        assert_eq!(
            AuthorizeRequest::decode_body(&[0x01; 10]),
            Err(Error::TruncatedMessage { need: 25, have: 10 })
        );
    }

    /// OPEN DEVIATION: 1004 body width is Memoryer i16/i16; the exe
    /// channel-entry arm sends opcode 0x3ec with the channel word (VA
    /// `0x475260`, EV_K `ev_0e364d33…`), gateway id not traced. Next step:
    /// decompile the 0x3ec packet builder.
    #[test]
    fn channel_login_encodes_little_endian_shorts() {
        let message = ChannelLogin {
            gateway_id: 1,
            channel_id: 2,
        };
        assert_eq!(
            message.encode(),
            vec![0x08, 0x00, 0xEC, 0x03, 0x01, 0x00, 0x02, 0x00]
        );
    }

    /// seam: pure i16 codec round trip; wire shape source OPEN (EV_ID
    /// `ev_ae7bfbe6…`).
    #[test]
    fn channel_login_round_trips_negative_ids() {
        let message = ChannelLogin {
            gateway_id: -1,
            channel_id: -2,
        };
        let frame = decode_frame(&message.encode()).unwrap();
        assert_eq!(ChannelLogin::decode_frame(&frame), Ok(message));
    }

    /// seam: frame-id check in the codec; exe dispatch ids anchor EV_ID
    /// `ev_ae7bfbe6…`.
    #[test]
    fn channel_login_rejects_wrong_command() {
        let frame = decode_frame(&GetChannelList.encode()).unwrap();
        assert_eq!(
            ChannelLogin::decode_frame(&frame),
            Err(Error::UnknownCommand(1002))
        );
    }

    /// seam: strict 4-byte decoder guard; frame/reader anchor EV_HDR
    /// `ev_8882cfbf…`.
    #[test]
    fn channel_login_rejects_short_body() {
        assert_eq!(
            ChannelLogin::decode_body(&[0x01]),
            Err(Error::TruncatedMessage { need: 4, have: 1 })
        );
    }

    /// seam: empty-body frame encoders; exe frame length/id anchors EV_HDR
    /// `ev_8882cfbf…`, EV_I `ev_40876a97…`.
    #[test]
    fn empty_messages_encode_bare_frames() {
        assert_eq!(GetChannelList.encode(), vec![0x04, 0x00, 0xEA, 0x03]);
        assert_eq!(Ping.encode(), vec![0x04, 0x00, 0x71, 0x17]);
        assert_eq!(Terminate.encode(), vec![0x04, 0x00, 0xF0, 0xFF]);
    }

    /// OPEN DEVIATION: 4-byte success tolerance is Memoryer nullable-field
    /// behaviour; exe FUN_0055a110 reads a second word for result 0/1
    /// (EV_HDR `ev_8882cfbf…`). Next step: capture a 4-byte 1005 body.
    #[test]
    fn channel_login_response_decodes_success_without_flag() {
        let response = ChannelLoginResponse::decode_body(&[0x00, 0x00, 0x00, 0x00]).unwrap();
        assert_eq!(response.result_code, 0);
        assert_eq!(response.restricted, None);
        assert_eq!(
            ChannelLoginResult::from_code(response.result_code),
            Some(ChannelLoginResult::Success)
        );
    }

    /// Exe FUN_0055a110 (file 0x15a110, EV_HDR `ev_8882cfbf…`) reads the
    /// second i32 for result 0 and stores 1 as restricted; 8-byte round
    /// trip matches.
    #[test]
    fn channel_login_response_round_trips_restricted_flag() {
        let response = ChannelLoginResponse {
            result_code: 0,
            restricted: Some(true),
        };
        let frame = decode_frame(&response.encode()).unwrap();
        assert_eq!(frame.id, 1005);
        assert_eq!(ChannelLoginResponse::decode_frame(&frame), Ok(response));
    }

    // Exe `FUN_0055c660` (file `0x15c660`, REA
    // `ev_65e7e0c147a0b3c35d06d24286d4c41bbf9f20e58617dfdfca33b1eb13f08774`)
    // reads exactly one four-byte result word; the other body bytes are
    // never touched by this handler.
    /// Exe FUN_0055c660 (file 0x15c660, EV_HDR `ev_8882cfbf…`) reads one
    /// i32 result word and posts 2022.
    #[test]
    fn channel_logout_answer_reads_one_result_word() {
        let answer = ChannelLogoutResponse::decode_body(&[0x00, 0x00, 0x00, 0x00]).unwrap();
        assert_eq!(answer.result_code, 0);
        let frame = decode_frame(&answer.encode()).unwrap();
        assert_eq!(frame.id, 2022);
        assert_eq!(ChannelLogoutResponse::decode_frame(&frame), Ok(answer));
    }

    // Same handler (file `0x15c660`): only the first four bytes are read,
    // so words after the result must not make a legal frame invalid.
    /// Exe FUN_0055c660 reads only the first i32 (EV_HDR `ev_8882cfbf…`),
    /// so later bytes stay opaque.
    #[test]
    fn channel_logout_answer_keeps_bytes_after_the_result() {
        let answer =
            ChannelLogoutResponse::decode_body(&[0x01, 0x00, 0x00, 0x00, 0x09, 0x08]).unwrap();
        assert_eq!(answer.result_code, 1);
        assert_eq!(answer.tail, vec![0x09, 0x08]);
        assert_eq!(answer.encode_body(), vec![1, 0, 0, 0, 9, 8]);
    }

    // Same handler (file `0x15c660`): a body with fewer than four bytes
    // cannot supply the single result word the reader demands.
    /// seam: strict result-word width guard over FUN_0055c660 (EV_HDR
    /// `ev_8882cfbf…`).
    #[test]
    fn channel_logout_answer_rejects_a_short_result_word() {
        assert_eq!(
            ChannelLogoutResponse::decode_body(&[0x00, 0x00, 0x00]),
            Err(Error::TruncatedMessage { need: 4, have: 3 })
        );
    }

    /// Exe FUN_0055a110 switch covers 0, 1, 6, 7 and default (EV_HDR
    /// `ev_8882cfbf…`); code names are Memoryer `ChannelLoginResult`.
    #[test]
    fn channel_login_response_names_all_result_codes() {
        assert_eq!(
            ChannelLoginResult::from_code(1),
            Some(ChannelLoginResult::PremiumNotAuthorized)
        );
        assert_eq!(
            ChannelLoginResult::from_code(6),
            Some(ChannelLoginResult::ChannelInfoUnavailable)
        );
        assert_eq!(
            ChannelLoginResult::from_code(7),
            Some(ChannelLoginResult::ChannelUnavailable)
        );
        assert_eq!(ChannelLoginResult::from_code(2), None);
    }

    // Exe FUN_0055a110 (file 0x15a110, EV_HDR): result 0 reads the second
    // word and stores 0 unless it equals 1; other values never reject.
    /// Exe FUN_0055a110 stores 0 unless the second word equals 1 (EV_HDR
    /// `ev_8882cfbf…`); the codec clamps the same way.
    #[test]
    fn channel_login_response_clamps_a_non_one_word_to_false() {
        let clamped = ChannelLoginResponse::decode_body(&[0, 0, 0, 0, 2, 0, 0, 0]).unwrap();
        assert_eq!(clamped.restricted, Some(false));
        let one = ChannelLoginResponse::decode_body(&[0, 0, 0, 0, 1, 0, 0, 0]).unwrap();
        assert_eq!(one.restricted, Some(true));
        let negative =
            ChannelLoginResponse::decode_body(&[0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF]).unwrap();
        assert_eq!(negative.restricted, Some(false));
    }

    /// seam: strict result-word width guard; exe reader anchor EV_HDR
    /// `ev_8882cfbf…`.
    #[test]
    fn channel_login_response_rejects_short_body() {
        assert_eq!(
            ChannelLoginResponse::decode_body(&[0x00, 0x00]),
            Err(Error::TruncatedMessage { need: 4, have: 2 })
        );
    }

    /// seam: strict codec width guard (4 or 8 bytes); exe reads fixed
    /// words without a length check (EV_HDR `ev_8882cfbf…`).
    #[test]
    fn channel_login_response_rejects_partial_flag() {
        assert_eq!(
            ChannelLoginResponse::decode_body(&[0x00, 0x00, 0x00, 0x00, 0x01]),
            Err(Error::TrailingBytes(1))
        );
    }

    // Exe `FUN_0055a110` (file `0x15a110`, REA
    // `ev_65e7e0c147a0b3c35d06d24286d4c41bbf9f20e58617dfdfca33b1eb13f08774`):
    // result 0 and result 1 both read a second `i32`; results 6, 7 and
    // unknown codes read none. The word's meaning differs by result.
    /// Exe FUN_0055a110 reads a second i32 for results 0 and 1 only
    /// (EV_HDR `ev_8882cfbf…`); result 6 reads no second word.
    #[test]
    fn channel_login_response_pins_the_second_word_for_result_one() {
        let answer = ChannelLoginResponse::decode_body(&[1, 0, 0, 0, 0, 0, 0, 0]).unwrap();
        assert_eq!(answer.result_code, 1);
        assert_eq!(answer.restricted, Some(false));
        let result_six = ChannelLoginResponse::decode_body(&[6, 0, 0, 0]).unwrap();
        assert_eq!(result_six.restricted, None);
    }

    // Same handler (file `0x15a110`): the result word is four bytes and
    // the optional word is a further four, never a partial word.
    /// seam: strict word-width guard; exe reader anchor EV_HDR
    /// `ev_8882cfbf…`.
    #[test]
    fn channel_login_response_rejects_wrong_body_lengths() {
        assert_eq!(
            ChannelLoginResponse::decode_body(&[0, 0, 0]),
            Err(Error::TruncatedMessage { need: 4, have: 3 })
        );
        assert_eq!(
            ChannelLoginResponse::decode_body(&[0, 0, 0, 0, 0, 0, 0, 0, 9]),
            Err(Error::TrailingBytes(5))
        );
    }

    /// seam: empty-body alert encoders; ids 50/51/52 are Memoryer classes
    /// with no located exe handler (EV_ID `ev_ae7bfbe6…`).
    #[test]
    fn session_alerts_encode_bare_frames() {
        assert_eq!(SubscriptionAlert.encode(), vec![0x04, 0x00, 0x32, 0x00]);
        assert_eq!(ForceReauthorize.encode(), vec![0x04, 0x00, 0x33, 0x00]);
        assert_eq!(MultiSessionError.encode(), vec![0x04, 0x00, 0x34, 0x00]);
    }

    /// OPEN DEVIATION: 4-byte success tolerance is Memoryer nullable-tail
    /// behaviour; exe FUN_00559020 success arm reads i32/string/i32/u16/
    /// optional string/i32/string (EV_HDR `ev_8882cfbf…`). Next step:
    /// capture a live 1001 success tail and name its fields.
    #[test]
    fn auth_response_decodes_success_without_tail() {
        let response = AuthResponse::decode_body(&[0x00, 0x00, 0x00, 0x00]).unwrap();
        assert_eq!(response.result_code, 0);
        assert!(response.tail.is_empty());
        assert_eq!(
            AuthResult::from_code(response.result_code),
            Some(AuthResult::Success)
        );
    }

    // Exe `FUN_00559020` (file `0x159020`, REA
    // `ev_65e7e0c147a0b3c35d06d24286d4c41bbf9f20e58617dfdfca33b1eb13f08774`):
    // every arm reads one `i32` result at `+0`. Success then reads an
    // `i32`, a string, an `i32`, a `u16`, an optional string, an `i32`
    // and a string; the pass-info tail stays opaque in this codec.
    /// Exe FUN_00559020 (file 0x159020, EV_HDR `ev_8882cfbf…`) reads the
    /// i32 result first for every arm; failure tails stay opaque here.
    #[test]
    fn auth_response_pins_the_result_word_and_opaque_tail() {
        let response = AuthResponse::decode_body(&hex_body("feffffff2a000000")).unwrap();
        assert_eq!(response.result_code, 0xFFFF_FFFE);
        assert_eq!(response.tail, vec![0x2a, 0x00, 0x00, 0x00]);
        assert_eq!(response.encode_body(), hex_body("feffffff2a000000"));
    }

    // Same handler (file `0x159020`): a short body cannot supply the
    // result word, even when no pass-info tail follows it.
    /// seam: strict result-word width guard; exe reader anchor EV_HDR
    /// `ev_8882cfbf…`.
    #[test]
    fn auth_response_rejects_a_short_result_word() {
        assert_eq!(
            AuthResponse::decode_body(&[0, 0, 0]),
            Err(Error::TruncatedMessage { need: 4, have: 3 })
        );
    }

    /// Exe FUN_00559020 switch arms match results 0, -1..-6 and -101
    /// (EV_HDR `ev_8882cfbf…`); names are Memoryer `AuthResult`.
    #[test]
    fn auth_response_names_failure_codes() {
        assert_eq!(
            AuthResult::from_code(0xFFFF_FFFF),
            Some(AuthResult::InvalidLogin)
        );
        assert_eq!(
            AuthResult::from_code(0xFFFF_FFFE),
            Some(AuthResult::AlreadyConnected)
        );
        assert_eq!(
            AuthResult::from_code(0xFFFF_FFFD),
            Some(AuthResult::RegionError)
        );
        assert_eq!(
            AuthResult::from_code(0xFFFF_FFFC),
            Some(AuthResult::UnauthorizedPc)
        );
        assert_eq!(AuthResult::from_code(0xFFFF_FFFB), Some(AuthResult::Banned));
        assert_eq!(
            AuthResult::from_code(0xFFFF_FFFA),
            Some(AuthResult::TimeExceeded)
        );
        assert_eq!(
            AuthResult::from_code(0xFFFF_FF9B),
            Some(AuthResult::DatabaseError)
        );
        assert_eq!(AuthResult::from_code(42), None);
    }

    /// seam: codec preserves bytes after the result word; exe result read
    /// anchored at EV_HDR `ev_8882cfbf…`.
    #[test]
    fn auth_response_preserves_opaque_tail() {
        let response = AuthResponse {
            result_code: 0,
            tail: vec![0x01, 0x02, 0x03],
        };
        let frame = decode_frame(&response.encode()).unwrap();
        assert_eq!(frame.id, 1001);
        assert_eq!(AuthResponse::decode_frame(&frame), Ok(response));
    }

    /// seam: strict result-word guard; exe reader anchor EV_HDR
    /// `ev_8882cfbf…`.
    #[test]
    fn auth_response_rejects_short_body() {
        assert_eq!(
            AuthResponse::decode_body(&[0x00, 0x00]),
            Err(Error::TruncatedMessage { need: 4, have: 2 })
        );
    }

    /// seam: frame-id check in the codec; dispatch ids anchor EV_ID
    /// `ev_ae7bfbe6…`.
    #[test]
    fn empty_message_rejects_payload() {
        let frame = decode_frame(
            &ChannelLogin {
                gateway_id: 0,
                channel_id: 0,
            }
            .encode(),
        )
        .unwrap();
        assert_eq!(Ping::decode_frame(&frame), Err(Error::UnknownCommand(1004)));
    }

    /// Synthetic 51-byte session-keys body.
    fn synthetic_session_keys_body() -> Vec<u8> {
        let mut body = vec![0x34, 0x12, 0x00];
        body.extend_from_slice(&[0xAA; 32]);
        body.extend_from_slice(&[0xBB; 16]);
        body
    }

    /// OPEN DEVIATION: 51-byte SessionKeys 1008 layout is Memoryer-only;
    /// no 1008 handler in the 82-id opcode census (EV_ID
    /// `ev_ae7bfbe6…`). Next evidence step: locate the 1008 handler or a
    /// live capture.
    #[test]
    fn session_keys_decodes_fixed_layout() {
        let body = synthetic_session_keys_body();
        let keys = SessionKeys::decode_body(&body).unwrap();
        assert_eq!(keys.seed, 0x1234);
        assert_eq!(keys.prefix, 0x00);
        assert_eq!(keys.primary_key, [0xAA; 32]);
        assert_eq!(keys.secondary_key, [0xBB; 16]);
    }

    /// OPEN DEVIATION: 1008 shape Memoryer-only (EV_ID `ev_ae7bfbe6…`);
    /// next step locate the exe 1008 handler or capture.
    #[test]
    fn session_keys_round_trips_through_frame() {
        let keys = SessionKeys {
            seed: -7,
            prefix: 0,
            primary_key: [0x11; 32],
            secondary_key: [0x22; 16],
        };
        let frame = decode_frame(&keys.encode()).unwrap();
        assert_eq!(frame.id, 1008);
        assert_eq!(SessionKeys::decode_frame(&frame), Ok(keys));
    }

    /// OPEN DEVIATION: strict 51-byte guard over an untraced 1008 shape
    /// (EV_ID `ev_ae7bfbe6…`). Next step: exe 1008 handler read.
    #[test]
    fn session_keys_rejects_short_body() {
        assert_eq!(
            SessionKeys::decode_body(&[0x00; 50]),
            Err(Error::TruncatedMessage { need: 51, have: 50 })
        );
    }

    /// Synthetic two-row channel list body.
    fn synthetic_channel_list_body() -> Vec<u8> {
        let mut body = vec![0x02, 0x00, 0x00, 0x00];
        body.extend_from_slice(&[
            0x01, 0x00, 0x02, 0x00, 0x08, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x01,
        ]);
        body.extend_from_slice(&[
            0x03, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ]);
        body
    }

    /// Exe FUN_00559ff0 (file 0x159ff0, EV_HDR `ev_8882cfbf…`) reads i32
    /// count then 13-byte rows (u16 gw, u16 channel, i32 cap, i32 pop, u8).
    #[test]
    fn channel_list_decodes_count_prefixed_rows() {
        // Named decoder #898: `docs/net-protocol.md` §4c 1003 —
        // dispatcher file `0x1583f1`, handler VA `0x559ff0`
        // (file `0x159ff0`); count then 13-byte rows, no active skip.
        let list = ChannelList::decode_body(&synthetic_channel_list_body()).unwrap();
        assert_eq!(list.channels.len(), 2);
        assert_eq!(
            list.channels[0],
            ChannelState {
                gateway_id: 1,
                channel_id: 2,
                capacity: 8,
                population: 5,
                active: true,
            }
        );
        assert!(!list.channels[1].active);
    }

    /// Exe FUN_00559ff0 loops count times with no skip (EV_HDR
    /// `ev_8882cfbf…`); zero count yields no rows.
    #[test]
    fn channel_list_decodes_empty_list() {
        let list = ChannelList::decode_body(&[0x00, 0x00, 0x00, 0x00]).unwrap();
        assert!(list.channels.is_empty());
    }

    /// seam: strict port policy; exe FUN_00559ff0's signed loop skips a
    /// negative count (EV_HDR `ev_8882cfbf…`).
    #[test]
    fn channel_list_rejects_negative_count() {
        assert_eq!(
            ChannelList::decode_body(&[0xFF, 0xFF, 0xFF, 0xFF]),
            Err(Error::InvalidField {
                field: "channel count",
                reason: "negative"
            })
        );
    }

    // Exe handler FUN_00559ff0 (file 0x159ff0, EV_HDR) stores the raw
    // active byte and the join path FUN_00475260 (file 0x75260, EV_JOIN)
    // tests only for zero: any nonzero byte is joinable.
    /// Exe FUN_00559ff0 stores the raw active byte (EV_HDR
    /// `ev_8882cfbf…`) and FUN_00475260 admits any nonzero byte (VA
    /// 0x475260, EV_K `ev_0e364d33…`).
    #[test]
    fn channel_list_treats_any_nonzero_active_byte_as_active() {
        let mut body = synthetic_channel_list_body();
        body[4 + 12] = 0x02;
        let list = ChannelList::decode_body(&body).unwrap();
        assert!(list.channels[0].active);
        assert!(!list.channels[1].active);
    }

    /// Exe join path FUN_00475260 (file 0x75260, EV_K
    /// `ev_0e364d33…`) reads only the staged active byte at slot +0xc;
    /// capacity is never consulted. Handler read anchor EV_HDR
    /// `ev_8882cfbf…`.
    #[test]
    fn channel_joinability_keys_on_active_byte_not_capacity() {
        // Wire contract (exe handler VA 0x475260): joinability is the
        // active byte alone; capacity (including 0) never flips it.
        let mut body = vec![0x03, 0x00, 0x00, 0x00];
        // row: gw=1 ch=2 cap=0 pop=0 active=1 (joinable despite zero cap)
        body.extend_from_slice(&[
            0x01, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
        ]);
        // row: gw=3 ch=4 cap=100 pop=5 active=0 (not joinable despite cap)
        body.extend_from_slice(&[
            0x03, 0x00, 0x04, 0x00, 0x64, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x00,
        ]);
        // row: gw=5 ch=6 cap=0 pop=0 active=0 (not joinable)
        body.extend_from_slice(&[
            0x05, 0x00, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ]);
        let list = ChannelList::decode_body(&body).unwrap();
        assert_eq!(list.channels.len(), 3);
        assert!(
            list.channels[0].active,
            "capacity 0 with active byte 1 must stay joinable"
        );
        assert_eq!(list.channels[0].capacity, 0);
        assert!(
            !list.channels[1].active,
            "capacity 100 with active byte 0 must not be joinable"
        );
        assert!(
            !list.channels[2].active,
            "capacity 0 with active byte 0 must not be joinable"
        );
    }

    /// seam: strict row-width plan; exe reader has no bounds check
    /// (EV_HDR `ev_8882cfbf…`).
    #[test]
    fn channel_list_rejects_truncated_row() {
        let body = vec![0x01, 0x00, 0x00, 0x00, 0x01, 0x00];
        assert_eq!(
            ChannelList::decode_body(&body),
            Err(Error::TruncatedMessage { need: 17, have: 6 })
        );
    }

    fn room_request() -> CreateRoom {
        CreateRoom {
            title: "Test Room".to_owned(),
            key_mode: KeyMode::SevenKeys,
            game_mode: GameMode::Normal,
            has_password: true,
            password: "secret".to_owned(),
            min_level: 1,
            max_level: 30,
            premium: false,
        }
    }

    /// Exe CREATE arm `FUN_00436360` (file `0x436360`, EV_CREATE) appends
    /// title string, key, mode, lock flag, password string with the
    /// one-byte "1" placeholder when the lock flag is zero, min, max,
    /// then the 2-byte premium word. The 2026-11-28 exe capture
    /// `~/scratch/evidence-room/create-fields-2/exe/wire/room-stage.log`
    /// carries that placeholder (`31 00`) after the zero flag.
    /// Exe CREATE arm FUN_00436360 (file 0x436360, EV_I `ev_40876a97…`)
    /// appends title, key, mode, lock flag, "1" password placeholder when
    /// unlocked, min, max, premium u16; packer EV_J `ev_5e38b195…`.
    #[test]
    fn create_room_unlocked_body_matches_the_exe_capture() {
        let exe_body = b"EMPTYPS\x00\x02\x00\x00\x31\x00\x00\x00\x00\x00";
        let request = CreateRoom::decode_body(exe_body).unwrap();
        assert_eq!(request.title, "EMPTYPS");
        assert_eq!(request.key_mode, KeyMode::SevenKeys);
        assert_eq!(request.game_mode, GameMode::Normal);
        assert!(!request.has_password);
        assert_eq!(request.password, "1");
        assert_eq!(request.encode_body(), exe_body);
    }

    /// Same exe CREATE arm (file `0x436360`, EV_CREATE, EV_PACKET): an
    /// unlocked request always carries the "1" password placeholder, so a
    /// 7-byte title makes an 18-byte frame. The older creator tap body
    /// (`...00 00 00 01 63 00 00`) put an empty string there and is not an
    /// exe-produced body.
    /// Exe CREATE arm writes '1' into the password buffer when the lock
    /// flag is zero (VA 0x436360, EV_I `ev_40876a97…`, packer EV_J
    /// `ev_5e38b195…`); unlocked bodies always carry "1".
    #[test]
    fn create_room_unlocked_encodes_the_exe_one_placeholder_password() {
        let create = CreateRoom {
            title: "S291FULL".to_owned(),
            key_mode: KeyMode::FiveKeys,
            game_mode: GameMode::Normal,
            has_password: false,
            password: String::new(),
            min_level: 1,
            max_level: 99,
            premium: false,
        };
        let expected = b"S291FULL\x00\x01\x00\x00\x31\x00\x01\x63\x00\x00";
        assert_eq!(create.encode_body(), expected);
        let decoded = CreateRoom::decode_body(expected).unwrap();
        assert!(!decoded.has_password);
        assert_eq!(decoded.password, "1");
        assert_eq!(decoded.min_level, 1);
        assert_eq!(decoded.max_level, 99);
    }

    /// Exe CREATE body order pinned by FUN_00436360 (EV_I
    /// `ev_40876a97…`) and NUL-string packer EV_J `ev_5e38b195…`.
    #[test]
    fn create_room_round_trips() {
        let request = room_request();
        let frame = decode_frame(&request.encode()).unwrap();
        assert_eq!(frame.id, 2004);
        assert_eq!(CreateRoom::decode_frame(&frame), Ok(request));
    }

    /// OPEN DEVIATION: 21-byte title cap is Memoryer maxLength; exe
    /// FUN_00436360 writes the edit buffer string with strlen+1 uncapped
    /// (EV_I `ev_40876a97…`, EV_J `ev_5e38b195…`). Next step: sheet edit
    /// control length limit (BND/REA).
    #[test]
    fn create_room_truncates_long_title() {
        let mut request = room_request();
        request.title = "A".repeat(40);
        let body = request.encode_body();
        // 21 title bytes plus terminator: 22 + 1 + 1 + 1 + 7 + 1 + 1 + 2.
        assert_eq!(body.len(), 22 + 1 + 1 + 1 + 7 + 1 + 1 + 2);
        assert_eq!(&body[..21], &[0x41; 21]);
        assert_eq!(body[21], 0x00);
        let back = CreateRoom::decode_body(&body).unwrap();
        assert_eq!(back.title, "A".repeat(21));
    }

    /// OPEN DEVIATION: 11-byte password cap is Memoryer maxLength; exe
    /// FUN_00436360 appends the buffer string with strlen+1 (EV_I
    /// `ev_40876a97…`, EV_J `ev_5e38b195…`). Next step: edit control limit.
    #[test]
    fn create_room_truncates_long_password() {
        let mut request = room_request();
        request.password = "B".repeat(20);
        let back = CreateRoom::decode_body(&request.encode_body()).unwrap();
        assert_eq!(back.password, "B".repeat(11));
    }

    /// seam: strict enum guard; exe builder copies the sheet key byte
    /// raw (EV_I `ev_40876a97…`).
    #[test]
    fn create_room_rejects_bad_key_mode() {
        assert_eq!(
            KeyMode::from_u8(7),
            Err(Error::InvalidField {
                field: "key mode",
                reason: "not 0, 1, or 2"
            })
        );
    }

    /// seam: strict enum guard; exe builder copies the sheet mode byte
    /// raw (EV_I `ev_40876a97…`).
    #[test]
    fn create_room_rejects_bad_game_mode() {
        assert_eq!(
            GameMode::from_u8(9),
            Err(Error::InvalidField {
                field: "game mode",
                reason: "not 0 or 1"
            })
        );
    }

    /// The sheet's change arm (`FUN_00436360` case `0x24200002`, sheet
    /// word `+0x238 == 8`) writes the same seven fields as the 2004 arm
    /// and ends with the whole room-info dword from `0x7789d8` instead
    /// of the 2-byte premium word: title, key, mode, password flag,
    /// password, level pair, then four bytes.
    /// Exe change-room arm FUN_00436360 case 0x24200002 sheet mode 8
    /// (file 0x436360, EV_I `ev_40876a97…`) appends title, key, mode,
    /// flag, password string, min, max then the 4-byte DAT_7789d8 word.
    #[test]
    fn set_room_params_3000_body_ends_with_the_four_byte_room_info_word() {
        let request = SetRoomParams {
            title: "EMPTYPS".to_owned(),
            key_mode: KeyMode::SevenKeys,
            game_mode: GameMode::Normal,
            has_password: false,
            password: String::new(),
            min_level: 0,
            max_level: 0,
            room_info: 0x1000_02f5,
        };
        let body = request.encode_body();
        assert_eq!(
            body,
            b"EMPTYPS\x00\x02\x00\x00\x00\x00\x00\xf5\x02\x00\x10".to_vec(),
            "title NUL, key, mode, flag, empty password NUL, two levels, then the 4-byte word"
        );
        assert_eq!(SetRoomParams::decode_body(&body), Ok(request));
    }

    /// Exe 2004 arm ends with the 2-byte premium word and 3000 arm ends
    /// with the 4-byte room-info dword (VA 0x436360, EV_I
    /// `ev_40876a97…`).
    #[test]
    fn set_room_params_3000_body_is_two_bytes_longer_than_the_2004_tail() {
        let create = room_request();
        let params = SetRoomParams {
            title: create.title.clone(),
            key_mode: create.key_mode,
            game_mode: create.game_mode,
            has_password: create.has_password,
            password: create.password.clone(),
            min_level: create.min_level,
            max_level: create.max_level,
            room_info: 0,
        };
        assert_eq!(
            params.encode_body().len(),
            create.encode_body().len() + 2,
            "the only width change is the 2-byte premium word becoming 4 bytes"
        );
    }

    /// Exe 3000 body order and 4-byte tail pinned by FUN_00436360 (EV_I
    /// `ev_40876a97…`).
    #[test]
    fn set_room_params_3000_round_trips_through_a_frame() {
        let request = SetRoomParams {
            title: "Lobby".to_owned(),
            key_mode: KeyMode::ThreeKeys,
            game_mode: GameMode::Normal,
            has_password: false,
            password: String::new(),
            min_level: 0,
            max_level: 0,
            room_info: 757,
        };
        let frame = decode_frame(&request.encode()).unwrap();
        assert_eq!(frame.id, 3000);
        assert_eq!(SetRoomParams::decode_frame(&frame), Ok(request));
    }

    /// seam: strict 4-byte tail guard over the FUN_00436360 body (EV_I
    /// `ev_40876a97…`).
    #[test]
    fn set_room_params_3000_rejects_a_short_room_info_word() {
        let body = b"A\x00\x00\x00\x00\x00\x00\x00\x11\x22".to_vec();
        assert_eq!(
            SetRoomParams::decode_body(&body),
            Err(Error::TruncatedMessage { need: 4, have: 2 })
        );
    }

    /// seam: strict width guard; exe builder writes no byte after the
    /// room-info dword (EV_I `ev_40876a97…`).
    #[test]
    fn set_room_params_3000_rejects_trailing_bytes() {
        let body = b"A\x00\x00\x00\x00\x00\x00\x00\x11\x22\x33\x44\x55".to_vec();
        assert_eq!(
            SetRoomParams::decode_body(&body),
            Err(Error::TrailingBytes(1))
        );
    }

    fn created_room() -> CreatedRoom {
        CreatedRoom {
            number: 7,
            premium: true,
            password: "pw".to_owned(),
            has_password: true,
            min_level: 1,
            max_level: 30,
        }
    }

    /// Exe FUN_0055bb40 (file 0x15bb40, EV_A `ev_d2fdd795…`) reads the
    /// room-info fields only when result == 0; nonzero reads nothing.
    #[test]
    fn create_response_without_info_decodes() {
        let response = CreateRoomResponse {
            result: CreateResult::ChannelFull,
            info: None,
        };
        let frame = decode_frame(&response.encode()).unwrap();
        assert_eq!(frame.id, 2006);
        assert_eq!(CreateRoomResponse::decode_frame(&frame), Ok(response));
    }

    /// Exe FUN_0055bb40 reads i32 number, u16 premium, NUL string, three
    /// bytes on result 0 (EV_A `ev_d2fdd795…`).
    #[test]
    fn create_response_with_info_round_trips() {
        let response = CreateRoomResponse {
            result: CreateResult::Success,
            info: Some(created_room()),
        };
        let frame = decode_frame(&response.encode()).unwrap();
        assert_eq!(CreateRoomResponse::decode_frame(&frame), Ok(response));
    }

    /// seam: strict enum guard for the 2006 result word; exe
    /// FUN_0055bb40 only tests result == 0 (EV_A `ev_d2fdd795…`).
    #[test]
    fn create_response_rejects_bad_result() {
        let mut body = vec![0x02, 0x00, 0x00, 0x00];
        assert_eq!(
            CreateRoomResponse::decode_body(&body),
            Err(Error::InvalidField {
                field: "create result",
                reason: "not 0 or 1"
            })
        );
        body.clear();
        assert_eq!(
            CreateRoomResponse::decode_body(&body),
            Err(Error::TruncatedMessage { need: 4, have: 0 })
        );
    }

    /// Exe FUN_0055bc60 (file 0x15bc60, EV_A `ev_d2fdd795…`) reads one
    /// i32 room number; live probe `0x07D7` matches.
    #[test]
    fn room_removed_decodes_the_live_disband_broadcast() {
        // Named decoder #898: `docs/net-protocol.md` §4b opcode `0x07D7`.
        // ~/scratch/p380-wire-probe.log: opcode 2007 (0x07D7), body
        // `00000000` for room number 0, sent to both room members.
        let frame = decode_frame(&[8, 0, 0xD7, 0x07, 0, 0, 0, 0]).unwrap();
        assert_eq!(frame.id, 2007);
        assert_eq!(
            RoomRemoved::decode_frame(&frame),
            Ok(RoomRemoved { number: 0 })
        );
        assert_eq!(
            RoomRemoved { number: 3 }.encode(),
            vec![8, 0, 0xD7, 0x07, 3, 0, 0, 0]
        );
    }

    /// Opcode 2005 maps to handler FUN_0055b9a0 (EV_A `ev_d2fdd795…`);
    /// live 2005/2007 captures corroborate.
    #[test]
    fn room_created_uses_the_server_broadcast_opcode() {
        // docs/net-protocol.md §4b and the live Memoryer push in
        // ~/scratch/p376-wire-probe2.log: 2005 is RoomCreated; 2007 is
        // RoomRemoved. The room-row fix must decode the frame that is
        // actually on the wire.
        assert_eq!(RoomCreated::COMMAND, 2005);
    }

    /// Exe FUN_0055b9a0 (file 0x15b9a0, EV_A `ev_d2fdd795…`) reads i32
    /// number, NUL title, u8 key/mode/lock/min/max, u16 premium, u8 type.
    #[test]
    fn room_created_decodes_the_live_twenty_one_byte_broadcast() {
        // Named decoder #898: `docs/net-protocol.md` §4b opcode `0x07D5`
        // and its 21-byte push; the peer stages the row from this event.
        let body = hex_body("0000000050333736524f4f4d000000000163000000");
        let event = RoomCreated::decode_body(&body).unwrap();
        assert_eq!(event.number, 0);
        assert_eq!(event.title, "P376ROOM");
        assert_eq!(event.min_level, 1);
        assert_eq!(event.max_level, 99);
    }

    /// Exe FUN_0055b9a0 field order and widths (EV_A `ev_d2fdd795…`).
    #[test]
    fn room_created_round_trips() {
        let event = RoomCreated {
            number: 3,
            title: "Lobby".to_owned(),
            key_mode: KeyMode::FiveKeys,
            game_mode: GameMode::Live,
            has_password: false,
            min_level: 0,
            max_level: 99,
            premium: false,
            room_type: 0,
        };
        let frame = decode_frame(&event.encode()).unwrap();
        assert_eq!(frame.id, 2005);
        assert_eq!(RoomCreated::decode_frame(&frame), Ok(event));
    }

    /// seam: strict width guard; exe handler ignores leftover bytes
    /// (EV_A `ev_d2fdd795…`).
    #[test]
    fn room_created_rejects_trailing_bytes() {
        let mut event = RoomCreated {
            number: 3,
            title: String::new(),
            key_mode: KeyMode::ThreeKeys,
            game_mode: GameMode::Normal,
            has_password: false,
            min_level: 0,
            max_level: 0,
            premium: false,
            room_type: 0,
        };
        let mut body = event.encode_body();
        body.push(0xFF);
        assert_eq!(
            RoomCreated::decode_body(&body),
            Err(Error::TrailingBytes(1))
        );
        event.title = "x".to_owned();
    }

    /// OPEN DEVIATION: raw zero-based channel id is claimed from
    /// FUN_0048e280 (file 0x48e2fb); that handler was not re-read this pass
    /// and the 1004 body builder is open (EV_K `ev_0e364d33…` only pins
    /// the 0x3ec send with the channel word). Next step: fresh REA read of
    /// 0x48e280 and the 0x3ec body builder.
    #[test]
    fn channel_login_encodes_gateway_then_raw_channel_id() {
        // Exe FUN_0048e280 emblem handler -> ChannelLogin 1004 carries
        // the raw (zero-based) wire channel_id; the dialog paints
        // channel_id + 1 (docs/channel-fill.md).
        // file 0x48e2fb writes DAT_0076fc38 = param_1 - 0x19201002.
        let login = ChannelLogin {
            gateway_id: 7,
            channel_id: 9,
        };
        assert_eq!(ChannelLogin::COMMAND, 1004);
        assert_eq!(login.encode_body(), vec![7, 0, 9, 0]);
        let decoded = ChannelLogin::decode_body(&login.encode_body()).unwrap();
        assert_eq!(decoded, login);
    }
}

/// Codec guards for the 16 pinned Waiting handlers (`docs/pins/net-b.md`).
/// Every guard is `seam: pure codec with no caller beyond the decode
/// boundary`; the live caller chains belong to the session guards.
#[cfg(test)]
mod waiting_wire_codec_tests {
    use super::*;
    use crate::frame::decode_frame;

    /// Exe FUN_0055b6d0 (file 0x15b6d0, EV_D `ev_dbceb0c0…`) reads the
    /// i32 result then one cap byte only when result == 0.
    #[test]
    fn free_music_status_reads_the_level_cap_only_after_a_zero_result() {
        // seam: pure codec; the 2035 handler is pinned at VA 0x55b6d0.
        let frame = decode_frame(
            &FreeMusicStatusAnswer {
                result: 0,
                level_cap: Some(42),
            }
            .encode(),
        )
        .unwrap();
        assert_eq!(
            FreeMusicStatusAnswer::decode_frame(&frame),
            Ok(FreeMusicStatusAnswer {
                result: 0,
                level_cap: Some(42),
            })
        );
    }

    // seam: pure codec; the handler skips the cap byte when the result
    // word is non-zero (VA 0x55b6d0,
    // ev_2a4a9653505cecfa56fb762db6b71d87fa79a2340ca688f713cca043832fae3d).
    /// Exe FUN_0055b6d0 skips the cap byte on a nonzero result (EV_D
    /// `ev_dbceb0c0…`).
    #[test]
    fn free_music_status_with_a_nonzero_result_carries_no_cap_byte() {
        let frame = decode_frame(
            &FreeMusicStatusAnswer {
                result: -1,
                level_cap: None,
            }
            .encode(),
        )
        .unwrap();
        assert_eq!(
            FreeMusicStatusAnswer::decode_frame(&frame)
                .unwrap()
                .level_cap,
            None
        );
    }

    /// seam: strict width policy; exe FUN_0055b6d0 stops reading after a
    /// nonzero result (EV_D `ev_dbceb0c0…`).
    #[test]
    fn free_music_status_rejects_a_cap_after_a_nonzero_result() {
        // seam: pure codec; an extra byte is not part of the pinned body.
        let mut body = (-1i32).to_le_bytes().to_vec();
        body.push(7);
        assert_eq!(
            FreeMusicStatusAnswer::decode_body(&body),
            Err(Error::TrailingBytes(1))
        );
    }

    /// Exe FUN_0055d700 (file 0x15d700, EV_A `ev_d2fdd795…`) clears
    /// Waiting state only when the result word is zero.
    #[test]
    fn exit_waiting_answer_keeps_a_nonzero_result_without_clearing() {
        // seam: pure codec; the 3006 handler gates its reset on zero.
        let answer = ExitWaitingAnswer {
            result: 3,
            tail: vec![],
        };
        let frame = decode_frame(&answer.encode()).unwrap();
        assert_eq!(ExitWaitingAnswer::decode_frame(&frame), Ok(answer));
    }

    /// Exe FUN_0055f630 result-0 arm calls FUN_00541440 (VA 0x541440,
    /// fresh batch EV_QA `ev_d1cd9c25…`) which reads a second 4-byte word
    /// into slot +0x2178; a 4-byte result-0 body is short.
    #[test]
    fn start_answer_accepts_the_live_eight_byte_success_body() {
        // #1183, live wire 2026-11-30 14:05:17 +08:00: S2C 4011
        // `len=8 hex=0000000000000000`.
        let frame = decode_frame(&encode_frame(4011, &[0u8; 8])).unwrap();
        assert_eq!(
            StartGameAnswer::decode_frame(&frame),
            Ok(StartGameAnswer { result: 0 })
        );
        assert_eq!(
            StartGameAnswer::decode_body(&[0, 0, 0, 0]),
            Err(Error::TruncatedMessage { need: 8, have: 4 })
        );
    }

    /// Exe FUN_0055f630 reads the i32 result word (EV_B
    /// `ev_792c43be…`); result 4 posts the server-info refusal caption.
    #[test]
    fn start_answer_reads_the_live_four_byte_generic_error_body() {
        // #1183, live wire 2026-11-30 14:05:17 +08:00: the second START
        // met an already-Playing room and S2C 4011 carried `04000000`.
        // The nullable skills-seed field is absent on error answers.
        let frame = decode_frame(&encode_frame(4011, &[4, 0, 0, 0])).unwrap();
        assert_eq!(
            StartGameAnswer::decode_frame(&frame),
            Ok(StartGameAnswer { result: 4 })
        );
    }

    /// Exe FUN_0055f630 has refusal arms for results 1..4 (EV_B
    /// `ev_792c43be…`); codec round trip over result 2.
    #[test]
    fn start_game_answer_decodes_each_pinned_refusal_code() {
        // seam: pure codec; result 1..4 and a state mismatch select
        // captions in the 4011 handler (VA 0x55f630).
        let answer = StartGameAnswer { result: 2 };
        let frame = decode_frame(&answer.encode()).unwrap();
        assert_eq!(StartGameAnswer::decode_frame(&frame), Ok(answer));
    }

    // seam: pure codec; both handlers read no body field (3010 VA
    // 0x55e2f0 ev_e91089f51d6c959161da81f01b5c1d6f51f00bfe10c69998b9629b659941cce8;
    // 3014 VA 0x55f210 ev_5d9c48f9d8fe27887b34e15b4bc11ec313a9527b93b07a15b70db96c178672ee).
    /// Exe FUN_0055e2f0 (3010) and FUN_0055f210 (3014) read no packet
    /// field (EV_A `ev_d2fdd795…`).
    #[test]
    fn room_closed_and_disappeared_events_carry_no_fields() {
        assert_eq!(
            RoomClosedNotice::decode_body(&[]),
            Ok(RoomClosedNotice { tail: vec![] })
        );
        assert_eq!(
            RoomDisappearedNotice::decode_body(&[]),
            Ok(RoomDisappearedNotice { tail: vec![] })
        );
    }

    /// Exe FUN_0055e2f0 reads no body (EV_A `ev_d2fdd795…`), so bytes
    /// stay opaque.
    #[test]
    fn room_closed_event_carries_an_invented_body() {
        // seam: pure codec; 3010 handler reads no body, so trailing bytes
        // stay opaque.
        assert_eq!(
            RoomClosedNotice::decode_body(&[1]),
            Ok(RoomClosedNotice { tail: vec![1] })
        );
    }

    /// Exe FUN_0055f3f0 (file 0x15f3f0, EV_B `ev_792c43be…`) reads one
    /// seat byte and forwards only when it is below 8.
    #[test]
    fn music_pick_echo_accepts_only_seats_below_eight() {
        // seam: pure codec; the 4005 handler guards slot < 8.
        let frame = decode_frame(
            &SetRoomMusicEcho {
                member_id: 2,
                tail: vec![],
            }
            .encode(),
        )
        .unwrap();
        assert_eq!(
            SetRoomMusicEcho::decode_frame(&frame),
            Ok(SetRoomMusicEcho {
                member_id: 2,
                tail: vec![]
            })
        );
        assert!(SetRoomMusicEcho::decode_body(&[8]).is_err());
    }

    /// Exe FUN_0055f950 (file 0x15f950, EV_B `ev_792c43be…`) reads seat
    /// byte then state byte.
    #[test]
    fn music_loaded_pairs_a_seat_with_its_state_byte() {
        // seam: pure codec; the 4013 handler reads exactly two bytes.
        let frame = decode_frame(
            &MusicLoaded {
                member_id: 3,
                state: 4,
            }
            .encode(),
        )
        .unwrap();
        assert_eq!(
            MusicLoaded::decode_frame(&frame),
            Ok(MusicLoaded {
                member_id: 3,
                state: 4,
            })
        );
    }

    /// Exe FUN_00560960 (file 0x160960, EV_C `ev_23cfe671…`) reads one
    /// member byte then calls helpers reading +0x2130 and +0x217c one
    /// byte each (EV_F `ev_85b5c26e…`).
    #[test]
    fn member_state_changed_guards_the_three_byte_state_body() {
        // seam: pure codec; the 4026 handler reads the member plus two
        // state bytes (docs/pins/net-b.md addendum).
        let change = MemberStateChanged {
            member_id: 5,
            playing_state: 1,
            music_state: 4,
        };
        let frame = decode_frame(&change.encode()).unwrap();
        assert_eq!(MemberStateChanged::decode_frame(&frame), Ok(change));
        assert!(MemberStateChanged::decode_body(&[5, 1]).is_err());
        assert!(MemberStateChanged::decode_body(&[5, 1, 4, 0]).is_err());
        assert!(MemberStateChanged::decode_body(&[9, 1, 4]).is_err());
    }

    /// Exe FUN_00560160 (file 0x160160, EV_D `ev_dbceb0c0…`) reads one
    /// seat byte and guards it below 8; later bytes stay opaque.
    #[test]
    fn exit_playing_answer_decodes_the_seat_byte_and_carries_the_tail() {
        // seam: pure codec; the 4022 handler (`0x560160`) reads only the
        // seat byte, so any trailing bytes stay opaque and no width is
        // required (see #1183 for the strict-width regression class).
        let short = ExitPlayingAnswer::decode_body(&[3]).unwrap();
        assert_eq!(short.member_id, 3);
        assert!(short.tail.is_empty());
        let wide = ExitPlayingAnswer::decode_body(&[3, 7, 8, 9]).unwrap();
        assert_eq!(wide.member_id, 3);
        assert_eq!(wide.tail, vec![7, 8, 9]);
        assert!(ExitPlayingAnswer::decode_body(&[]).is_err());
        assert!(ExitPlayingAnswer::decode_body(&[8]).is_err());
    }

    /// Exe FUN_0055d700 (file 0x15d700, EV_A `ev_d2fdd795…`) reads one
    /// i32 result word; tail is opaque.
    #[test]
    fn exit_waiting_answer_decodes_result_and_carries_tail() {
        // seam: pure codec; 3006 handler (`0x55d700`) reads only the
        // result word via FUN_00555d20(&local,4).
        let short = ExitWaitingAnswer::decode_body(&[0, 0, 0, 0]).unwrap();
        assert_eq!(short.result, 0);
        assert!(short.tail.is_empty());
        let wide = ExitWaitingAnswer::decode_body(&[0, 0, 0, 0, 7, 8, 9]).unwrap();
        assert_eq!(wide.result, 0);
        assert_eq!(wide.tail, vec![7, 8, 9]);
        assert!(ExitWaitingAnswer::decode_body(&[0, 0, 0]).is_err());
    }

    /// Exe FUN_0055e2f0 reads no body field (EV_A `ev_d2fdd795…`).
    #[test]
    fn room_closed_notice_carries_trailing_bytes() {
        // seam: pure codec; 3010 handler (`0x55e2f0`) reads no body.
        let empty = RoomClosedNotice::decode_body(&[]).unwrap();
        assert!(empty.tail.is_empty());
        let wide = RoomClosedNotice::decode_body(&[1, 2, 3]).unwrap();
        assert_eq!(wide.tail, vec![1, 2, 3]);
    }

    /// Exe FUN_0055f210 reads no body field (EV_A `ev_d2fdd795…`).
    #[test]
    fn room_disappeared_notice_carries_trailing_bytes() {
        // seam: pure codec; 3014 handler (`0x55f210`) reads no body.
        let empty = RoomDisappearedNotice::decode_body(&[]).unwrap();
        assert!(empty.tail.is_empty());
        let wide = RoomDisappearedNotice::decode_body(&[4, 5]).unwrap();
        assert_eq!(wide.tail, vec![4, 5]);
    }

    /// Exe FUN_0055f3f0 reads one seat byte guarded below 8 (EV_B
    /// `ev_792c43be…`); tail opaque.
    #[test]
    fn set_room_music_echo_decodes_seat_and_carries_tail() {
        // seam: pure codec; 4005 handler (`0x55f3f0`) reads one seat byte.
        let short = SetRoomMusicEcho::decode_body(&[2]).unwrap();
        assert_eq!(short.member_id, 2);
        assert!(short.tail.is_empty());
        let wide = SetRoomMusicEcho::decode_body(&[2, 9, 9]).unwrap();
        assert_eq!(wide.member_id, 2);
        assert_eq!(wide.tail, vec![9, 9]);
        assert!(SetRoomMusicEcho::decode_body(&[]).is_err());
        assert!(SetRoomMusicEcho::decode_body(&[8]).is_err());
    }

    /// Exe FUN_00560a00 (file 0x160a00, EV_C `ev_23cfe671…`) reads a
    /// 4-byte value then one member byte; no guard.
    #[test]
    fn waiting_value_member_event_decodes_and_carries_tail() {
        // seam: pure codec; 4028 handler (`0x560a00`) reads 4+1 bytes.
        let exact = WaitingValueMemberEvent::decode_body(&[1, 0, 0, 0, 2]).unwrap();
        assert_eq!(exact.value, 1);
        assert_eq!(exact.member_id, 2);
        assert!(exact.tail.is_empty());
        let wide = WaitingValueMemberEvent::decode_body(&[1, 0, 0, 0, 2, 7]).unwrap();
        assert_eq!(wide.tail, vec![7]);
        assert!(WaitingValueMemberEvent::decode_body(&[1, 0, 0, 0]).is_err());
    }

    /// Exe FUN_00563880 (file 0x163880, EV_D `ev_dbceb0c0…`) reads the
    /// seat byte then FUN_00540db0 (EV_F `ev_85b5c26e…`) count i32 +
    /// u16 words split low 12 / high 4.
    #[test]
    fn sync_member_music_list_splits_each_word_and_guards_the_seat() {
        // seam: pure codec; the 5027 handler (`0x563880`) reads a seat
        // byte then a counted list of 16-bit words through `0x540db0`.
        let list = SyncMemberMusicList {
            member_id: 2,
            entries: vec![
                MemberMusicListEntry {
                    music_id: 757,
                    high_nibble: 0,
                },
                MemberMusicListEntry {
                    music_id: 0x2F5,
                    high_nibble: 0xF,
                },
            ],
        };
        let frame = decode_frame(&list.encode()).unwrap();
        assert_eq!(SyncMemberMusicList::decode_frame(&frame), Ok(list));
        assert!(SyncMemberMusicList::decode_body(&[8, 0, 0, 0, 0]).is_err());
        assert!(SyncMemberMusicList::decode_body(&[1, 1, 0, 0, 0]).is_err());
    }

    /// Exe FUN_0055ff00 (file 0x15ff00, EV_C `ev_23cfe671…`, EV_QA
    /// `ev_d1cd9c25…`): signed count, rows of u8 member + i32 value.
    /// In-range value-1 rows read the 40-byte record (FUN_005411a0) plus
    /// one state byte (1+4+40+1 = 46 B); member >= 8 rows read the
    /// 40-byte record only (1+4+40 = 45 B, no state byte); all other rows
    /// end after the value word (5 B).
    #[test]
    fn counted_waiting_rows_read_the_record_and_state_only_on_value_one() {
        let rows = WaitingMemberRows {
            rows: vec![
                WaitingMemberRow {
                    member_id: 1,
                    value: 1,
                    state: Some(4),
                },
                WaitingMemberRow {
                    member_id: 2,
                    value: 2,
                    state: None,
                },
                WaitingMemberRow {
                    member_id: 8,
                    value: 0,
                    state: None,
                },
            ],
        };
        let body = rows.encode_body();
        // head 4 + row1 (1+4+40+1) + row2 (1+4) + row3 (1+4+40)
        assert_eq!(body.len(), 4 + 46 + 5 + 45);
        assert_eq!(&body[4..5], &[1]);
        assert_eq!(&body[5..9], &[1, 0, 0, 0]);
        assert_eq!(&body[49..50], &[4]);
        assert_eq!(&body[50..51], &[2]);
        assert_eq!(&body[51..55], &[2, 0, 0, 0]);
        assert_eq!(&body[55..56], &[8]);
        assert_eq!(&body[56..60], &[0, 0, 0, 0]);
        let frame = decode_frame(&rows.encode()).unwrap();
        assert_eq!(WaitingMemberRows::decode_frame(&frame), Ok(rows));
    }

    /// Exe FUN_00560a00 has no member bounds guard (EV_C
    /// `ev_23cfe671…`).
    #[test]
    fn waiting_value_member_event_keeps_an_unchecked_member_byte() {
        // seam: pure codec; the 4028 handler has no bounds check.
        let event = WaitingValueMemberEvent {
            value: 0x1234_5678,
            member_id: 6,
            tail: vec![],
        };
        let frame = decode_frame(&event.encode()).unwrap();
        assert_eq!(WaitingValueMemberEvent::decode_frame(&frame), Ok(event));
    }

    /// Exe FUN_005602a0 (4024) / FUN_00560600 (4058) read u32 count,
    /// u32 ids, u32 value, u8 member (EV_C `ev_23cfe671…`).
    #[test]
    fn skill_lists_round_trip_their_counted_ids_and_seat_value() {
        // seam: pure codec; 4024 and 4058 share the pinned shape.
        let first = WaitingSkillChanged {
            item_ids: vec![0x11, 0x8000_0012],
            value: 7,
            member_id: 1,
        };
        let extended = WaitingSkillExChanged {
            item_ids: vec![0x21],
            value: 9,
            member_id: 2,
        };
        let first_frame = decode_frame(&first.encode()).unwrap();
        let extended_frame = decode_frame(&extended.encode()).unwrap();
        assert_eq!(
            WaitingSkillChanged::decode_frame(&first_frame)
                .unwrap()
                .item_ids,
            first.item_ids
        );
        assert_eq!(
            WaitingSkillExChanged::decode_frame(&extended_frame)
                .unwrap()
                .value,
            9
        );
    }

    /// Exe FUN_0055ca00 (file 0x15ca00, EV_A `ev_d2fdd795…`) reads two
    /// NUL strings, five raw bytes, then one u16 flag word.
    #[test]
    fn key_mode_descriptor_3001_round_trips_the_pinned_body_shape() {
        // seam: pure codec; 0x55ca00 is a wire parser with no UI caller
        // beyond the decode hand-off.
        let change = KeyModeDescriptorChanged {
            first_string: "room".to_owned(),
            second_string: "song".to_owned(),
            flag_bytes: [0x11, 0x22, 0x33, 0x44, 0x55],
            member_word_flag: 0xABCD,
        };
        let expected = [
            b'r', b'o', b'o', b'm', 0x00, b's', b'o', b'n', b'g', 0x00, 0x11, 0x22, 0x33, 0x44,
            0x55, 0xCD, 0xAB,
        ];
        assert_eq!(change.encode_body(), expected);
        assert_eq!(KeyModeDescriptorChanged::decode_body(&expected), Ok(change));
    }

    /// seam: strict u16 flag width guard; exe reader anchor EV_A
    /// `ev_d2fdd795…`.
    #[test]
    fn key_mode_descriptor_3001_rejects_a_truncated_flag_word() {
        // seam: pure codec; the reader must not invent the second byte.
        let body = [b'r', 0x00, b's', 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0xCD];
        assert!(matches!(
            KeyModeDescriptorChanged::decode_body(&body),
            Err(Error::TruncatedMessage { .. })
        ));
    }

    /// seam: strict width guard; exe handler reads fixed fields and
    /// ignores tail (EV_A `ev_d2fdd795…`).
    #[test]
    fn key_mode_descriptor_3001_rejects_trailing_bytes() {
        // seam: pure codec; the exe reads exactly one u16 flag word.
        let body = [
            b'r', 0x00, b's', 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0xCD, 0xAB, 0x00,
        ];
        assert_eq!(
            KeyModeDescriptorChanged::decode_body(&body),
            Err(Error::TrailingBytes(1))
        );
    }

    /// seam: frame-id guard in the codec; dispatch anchor EV_ID
    /// `ev_ae7bfbe6…`.
    #[test]
    fn key_mode_descriptor_3001_rejects_a_foreign_command() {
        // seam: pure codec; the frame id check belongs to the codec.
        let frame = decode_frame(&GetChannelList.encode()).unwrap();
        assert_eq!(
            KeyModeDescriptorChanged::decode_frame(&frame),
            Err(Error::UnknownCommand(1002))
        );
    }
}

/// Guards for the six backlog-row-4 wire bodies. Each comment names the
/// handler entry and the REA batch that supplied the field widths.
#[cfg(test)]
mod row_four_wire_codec_tests {
    use super::*;
    use crate::{JoinRoomResponse, WaitingMusicChanged};

    /// Exe FUN_0055cad0 (file 0x15cad0, EV_A `ev_d2fdd795…`) reads the
    /// i32 result first; only the zero arm reads room fields.
    #[test]
    fn join_response_3003_reads_a_result_word_before_the_room() {
        // FUN_0055cad0 file `0x15cad0`, REA
        // `ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`:
        // the first read is an i32 result; only the zero arm reads the
        // joined-room fields.
        let answer = JoinRoomResponse::decode_body(&[0, 0, 0, 0]).unwrap();
        assert_eq!(answer.result_code, 0);
        assert_eq!(answer.room, None);
        assert!(JoinRoomResponse::decode_body(&[0, 0, 0]).is_err());
    }

    /// Exe FUN_0055d700 (file 0x15d700, EV_A `ev_d2fdd795…`) reads one
    /// i32 result word only.
    #[test]
    fn exit_waiting_3006_reads_one_result_word_and_tolerates_a_tail() {
        // FUN_0055d700 file `0x15d700`, REA
        // `ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`:
        // one four-byte packet-reader copy; zero clears Waiting state.
        assert_eq!(EXIT_WAITING_RESULT_BODY_LEN, 4);
        let answer = ExitWaitingAnswer::decode_body(&[3, 0, 0, 0, 7]).unwrap();
        assert_eq!(answer.result, 3);
        assert_eq!(answer.tail, vec![7]);
        assert!(matches!(
            ExitWaitingAnswer::decode_body(&[0, 0, 0]),
            Err(Error::TruncatedMessage { .. })
        ));
    }

    /// Exe FUN_0055e2f0 (file 0x15e2f0, EV_A `ev_d2fdd795…`) makes no
    /// packet-reader call; captions come from globals.
    #[test]
    fn room_closed_3010_carries_bytes_the_handler_never_reads() {
        // FUN_0055e2f0 file `0x15e2f0`, REA
        // `ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`:
        // no packet-reader call; the caption is chosen from globals.
        let notice = RoomClosedNotice::decode_body(&[1, 2, 3]).unwrap();
        assert_eq!(notice.tail, vec![1, 2, 3]);
        assert_eq!(RoomClosedNotice::COMMAND, 3010);
    }

    /// Exe FUN_0055f210 (file 0x15f210, EV_A `ev_d2fdd795…`) makes no
    /// packet-reader call; one fixed caption follows seat cleanup.
    #[test]
    fn room_disappeared_3014_carries_bytes_the_handler_never_reads() {
        // FUN_0055f210 file `0x15f210`, REA
        // `ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`:
        // no packet-reader call; one fixed caption follows seat cleanup.
        let notice = RoomDisappearedNotice::decode_body(&[4, 5]).unwrap();
        assert_eq!(notice.tail, vec![4, 5]);
        assert_eq!(RoomDisappearedNotice::COMMAND, 3014);
    }

    /// Exe FUN_0055f2d0 (file 0x15f2d0, EV_B `ev_792c43be…`) reads u16
    /// music id, u8 difficulty, u8 speed.
    #[test]
    fn waiting_music_changed_4001_reads_id_difficulty_then_speed() {
        // FUN_0055f2d0 file `0x15f2d0`, REA
        // `ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`:
        // u16 id -> staged song 0x7789d8, u8 difficulty -> 0x7789e7,
        // u8 speed -> the per-room music setter.
        let event = WaitingMusicChanged::decode_body(&[0xF5, 0x02, 0x02, 0x05, 9]).unwrap();
        assert_eq!((event.music_id, event.difficulty, event.speed), (757, 2, 5));
        assert_eq!(event.tail, vec![9]);
        assert!(WaitingMusicChanged::decode_body(&[0xF5, 0x02, 0x02]).is_err());
    }

    /// Exe FUN_0055f3f0 (file 0x15f3f0, EV_B `ev_792c43be…`) reads one
    /// seat byte and forwards only when below 8.
    #[test]
    fn room_music_echo_4005_reads_one_seat_byte_below_eight() {
        // FUN_0055f3f0 file `0x15f3f0`, REA
        // `ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`:
        // one packet-reader byte, guard `< 8`, then a per-seat setter.
        assert_eq!(SET_ROOM_MUSIC_ECHO_BODY_LEN, 1);
        let echo = SetRoomMusicEcho::decode_body(&[2, 9]).unwrap();
        assert_eq!(echo.member_id, 2);
        assert_eq!(echo.tail, vec![9]);
        assert!(SetRoomMusicEcho::decode_body(&[8]).is_err());
    }

    /// Exe FUN_005602a0 (file 0x1602a0, EV_C `ev_23cfe671…`) reads u32
    /// count, that many u32 ids, u32 value, u8 member.
    #[test]
    fn waiting_skill_4024_pins_counted_u32_ids_value_and_member() {
        // FUN_005602a0 file `0x1602a0`, REA
        // `ev_a084750239d3e36402e9c375f8a9e14dbeefb436116e401de0b2da2cacd943c7`:
        // one u32 count, that many u32 ids, then a u32 value and a u8 member.
        // The high flag bit is part of the raw id, not a decoded width.
        let body = [
            2, 0, 0, 0, 0x12, 0, 0, 0, 0x92, 0, 0, 0x80, 0x78, 0x56, 0x34, 0x12, 3, 0xaa,
        ];
        let event = WaitingSkillChanged::decode_body(&body).unwrap();
        assert_eq!(event.item_ids, vec![0x12, 0x8000_0092]);
        assert_eq!(event.value, 0x1234_5678);
        assert_eq!(event.member_id, 3);
        assert_eq!(WaitingSkillChanged::COMMAND, 4024);
        assert!(matches!(
            WaitingSkillChanged::decode_body(&body[..body.len() - 2]),
            Err(Error::TruncatedMessage { .. })
        ));
    }

    /// Exe FUN_00560600 (file 0x160600, EV_C `ev_23cfe671…`) reads the
    /// same widths as 4024 and stops after the member byte.
    #[test]
    fn waiting_skill_4058_tolerates_bytes_after_the_member_byte() {
        // FUN_00560600 file `0x160600`, REA
        // `ev_a084750239d3e36402e9c375f8a9e14dbeefb436116e401de0b2da2cacd943c7`:
        // the handler stops after the member byte; a longer packet reader
        // body is legal because no later field is read. The two handlers
        // differ only in the trailing UI event, not in these widths.
        let body = [0, 0, 0, 0, 7, 0, 0, 0, 2, 9, 10];
        let event = WaitingSkillExChanged::decode_body(&body).unwrap();
        assert_eq!(event.item_ids, Vec::<u32>::new());
        assert_eq!(event.value, 7);
        assert_eq!(event.member_id, 2);
        assert_eq!(WaitingSkillExChanged::COMMAND, 4058);
        assert!(WaitingSkillExChanged::decode_body(&body[..8]).is_err());
    }
}
