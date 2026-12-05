//! Payment2 control dispatch, ported from `FUN_004f5150` and
//! `FUN_004f4ac0` in 7.55.
//!
//! The EXIT arm calls the billing host's message sink with `0x13a1` and
//! zero. The opcode is the `SyncFreePass` (5025) word pinned in
//! `docs/shop-buy.md`. Batch evidence:
//! `ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86`.
//!
//! The two page entries name the two billing pages. `FUN_004f4ac0`
//! (VA `0x4f4ac0`, file `0xf4ac0`) copies the Jamcard literal for
//! `0x1e20200a` and the nopp coupon literal for `0x1e20200b`, then
//! navigates the stored host; an unlisted code sends no message at all.
//! Evidence:
//! `ev_79057115f2299e415e8f37b31c99bde3c7be770faa08c83e468db729eade048b`.
//!
//! Authored names and runtime behavior disagree on the first code: the
//! census names `0x1e20200a` `IDC_BUTTON_SPAYMENT2_FREEPASS`, and the arm
//! still navigates to `client/jamcard.asp`. The page the arm opens is what
//! this client ports; the label is recorded, never resolved by assumption.

use crate::screens::messenger::BillingWebPage;

/// `IDC_BUTTON_SPAYMENT2_EXIT`. File `0xf5150`, `FUN_004f5150`.
pub const EXIT_CODE: u32 = 0x1e20_0004;
/// Payment2 code whose arm opens the Jamcard page. Authored name
/// `IDC_BUTTON_SPAYMENT2_FREEPASS`. File `0xf4ac0`, `FUN_004f4ac0`.
pub const JAMCARD_CODE: u32 = 0x1e20_200a;
/// Payment2 code whose arm opens the coupon page. Authored name
/// `IDC_BUTTON_SPAYMENT2_COUPON`. File `0xf4ac0`, `FUN_004f4ac0`.
pub const COUPON_CODE: u32 = 0x1e20_200b;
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
    /// Navigate the billing host to one pinned page.
    OpenPage(BillingWebPage),
}

/// Resolve one Payment2 control. Unknown codes have no arm.
#[must_use]
pub const fn action_for(code: u32) -> Option<Payment2Action> {
    match code {
        EXIT_CODE => Some(Payment2Action::CloseWeb {
            message: CLOSE_MESSAGE,
            data: 0,
        }),
        JAMCARD_CODE => Some(Payment2Action::OpenPage(BillingWebPage::JamCard)),
        COUPON_CODE => Some(Payment2Action::OpenPage(BillingWebPage::Coupon)),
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
    // Tier 0 seam guard (ADR-0012): the Payment2 sheet is parked, so the
    // static code decode is the whole behaviour. `FUN_004f4ac0` VA
    // `0x4f4ac0` names exactly these two page codes; an unlisted code
    // sends no message.
    // File 0xf4ac0, ev_79057115f2299e415e8f37b31c99bde3c7be770faa08c83e468db729eade048b.
    #[test]
    fn payment2_page_codes_name_the_jamcard_and_coupon_pages() {
        assert_eq!(
            action_for(0x1e20_200a),
            Some(Payment2Action::OpenPage(BillingWebPage::JamCard))
        );
        assert_eq!(
            action_for(0x1e20_200b),
            Some(Payment2Action::OpenPage(BillingWebPage::Coupon))
        );
        assert_eq!(
            action_for(0x1e20_200c),
            None,
            "an unlisted Payment2 code navigates nowhere"
        );
        assert_eq!(
            action_for(0x1320_000a),
            None,
            "the coupon command id is not a Payment2 control id"
        );
    }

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
