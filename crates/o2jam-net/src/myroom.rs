//! MyRoom short-answer codecs (5014, 5035, 5037, 5039).
//!
//! Layouts come from the EXE receive handlers in `OTwo.exe` 7.55
//! (sha256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`).
//! REA 6.10.1 / Ghidra 12.2 `decompile_all` batch
//! `ev_2fe45dc9545ad3c897a2c8cf7cb355febc4ded0c1a51ce82bf28209ecaa1912e`
//! and the named handler pins in `docs/pins/net-c1.md`.
//! Each codec decodes only the words its handler reads: a longer
//! wire body is tolerated, a short one is rejected.

use super::error::Error;
use super::message::WireMessage;
use super::reader::Reader;

/// 5014 point-sync answer. The handler at VA `0x562e40` (file
/// `0x162e40`) reads one `i32` at body `+0` into the shared point slot
/// and forwards a UI notice only while the session flag is set; the
/// flag is runtime state, not a wire field. It reads no second word.
/// Evidence: `ev_2fe45dc9545ad3c897a2c8cf7cb355febc4ded0c1a51ce82bf28209ecaa1912e`,
/// `docs/pins/net-c1.md` entry for `0x562e40`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointSyncResponse {
    /// Distribution-point word staged at `0x768b4c`.
    pub point: i32,
}

impl WireMessage for PointSyncResponse {
    const COMMAND: u16 = 5014;

    fn encode_body(&self) -> Vec<u8> {
        self.point.to_le_bytes().to_vec()
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let mut reader = Reader::new(body);
        let point = reader.read_i32()?;
        Ok(Self { point })
    }
}

/// 5035 penalty-reset answer. The handler at VA `0x563a20` (file
/// `0x163a20`) reads one `i32` at body `+0` and forwards it to the UI
/// queue without reading any other field. Evidence: the batch above,
/// `docs/pins/net-c1.md` entry for `0x563a20`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PenaltyResetResponse {
    /// Code selected by the later notice consumer (`0` or `-98`).
    pub result: i32,
}

impl WireMessage for PenaltyResetResponse {
    const COMMAND: u16 = 5035;

    fn encode_body(&self) -> Vec<u8> {
        self.result.to_le_bytes().to_vec()
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let mut reader = Reader::new(body);
        let result = reader.read_i32()?;
        Ok(Self { result })
    }
}

/// 5037 bag-expansion answer. The handler at VA `0x563a60` (file
/// `0x163a60`) reads an `i32` verdict at `+0`; only verdict zero reads
/// a second `i32` at `+4` and grows the bag by it. Every other word
/// in the body is ignored. Evidence: the batch above,
/// `docs/pins/net-c1.md` entry for `0x563a60`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BagExpansionResponse {
    /// Verdict word at `+0`; zero means the bag grew.
    pub result: i32,
    /// Requested slot count at `+4`, present only for a zero verdict.
    pub after: Option<i32>,
}

impl WireMessage for BagExpansionResponse {
    const COMMAND: u16 = 5037;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = self.result.to_le_bytes().to_vec();
        if let Some(after) = self.after {
            body.extend_from_slice(&after.to_le_bytes());
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let mut reader = Reader::new(body);
        let result = reader.read_i32()?;
        let after = if result == 0 {
            Some(reader.read_i32()?)
        } else {
            None
        };
        Ok(Self { result, after })
    }
}

/// One 5039 restock pair: two `i32` words, item id then quantity.
/// The handler at VA `0x563b20` (file `0x163b20`) forwards only the
/// low 16 bits of the quantity (`movzx cx`, file `0x163bd8`) after
/// validating the item id; a rejected id still consumes both words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestockPair {
    /// Item id looked up by the handler at file `0x163bc4`.
    pub item_id: i32,
    /// Full wire quantity word.
    pub quantity: i32,
}

impl RestockPair {
    /// Quantity the handler actually forwards (its low 16 bits).
    #[must_use]
    pub fn applied_quantity(&self) -> u16 {
        u16::try_from(self.quantity & 0xffff).unwrap_or_default()
    }
}

/// 5039 bag-sort answer. The handler at VA `0x563b20` (file
/// `0x163b20`) reads an `i32` verdict at `+0`. Verdict zero then reads
/// a signed `i32` bag-id count and that many `i32` ids. After that
/// branch it always reads an unsigned `u32` restock count and that
/// many [`RestockPair`]s. No final verdict or length word follows.
/// Evidence: `ev_2fe45dc9545ad3c897a2c8cf7cb355febc4ded0c1a51ce82bf28209ecaa1912e`,
/// `docs/pins/net-c1.md` entry for `0x563b20`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BagSortResponse {
    /// Verdict word at `+0`, also posted to the UI queue.
    pub result: i32,
    /// Bag ids read only for a zero verdict; empty otherwise.
    pub bag_slots: Vec<i32>,
    /// Restock pairs read after the verdict branch.
    pub restock: Vec<RestockPair>,
}

impl WireMessage for BagSortResponse {
    const COMMAND: u16 = 5039;

    fn encode_body(&self) -> Vec<u8> {
        let mut body = self.result.to_le_bytes().to_vec();
        if self.result == 0 {
            let count = i32::try_from(self.bag_slots.len()).unwrap_or(i32::MAX);
            body.extend_from_slice(&count.to_le_bytes());
            for slot in &self.bag_slots {
                body.extend_from_slice(&slot.to_le_bytes());
            }
        }
        let count = u32::try_from(self.restock.len()).unwrap_or(u32::MAX);
        body.extend_from_slice(&count.to_le_bytes());
        for pair in &self.restock {
            body.extend_from_slice(&pair.item_id.to_le_bytes());
            body.extend_from_slice(&pair.quantity.to_le_bytes());
        }
        body
    }

    fn decode_body(body: &[u8]) -> Result<Self, Error> {
        let mut reader = Reader::new(body);
        let result = reader.read_i32()?;
        // A negative signed count makes the exe's slot loop run zero
        // times; match that instead of inventing an error path.
        let slot_count = if result == 0 {
            usize::try_from(reader.read_i32()?).unwrap_or_default()
        } else {
            0
        };
        let mut bag_slots = Vec::new();
        for _ in 0..slot_count {
            bag_slots.push(reader.read_i32()?);
        }
        let pair_count = reader.read_u32()?;
        let mut restock = Vec::new();
        for _ in 0..pair_count {
            let item_id = reader.read_i32()?;
            let quantity = reader.read_i32()?;
            restock.push(RestockPair { item_id, quantity });
        }
        Ok(Self {
            result,
            bag_slots,
            restock,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Error;
    use crate::frame::decode_frame;

    fn word(value: i32) -> [u8; 4] {
        value.to_le_bytes()
    }

    // Exe `FUN_00562e40` (file `0x162e40`), ev_585f45be; seam: codec contract (exe memcpy has no bounds check).
    #[test]
    fn point_sync_reads_the_one_word_the_5014_handler_reads() {
        // Handler VA `0x562e40`, file `0x162e40`: one i32 into the
        // shared point slot, then a gated UI post. Census row 5014.
        let mut body = word(712).to_vec();
        body.extend_from_slice(&word(99));
        let reply = PointSyncResponse::decode_body(&body).unwrap();
        assert_eq!(reply.point, 712);
    }

    // Exe `FUN_00562e40` reads 4 bytes, ev_585f45be; seam: codec strictness.
    #[test]
    fn point_sync_rejects_a_body_shorter_than_one_word() {
        assert_eq!(
            PointSyncResponse::decode_body(&word(7)[..3]),
            Err(Error::TruncatedMessage { need: 4, have: 3 })
        );
    }

    // Exe `FUN_00563a20` (file `0x163a20`), ev_585f45be; seam: codec contract.
    #[test]
    fn penalty_reset_reads_the_5035_code_word() {
        // Handler VA `0x563a20`, file `0x163a20`: one i32 forwarded
        // to the UI queue; -98 is the retry caption. Census row 5035.
        assert_eq!(
            PenaltyResetResponse::decode_body(&word(-98)).unwrap(),
            PenaltyResetResponse { result: -98 }
        );
    }

    // Exe `FUN_00563a20` reads 4 bytes, ev_585f45be; seam: codec strictness.
    #[test]
    fn penalty_reset_rejects_an_empty_body() {
        assert_eq!(
            PenaltyResetResponse::decode_body(&[]),
            Err(Error::TruncatedMessage { need: 4, have: 0 })
        );
    }

    // Exe `FUN_00563a60` (file `0x163a60`), ev_585f45be; seam: codec contract.
    #[test]
    fn bag_expansion_reads_the_success_count_and_skips_it_on_failure() {
        // Handler VA `0x563a60`, file `0x163a60`: verdict at +0;
        // only verdict zero reads the second word (file `0x163a79`).
        let success = BagExpansionResponse::decode_body(&[word(0), word(34)].concat()).unwrap();
        assert_eq!(success.after, Some(34));
        let failure = BagExpansionResponse::decode_body(&word(-96)).unwrap();
        assert_eq!(failure.result, -96);
        assert_eq!(failure.after, None);
    }

    // Exe `FUN_00563a60` reads the second word on zero, ev_585f45be; seam: codec strictness.
    #[test]
    fn bag_expansion_rejects_a_success_without_its_count() {
        assert_eq!(
            BagExpansionResponse::decode_body(&word(0)),
            Err(Error::TruncatedMessage { need: 8, have: 4 })
        );
    }

    // Exe `FUN_00563b20` (file `0x163b20`), ev_585f45be; `FUN_00538240` (ev_e430ac51) adds the low word, cap 999.
    #[test]
    fn bag_sort_decodes_both_lists_from_the_5039_handler() {
        // Handler VA `0x563b20`, file `0x163b20`: verdict at +0,
        // success bag ids at +8, then the always-read restock pairs.
        // The exe forwards only the low word of each pair's count
        // (`movzx cx`, file `0x163bd8`).
        let mut body = word(0).to_vec();
        body.extend_from_slice(&word(2)); // bag ids
        body.extend_from_slice(&word(376));
        body.extend_from_slice(&word(383));
        body.extend_from_slice(&word(2)); // restock pairs
        body.extend_from_slice(&word(11));
        body.extend_from_slice(&word(0x0001_0107));
        body.extend_from_slice(&word(35));
        body.extend_from_slice(&word(3));
        let reply = BagSortResponse::decode_body(&body).unwrap();
        assert_eq!(reply.result, 0);
        assert_eq!(reply.bag_slots, vec![376, 383]);
        assert_eq!(reply.restock.len(), 2);
        assert_eq!(reply.restock[0].item_id, 11);
        assert_eq!(reply.restock[0].quantity, 0x0001_0107);
        assert_eq!(reply.restock[0].applied_quantity(), 263);
        assert_eq!(reply.restock[1].applied_quantity(), 3);
    }

    // Exe `FUN_00563b20` reads the restock count after the verdict branch, ev_585f45be.
    #[test]
    fn bag_sort_reads_restock_even_when_the_verdict_fails() {
        // The second count is read after the verdict branch, outside
        // it: a failed sort still consumes one pair (file `0x163b9f`).
        let body = [word(-95), word(1), word(35), word(4)].concat();
        let reply = BagSortResponse::decode_body(&body).unwrap();
        assert_eq!(reply.result, -95);
        assert!(reply.bag_slots.is_empty());
        assert_eq!(reply.restock[0].item_id, 35);
    }

    // Exe `FUN_00563b20` signed loop bound, ev_585f45be; seam: codec contract.
    #[test]
    fn bag_sort_treats_a_negative_bag_count_as_zero_slots() {
        // The exe's first count is a signed loop bound, so a negative
        // value runs the slot loop zero times (file `0x163b88`).
        let body = [word(0), word(-1), word(0)].concat();
        assert!(BagSortResponse::decode_body(&body)
            .unwrap()
            .bag_slots
            .is_empty());
    }

    // Exe `FUN_00563b20` pair read, ev_585f45be; seam: codec strictness.
    #[test]
    fn bag_sort_rejects_a_truncated_restock_pair() {
        let body = [word(0), word(0), word(1), word(35)].concat();
        assert_eq!(
            BagSortResponse::decode_body(&body),
            Err(Error::TruncatedMessage { need: 20, have: 16 })
        );
    }

    // Dispatch table pin in `docs/pins/opcode-census.md`; seam: codec id constants.
    #[test]
    fn myroom_codecs_declare_their_dispatched_ids() {
        // Dispatcher table `docs/pins/opcode-census.md`, REA
        // ev_5ac7203c1be17003286557cf069f6ad722ccc1909db3ecb351aa2ce881a94ab8.
        assert_eq!(PointSyncResponse::COMMAND, 5014);
        assert_eq!(PenaltyResetResponse::COMMAND, 5035);
        assert_eq!(BagExpansionResponse::COMMAND, 5037);
        assert_eq!(BagSortResponse::COMMAND, 5039);
    }

    // Frame id check; seam: codec contract.
    #[test]
    fn myroom_codecs_check_the_frame_command() {
        let frame = decode_frame(&crate::frame::encode_frame(5035, &word(0))).unwrap();
        assert_eq!(
            PointSyncResponse::decode_frame(&frame),
            Err(Error::UnknownCommand(5035))
        );
    }
}
