//! Payment2 EXIT dispatch, ported from `FUN_004f5150` in 7.55.
//!
//! The arm calls the billing host's message sink with `0x13a1` and zero.
//! The opcode is the `SyncFreePass` (5025) word pinned in `docs/shop-buy.md`.
//! Batch evidence: `ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86`.

/// `IDC_BUTTON_SPAYMENT2_EXIT`. File `0xf5150`, `FUN_004f5150`.
pub const EXIT_CODE: u32 = 0x1e20_0004;
/// Message sent to the billing host. File `0xf5150`; `0x13a1` = 5025
/// `SyncFreePass` (`docs/shop-buy.md`).
pub const CLOSE_MESSAGE: u32 = 0x13a1;

/// What the EXIT chrome does to the Payment2 web host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Payment2Action {
    /// Send the close message with a zero payload word.
    CloseWeb {
        /// Opcode passed to the host's message sink.
        message: u32,
        /// Second argument; the exe always passes zero.
        data: u32,
    },
}

/// Resolve one Payment2 control. Unknown codes have no arm.
#[must_use]
pub const fn action_for(code: u32) -> Option<Payment2Action> {
    match code {
        EXIT_CODE => Some(Payment2Action::CloseWeb {
            message: CLOSE_MESSAGE,
            data: 0,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tier 0 seam guard (ADR-0012): Payment2 is a parked sheet with no live
    // 7.55 mount reaching this chrome; the static message arm is the whole
    // behaviour.
    // File 0xf5150, ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86.
    #[test]
    fn payment2_exit_chrome_sends_sync_free_pass_with_a_zero_payload() {
        assert_eq!(
            action_for(0x1e20_0004),
            Some(Payment2Action::CloseWeb {
                message: 0x13a1,
                data: 0,
            })
        );
    }
}
