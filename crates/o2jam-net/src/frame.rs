//! Length-framed `CPacket_Str` messages.
//!
//! Wire layout: `[u16 len][u16 id][body...]`, all little-endian.
//! `len` is the TOTAL frame length including the length field
//! itself (so an empty body frames as `04 00 <id>`). The exe pins
//! id-at-offset-2 (`FUN_005a0550` file `0x1a0550`); the
//! length-includes-prefix semantics are server-verified — Encore's
//! `SizePrefixedMessageFramer` writes `payload + prefix` and reads
//! `size - prefix`, and a live Memoryer gateway hung waiting for
//! the 2 bytes our old after-header lengths omitted.

use super::error::Error;

/// Byte offset of the command id inside a frame (exe-verified).
pub const ID_OFFSET: usize = 2;
/// Header size: length field + command id.
pub const HEADER_LEN: usize = 4;

/// One framed message: command id plus raw payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// Command id (see [`crate::command`]).
    pub id: u16,
    /// Bytes after the 4-byte header.
    pub payload: Vec<u8>,
}

/// Serialize id + body into a length-prefixed frame.
#[must_use]
pub fn encode_frame(id: u16, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER_LEN + body.len());
    let len = (HEADER_LEN + body.len()) as u16;
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&id.to_le_bytes());
    out.extend_from_slice(body);
    out
}

/// Parse exactly one frame; rejects trailing bytes.
///
/// # Errors
///
/// Truncation, short lengths, and trailing bytes after the frame.
pub fn decode_frame(buffer: &[u8]) -> Result<Frame, Error> {
    let (frame, consumed) = split_frame(buffer)?;
    if consumed != buffer.len() {
        return Err(Error::TrailingBytes(buffer.len() - consumed));
    }
    Ok(frame)
}

/// Parse the first frame, reporting bytes consumed so a caller can
/// advance over concatenated frames.
fn split_frame(buffer: &[u8]) -> Result<(Frame, usize), Error> {
    if buffer.len() < HEADER_LEN {
        return Err(Error::TruncatedHeader {
            need: HEADER_LEN,
            have: buffer.len(),
        });
    }
    let len = u16::from_le_bytes([buffer[0], buffer[1]]) as usize;
    if len < HEADER_LEN {
        return Err(Error::MissingCommand(len));
    }
    let total = len;
    if buffer.len() < total {
        return Err(Error::TruncatedBody {
            need: total,
            have: buffer.len(),
        });
    }
    let id = u16::from_le_bytes([buffer[ID_OFFSET], buffer[ID_OFFSET + 1]]);
    Ok((
        Frame {
            id,
            payload: buffer[HEADER_LEN..total].to_vec(),
        },
        total,
    ))
}

/// Incremental TCP splitter: feed arbitrary chunks, drain frames.
#[derive(Debug, Default)]
pub struct FrameSplitter {
    buffer: Vec<u8>,
}

impl FrameSplitter {
    /// Buffer another TCP chunk, returning each completed frame.
    ///
    /// Errors on a malformed length and drops the buffer, since
    /// resync is impossible without more protocol knowledge.
    ///
    /// # Errors
    ///
    /// `Error::MissingCommand` on a malformed length (buffer dropped).
    pub fn push_bytes(&mut self, chunk: &[u8]) -> Result<Vec<Frame>, Error> {
        self.buffer.extend_from_slice(chunk);
        let mut frames = Vec::new();
        loop {
            if self.buffer.len() < HEADER_LEN {
                return Ok(frames);
            }
            let len = u16::from_le_bytes([self.buffer[0], self.buffer[1]]) as usize;
            if len < HEADER_LEN {
                self.buffer.clear();
                return Err(Error::MissingCommand(len));
            }
            let total = len;
            if self.buffer.len() < total {
                return Ok(frames);
            }
            let (frame, _) = split_frame(&self.buffer)?;
            self.buffer.drain(..total);
            frames.push(frame);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Exe `CPacket_Str::SetID` (VA `0x5a0550`, EV_HDR `ev_8882cfbf…`)
    /// writes the word at packet offset 2; `Reset`/`Insert` update the
    /// length word (EV_I `ev_40876a97…`, EV_J `ev_5e38b195…`).
    #[test]
    fn encodes_id_at_offset_two_little_endian() {
        let bytes = encode_frame(1004, &[0x01, 0x00]);
        assert_eq!(bytes, vec![0x06, 0x00, 0xEC, 0x03, 0x01, 0x00]);
    }

    /// Exe `Reset` sets length 4 (EV_I `ev_40876a97…`) and `Insert` adds
    /// appended bytes (EV_J `ev_5e38b195…`), so an empty body frames as
    /// four bytes; seam: pure frame codec.
    #[test]
    fn round_trips_empty_body() {
        let bytes = encode_frame(1002, &[]);
        assert_eq!(bytes, vec![0x04, 0x00, 0xEA, 0x03]);
        assert_eq!(
            decode_frame(&bytes),
            Ok(Frame {
                id: 1002,
                payload: vec![]
            })
        );
    }

    /// seam: strict framer guard, no exe read for a short prefix; wire
    /// anchors EV_HDR `ev_8882cfbf…`.
    #[test]
    fn rejects_truncated_header() {
        assert_eq!(
            decode_frame(&[0x06, 0x00, 0xEC]),
            Err(Error::TruncatedHeader { need: 4, have: 3 })
        );
    }

    /// seam: strict framer guard, no exe read for a short body; wire
    /// anchors EV_HDR `ev_8882cfbf…`.
    #[test]
    fn rejects_truncated_body() {
        assert_eq!(
            decode_frame(&[0x06, 0x00, 0xEC, 0x03, 0x01]),
            Err(Error::TruncatedBody { need: 6, have: 5 })
        );
    }

    /// seam: strict framer guard, no exe read for lengths below the
    /// header; header anchor EV_HDR `ev_8882cfbf…`.
    #[test]
    fn rejects_length_without_command() {
        assert_eq!(
            decode_frame(&[0x01, 0x00, 0x00, 0x00]),
            Err(Error::MissingCommand(1))
        );
    }

    /// seam: strict one-frame decoder, no exe counterpart; header anchor
    /// EV_HDR `ev_8882cfbf…`.
    #[test]
    fn rejects_trailing_bytes() {
        let mut bytes = encode_frame(1002, &[]);
        bytes.push(0xFF);
        assert_eq!(decode_frame(&bytes), Err(Error::TrailingBytes(1)));
    }

    /// seam: TCP chunk splitter, transport helper; framing anchor EV_I
    /// `ev_40876a97…` (length includes the 4-byte header).
    #[test]
    fn splitter_holds_partial_frame() {
        let mut splitter = FrameSplitter::default();
        let bytes = encode_frame(1004, &[0x01, 0x00, 0x02, 0x00]);
        assert_eq!(splitter.push_bytes(&bytes[..3]), Ok(vec![]));
        let frames = splitter.push_bytes(&bytes[3..]).unwrap();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].id, 1004);
    }

    /// seam: TCP chunk splitter, transport helper; framing anchor EV_I
    /// `ev_40876a97…` (length includes the 4-byte header).
    #[test]
    fn splitter_yields_multiple_frames_in_one_feed() {
        let mut splitter = FrameSplitter::default();
        let mut bytes = encode_frame(1002, &[]);
        bytes.extend_from_slice(&encode_frame(6001, &[]));
        let frames = splitter.push_bytes(&bytes).unwrap();
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].id, 1002);
        assert_eq!(frames[1].id, 6001);
    }
}
