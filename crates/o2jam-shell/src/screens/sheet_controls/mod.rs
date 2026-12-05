//! Static dispatch for the parked small-dialog control families (#1209).
//!
//! The GiftView, Question2, Payment2 and SkillInfo sheets have no live mount
//! frame in the pinned 7.55 captures (ADR-0012, `docs/dialog-frame-states.md`).
//! These modules port the decompiled dispatch arms as seam models and pin
//! their constants. A qualified exe mount is the next evidence step before
//! any of these arms can claim a player-visible leg.
//!
//! The ShoppingBagAdd sheet is the exception: its mount trigger is pinned
//! statically (a queued type-`0x11` notice reaches pump case 16), so its
//! module carries the real mount, press routes and paint
//! (`docs/parity/itemshop-live-input-statics.md` §23-24).

pub use crate::screens::messenger_controls::SheetEvent;

/// Message queued by `FUN_00478d50` (file `0x478d50`): one event word,
/// the pressed control's id, and one payload word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlMessage {
    /// The `(code << 0x10) | (subtype & 0xfff)` event word fields.
    pub event: SheetEvent,
    /// Control id the exe passes in the third argument.
    pub control_code: u32,
    /// Payload the exe passes in the fourth argument.
    pub data: u32,
}

impl ControlMessage {
    /// Build the four-field message the exe queues for a sheet control.
    #[must_use]
    pub const fn new(event: SheetEvent, control_code: u32, data: u32) -> Self {
        Self {
            event,
            control_code,
            data,
        }
    }
}

pub mod conference;
pub mod gift_view;
pub mod payment2;
pub mod question2;
pub mod shopping_bag_add;
pub mod skill_info;
