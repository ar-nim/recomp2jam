//! Count-prefixed fixed-row blocks in their three decodings.
//!
//! The exe handlers use signed count loops (`JGE` exits at 1003 file
//! `0x15a020` and 4018 file `0x15fc83`), so a negative count skips the
//! copy loop. The client keeps three helpers:
//!
//! - [`rows_zero_on_negative_exact`]: mirrors that signed loop for the
//!   relay peer list (`relay` 4045, file `0x18cfb7`).
//! - [`rows_u16_count_min`]: the 4031 song list reads an unsigned `u16`
//!   count (file `0x1593b0`) and a one-byte flag tail.
//! - [`rows_reject_negative_exact`]: strict port policy for the 1003
//!   channel list; the exe handler would skip a negative loop instead
//!   of rejecting it, which is not a legal server body.
//!
//! Cursor-shaped copies (variable-length rows, `Reader`-driven
//! decoders) keep their hand-rolled loops: their truncation and
//! trailing-byte error shapes are pinned per handler and do not fit the
//! upfront-length plans below. `play` score completed also keeps its
//! hand-rolled loop: the room-master byte sits between the count and
//! the rows and the active flag gates whether a row body follows.

use super::error::Error;

/// How a signed count prefix treats negative values.
enum NegativeCount {
    /// `Error::InvalidField` with the caller's field and reason.
    Reject(&'static str, &'static str),
    /// Clamp to zero rows: the exe's signed loop exit test skips the
    /// copy loops, so the client decodes an empty list.
    ZeroRows,
}

/// Decoded row count for one count-prefixed fixed-row block.
struct RowPlan {
    count: usize,
}

/// Shared length plan for one count-prefixed fixed-row block.
///
/// `min_len` is the pinned upfront gate: bodies shorter than it
/// report `TruncatedMessage { need: min_len, .. }` before the count
/// is read. It must cover `head_len + count_len`.
#[allow(clippy::too_many_arguments)]
fn plan_rows(
    body: &[u8],
    min_len: usize,
    head_len: usize,
    count_len: usize,
    row_len: usize,
    tail_len: usize,
    negative: NegativeCount,
    count_field: &'static str,
    overflow_reason: &'static str,
) -> Result<RowPlan, Error> {
    debug_assert!(min_len >= head_len + count_len);
    if body.len() < min_len {
        return Err(Error::TruncatedMessage {
            need: min_len,
            have: body.len(),
        });
    }
    let count_at = head_len;
    let raw = match count_len {
        2 => i32::from(i16::from_le_bytes([body[count_at], body[count_at + 1]])),
        4 => i32::from_le_bytes([
            body[count_at],
            body[count_at + 1],
            body[count_at + 2],
            body[count_at + 3],
        ]),
        _ => unreachable!("count prefix is 2 or 4 bytes"),
    };
    let count = match negative {
        NegativeCount::Reject(field, reason) => {
            if raw < 0 {
                return Err(Error::InvalidField { field, reason });
            }
            raw as usize
        }
        NegativeCount::ZeroRows => usize::try_from(raw).unwrap_or(0),
    };
    let rows_len = count.checked_mul(row_len).ok_or(Error::InvalidField {
        field: count_field,
        reason: overflow_reason,
    })?;
    let need = head_len
        .checked_add(count_len)
        .and_then(|base| base.checked_add(rows_len))
        .and_then(|base| base.checked_add(tail_len))
        .ok_or(Error::InvalidField {
            field: count_field,
            reason: overflow_reason,
        })?;
    if body.len() < need {
        return Err(Error::TruncatedMessage {
            need,
            have: body.len(),
        });
    }
    if body.len() > need {
        return Err(Error::TrailingBytes(body.len() - need));
    }
    Ok(RowPlan { count })
}

/// Split the planned rows out of `body` and parse each with `read_row`.
fn take_rows<T>(
    body: &[u8],
    plan: &RowPlan,
    head_len: usize,
    count_len: usize,
    row_len: usize,
    mut read_row: impl FnMut(&[u8]) -> Result<T, Error>,
) -> Result<Vec<T>, Error> {
    let first_row = head_len + count_len;
    let mut rows = Vec::with_capacity(plan.count);
    for index in 0..plan.count {
        let at = first_row + index * row_len;
        rows.push(read_row(&body[at..at + row_len])?);
    }
    Ok(rows)
}

/// Negative count is `InvalidField`; the body must end after the
/// (optional) tail — any further byte is `TrailingBytes`.
///
/// Used by the `message` 1003 channel list; strict port policy (the exe
/// handler's signed loop skips a negative count).
#[allow(clippy::too_many_arguments)]
pub(crate) fn rows_reject_negative_exact<T>(
    body: &[u8],
    min_len: usize,
    head_len: usize,
    count_len: usize,
    row_len: usize,
    tail_len: usize,
    count_field: &'static str,
    negative_reason: &'static str,
    overflow_reason: &'static str,
    read_row: impl FnMut(&[u8]) -> Result<T, Error>,
) -> Result<Vec<T>, Error> {
    let plan = plan_rows(
        body,
        min_len,
        head_len,
        count_len,
        row_len,
        tail_len,
        NegativeCount::Reject(count_field, negative_reason),
        count_field,
        overflow_reason,
    )?;
    take_rows(body, &plan, head_len, count_len, row_len, read_row)
}

/// Unsigned `u16` count; the body may legitimately continue after the
/// rows (a flag byte, a wider message tail).
///
/// Used by the `play` 4031 music list answer (exe handler file
/// `0x1593b0` reads a `ushort` count).
#[allow(clippy::too_many_arguments)]
pub(crate) fn rows_u16_count_min<T>(
    body: &[u8],
    min_len: usize,
    head_len: usize,
    row_len: usize,
    tail_len: usize,
    count_field: &'static str,
    overflow_reason: &'static str,
    read_row: impl FnMut(&[u8]) -> Result<T, Error>,
) -> Result<Vec<T>, Error> {
    if body.len() < min_len {
        return Err(Error::TruncatedMessage {
            need: min_len,
            have: body.len(),
        });
    }
    let raw = u16::from_le_bytes([body[head_len], body[head_len + 1]]);
    let count = usize::from(raw);
    let rows_len = count.checked_mul(row_len).ok_or(Error::InvalidField {
        field: count_field,
        reason: overflow_reason,
    })?;
    let need = head_len
        .checked_add(2)
        .and_then(|base| base.checked_add(rows_len))
        .and_then(|base| base.checked_add(tail_len))
        .ok_or(Error::InvalidField {
            field: count_field,
            reason: overflow_reason,
        })?;
    if body.len() < need {
        return Err(Error::TruncatedMessage {
            need,
            have: body.len(),
        });
    }
    take_rows(body, &RowPlan { count }, head_len, 2, row_len, read_row)
}

/// Negative count decodes zero rows (the exe's signed loop exit
/// test); the body must end after the rows.
///
/// Pinned at `relay` peer list; the same clamp backs the member
/// music-id sub-list, whose inline (mid-row) count keeps its local
/// `nonnegative_count` call.
#[allow(clippy::too_many_arguments)]
pub(crate) fn rows_zero_on_negative_exact<T>(
    body: &[u8],
    min_len: usize,
    head_len: usize,
    count_len: usize,
    row_len: usize,
    tail_len: usize,
    count_field: &'static str,
    overflow_reason: &'static str,
    read_row: impl FnMut(&[u8]) -> Result<T, Error>,
) -> Result<Vec<T>, Error> {
    let plan = plan_rows(
        body,
        min_len,
        head_len,
        count_len,
        row_len,
        tail_len,
        NegativeCount::ZeroRows,
        count_field,
        overflow_reason,
    )?;
    take_rows(body, &plan, head_len, count_len, row_len, read_row)
}

#[cfg(test)]
mod rows_tests {
    use super::*;

    const ROW_LEN: usize = 3;

    /// One row: `u16` id + one flag byte, both preserved.
    fn read_test_row(row: &[u8]) -> Result<(u16, u8), Error> {
        Ok((u16::from_le_bytes([row[0], row[1]]), row[2]))
    }

    fn row(id: u16, flag: u8) -> [u8; ROW_LEN] {
        let mut bytes = id.to_le_bytes().to_vec();
        bytes.push(flag);
        bytes.try_into().expect("test row is 3 bytes")
    }

    fn body_with(count: i32, rows: &[[u8; ROW_LEN]], tail: &[u8]) -> Vec<u8> {
        let mut body = count.to_le_bytes().to_vec();
        for bytes in rows {
            body.extend_from_slice(bytes);
        }
        body.extend_from_slice(tail);
        body
    }

    mod reject_negative_exact {
        use super::*;

        fn decode(body: &[u8]) -> Result<Vec<(u16, u8)>, Error> {
            rows_reject_negative_exact(
                body,
                4,
                0,
                4,
                ROW_LEN,
                0,
                "test count",
                "negative",
                "overflow",
                read_test_row,
            )
        }

        /// seam: strict plan helper for the 1003 channel list; exe loop is
        /// signed (EV_HDR `ev_8882cfbf…`, rows.rs note).
        #[test]
        fn decodes_rows_in_wire_order() {
            let body = body_with(2, &[row(7, 1), row(9, 0)], &[]);
            assert_eq!(decode(&body), Ok(vec![(7, 1), (9, 0)]));
        }

        /// seam: strict port policy; exe 1003 loop skips a negative count
        /// (signed JGE, EV_HDR `ev_8882cfbf…`), it does not reject.
        #[test]
        fn negative_count_is_invalid_field() {
            let body = body_with(-1, &[], &[]);
            assert_eq!(
                decode(&body),
                Err(Error::InvalidField {
                    field: "test count",
                    reason: "negative"
                })
            );
        }

        /// seam: port truncation plan; exe reader `FUN_00555d20` has no
        /// bounds check (EV_HDR `ev_8882cfbf…`).
        #[test]
        fn short_body_reports_full_row_need() {
            let body = body_with(2, &[row(1, 0)], &[]);
            assert_eq!(
                decode(&body),
                Err(Error::TruncatedMessage {
                    need: 4 + 2 * ROW_LEN,
                    have: 4 + ROW_LEN
                })
            );
        }

        /// seam: port minimum-length guard; exe reader anchor EV_HDR
        /// `ev_8882cfbf…`.
        #[test]
        fn head_only_reports_min_len() {
            assert_eq!(
                decode(&[0x01, 0x02]),
                Err(Error::TruncatedMessage { need: 4, have: 2 })
            );
        }

        /// seam: strict trailing policy; exe handler ignores leftover bytes
        /// (EV_HDR `ev_8882cfbf…`).
        #[test]
        fn extra_byte_is_trailing() {
            let body = body_with(1, &[row(3, 1)], &[0xAA]);
            assert_eq!(decode(&body), Err(Error::TrailingBytes(1)));
        }

        /// seam: port error propagation helper; no exe equivalent (EV_HDR
        /// `ev_8882cfbf…`).
        #[test]
        fn row_error_propagates() {
            let body = body_with(1, &[row(3, 1)], &[]);
            let err: Result<Vec<(u16, u8)>, Error> = rows_reject_negative_exact(
                &body,
                4,
                0,
                4,
                ROW_LEN,
                0,
                "test count",
                "negative",
                "overflow",
                |_| {
                    Err(Error::InvalidField {
                        field: "test row",
                        reason: "bad",
                    })
                },
            );
            assert_eq!(
                err,
                Err(Error::InvalidField {
                    field: "test row",
                    reason: "bad"
                })
            );
        }

        /// seam: checked length arithmetic; exe loop bounds by count word
        /// (EV_C `ev_23cfe671…` signed-loop pattern).
        #[test]
        fn huge_count_reports_full_row_need() {
            // Largest signed count: the plan rejects the body, it
            // never wraps the length arithmetic.
            let body = body_with(i32::MAX, &[], &[]);
            assert_eq!(
                decode(&body),
                Err(Error::TruncatedMessage {
                    need: 4 + i32::MAX as usize * ROW_LEN,
                    have: 4
                })
            );
        }

        /// seam: checked overflow guard; no exe counterpart (EV_ID
        /// `ev_ae7bfbe6…`).
        #[test]
        fn absurd_row_len_overflows_to_invalid_field() {
            // 32-bit hygiene: a row length that wraps the plan on a
            // narrow address space errors instead of wrapping.
            let body = body_with(2, &[], &[]);
            let err: Result<Vec<(u16, u8)>, Error> = rows_reject_negative_exact(
                &body,
                4,
                0,
                4,
                1usize << 63,
                0,
                "test count",
                "negative",
                "overflow",
                read_test_row,
            );
            assert_eq!(
                err,
                Err(Error::InvalidField {
                    field: "test count",
                    reason: "overflow"
                })
            );
        }
    }

    mod u16_count_min {
        use super::*;

        const TAIL: &[u8] = &[0x01];

        fn decode(body: &[u8]) -> Result<Vec<(u16, u8)>, Error> {
            rows_u16_count_min(
                body,
                2,
                0,
                ROW_LEN,
                TAIL.len(),
                "test count",
                "overflow",
                read_test_row,
            )
        }

        fn min_body_with(count: u16, rows: &[[u8; ROW_LEN]], extra: &[u8]) -> Vec<u8> {
            let mut body = count.to_le_bytes().to_vec();
            for bytes in rows {
                body.extend_from_slice(bytes);
            }
            body.extend_from_slice(TAIL);
            body.extend_from_slice(extra);
            body
        }

        /// seam: 4031 helper; exe handler reads ushort count plus rows and
        /// ignores trailing bytes (EV_D `ev_dbceb0c0…`, 0x5593b0).
        #[test]
        fn decodes_rows_and_allows_continuation_bytes() {
            let body = min_body_with(1, &[row(5, 1)], &[0xBB, 0xCC]);
            assert_eq!(decode(&body), Ok(vec![(5, 1)]));
        }

        /// seam: 4031 helper; exe count is unsigned u16 (EV_D
        /// `ev_dbceb0c0…`, 0x5593b0), so 0xFFFF asks for 65535 rows.
        #[test]
        fn max_u16_count_reports_full_need() {
            let body = min_body_with(u16::MAX, &[], &[]);
            assert_eq!(
                decode(&body),
                Err(Error::TruncatedMessage {
                    need: 2 + usize::from(u16::MAX) * ROW_LEN + 1,
                    have: 3,
                })
            );
        }

        /// seam: 4031 helper flag-tail width; exe reads one flag byte after
        /// rows (EV_D `ev_dbceb0c0…`).
        #[test]
        fn missing_tail_byte_reports_full_need() {
            let mut body = 0i16.to_le_bytes().to_vec();
            assert_eq!(
                decode(&body),
                Err(Error::TruncatedMessage { need: 3, have: 2 })
            );
            body.push(0x01);
            assert_eq!(decode(&body), Ok(vec![]));
        }

        /// seam: 4031 helper truncation shape; exe reader has no bounds
        /// check (EV_D `ev_dbceb0c0…`).
        #[test]
        fn truncated_rows_report_full_need() {
            let body = min_body_with(2, &[row(1, 0)], &[]);
            assert_eq!(
                decode(&body),
                Err(Error::TruncatedMessage {
                    need: 2 + 2 * ROW_LEN + 1,
                    have: 2 + ROW_LEN + 1
                })
            );
        }
    }

    mod zero_on_negative_exact {
        use super::*;

        fn decode(body: &[u8]) -> Result<Vec<(u16, u8)>, Error> {
            rows_zero_on_negative_exact(
                body,
                4,
                0,
                4,
                ROW_LEN,
                0,
                "test count",
                "overflow",
                read_test_row,
            )
        }

        /// 4045 peer list: exe loop is signed (file 0x18cfb7, EV_L
        /// `ev_785b765b…`), so a negative count yields zero peers.
        #[test]
        fn negative_count_decodes_zero_rows() {
            let body = body_with(-5, &[], &[]);
            assert_eq!(decode(&body), Ok(vec![]));
        }

        /// 4045 peer list zero-count seam; exe reads count then no peers
        /// (EV_L `ev_785b765b…`).
        #[test]
        fn zero_count_decodes_empty() {
            let body = body_with(0, &[], &[]);
            assert_eq!(decode(&body), Ok(vec![]));
        }

        /// 4045 peer list row order seam; exe parser reads i32 member and
        /// two 6-byte endpoints per peer (EV_L `ev_785b765b…`).
        #[test]
        fn decodes_rows_in_wire_order() {
            let body = body_with(2, &[row(4, 0), row(6, 1)], &[]);
            assert_eq!(decode(&body), Ok(vec![(4, 0), (6, 1)]));
        }

        /// seam: strict trailing policy; exe 4045 parser ignores leftovers
        /// (EV_L `ev_785b765b…`).
        #[test]
        fn extra_byte_is_trailing() {
            let body = body_with(0, &[], &[0xAA]);
            assert_eq!(decode(&body), Err(Error::TrailingBytes(1)));
        }

        /// seam: checked overflow guard; no exe counterpart (EV_ID
        /// `ev_ae7bfbe6…`).
        #[test]
        fn overflowing_count_is_invalid_field() {
            // 32-bit hygiene: an absurd row length wraps the plan on
            // a narrow address space; the checked math errors first.
            let body = body_with(2, &[], &[]);
            let err: Result<Vec<(u16, u8)>, Error> = rows_zero_on_negative_exact(
                &body,
                4,
                0,
                4,
                1usize << 63,
                0,
                "test count",
                "overflow",
                read_test_row,
            );
            assert_eq!(
                err,
                Err(Error::InvalidField {
                    field: "test count",
                    reason: "overflow"
                })
            );
        }

        /// seam: 4045 truncation plan; exe reader has no bounds check (EV_L
        /// `ev_785b765b…`).
        #[test]
        fn short_body_reports_full_row_need() {
            let body = body_with(1, &[], &[]);
            assert_eq!(
                decode(&body),
                Err(Error::TruncatedMessage { need: 7, have: 4 })
            );
        }
    }
}
