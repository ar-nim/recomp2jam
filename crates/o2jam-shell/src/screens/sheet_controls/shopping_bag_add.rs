//! Shopping-bag add sheet: `CDShoppingBagAdd` behind
//! `DIALOG_SHOPPINGBAG_ADD` (7.55).
//!
//! **Mount.** A class-3 catalog row pick posts a type-`0x11` notice with
//! host `0x14200018` (`FUN_00499760` push at VA `0x49ab47`, file
//! `0x9ab47`). The modal pump `FUN_00476330` (VA `0x476330`, file
//! `0x76330`) turns a queued notice into a case: the type word minus one
//! indexes the 100-byte case map at VA `0x477928`, whose value indexes
//! the case table at VA `0x4778b4`. Type `0x11` lands on the block at VA
//! `0x476d5c`, which allocates `0x184` bytes and calls this class's
//! constructor `FUN_0045d7c0` (call site VA `0x476d8e`). The pump reads
//! the whole table, so a case number is never inferred from a notice
//! type: type `0x64` alone maps to the close case 27 at VA `0x47748f`.
//!
//! **Remount.** The pump builds a dialog only when the queued code
//! differs from the mounted one at `manager + 0x178` (VA `0x4766a2`), so
//! a second class-3 pick (same code `0x00110018`) leaves the open sheet
//! alone.
//!
//! **Buttons.** The control handler `FUN_0045da70` (VA `0x45da70`) posts
//! a textless type-`0x64` notice — the close — and calls the screen's
//! secondary slot with `(0xf, dialog code, mode, 0)` where the mode is
//! `2` (gem), `3` (cash) or `0` (cancel). The drained task runs
//! `FUN_0049c960`, whose `(0x11, 0x18)` arm adds a local 0x118-byte cart
//! record (`FUN_0053ad10` with `'G'`/`'C'`) and sends no opcode; mode
//! `0` matches neither branch, so cancel adds nothing.
//!
//! Evidence ids: the pump walk and its dispatch bytes
//! `ev_9264052a8ecedc72184bd8cef9643d69e5de0ed7799935727cff36eba945320e`,
//! `ev_7ba785f24d447aa99f4321c23e33163ca8a2ba703e8bbe892e6218862274fc6f`,
//! the case map and table `ev_08427f7b400ad277d9586d7050843dcccb268a73e36e0901a035d824f2f0058a`,
//! `ev_ee51fc4d7380e20be06273aaf3c2777198ed1b3be2f94dccd695681d71953287`,
//! the type-`0x11` block `ev_6f0dac4a91a5d0591d3294e609941eb9d7d972d0e204868dfea3fa3353fa0a5e`,
//! class, show and handler `ev_ce0df505d9bce22934c9262017f59ae37c7df6f2c8392c7791cbb3576b47e203`,
//! the task entry and the cart helper `ev_13d4a69d2ede31c45002cb4600194318472cdd5416fb22355c891a0bde900558`.

use crate::avatar::ScenePlacement;
use crate::screens::paint::rect_hit;

/// `IDC_BUTTON_SHOPPINGBAG_ADD_GEM`: forwards mode `2`
/// (`FUN_0045da70`, VA `0x45da70`).
pub const SHOPPING_BAG_ADD_GEM_CODE: u32 = 0x8220_0002;
/// `IDC_BUTTON_SHOPPINGBAG_ADD_CASH`: forwards mode `3`.
pub const SHOPPING_BAG_ADD_CASH_CODE: u32 = 0x8220_0003;
/// `IDC_BUTTON_SHOPPINGBAG_ADD_CANCEL`: forwards mode `0`.
pub const SHOPPING_BAG_ADD_CANCEL_CODE: u32 = 0x8220_0004;
/// `IDC_TEXT_SHOPPINGBAG_ADD_ITEMNAME`: inks catalog row `+0x1c`
/// (`FUN_0045d890`, VA `0x45d890`).
pub const SHOPPING_BAG_ADD_ITEMNAME_CODE: u32 = 0x8240_0005;
/// `IDC_TEXT_SHOPPINGBAG_ADD_GEMPRICE`: inks catalog row `+0x10`.
pub const SHOPPING_BAG_ADD_GEMPRICE_CODE: u32 = 0x8240_0006;
/// `IDC_TEXT_SHOPPINGBAG_ADD_CASHPRICE`: inks catalog row `+0x14`.
pub const SHOPPING_BAG_ADD_CASHPRICE_CODE: u32 = 0x8240_0007;

/// The three buttons, in control-code order.
pub const SHOPPING_BAG_ADD_BUTTON_CODES: [u32; 3] = [
    SHOPPING_BAG_ADD_GEM_CODE,
    SHOPPING_BAG_ADD_CASH_CODE,
    SHOPPING_BAG_ADD_CANCEL_CODE,
];

/// One button of the sheet, named by the currency it adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopAddSheetButton {
    /// Adds the row's gem word (`FUN_0053ad10` currency `'G'`).
    Gem,
    /// Adds the row's won word (currency `'C'`).
    Cash,
    /// Adds nothing: mode `0` matches neither add branch.
    Cancel,
}

impl ShopAddSheetButton {
    /// Control code the press resolves to.
    #[must_use]
    pub const fn code(self) -> u32 {
        match self {
            Self::Gem => SHOPPING_BAG_ADD_GEM_CODE,
            Self::Cash => SHOPPING_BAG_ADD_CASH_CODE,
            Self::Cancel => SHOPPING_BAG_ADD_CANCEL_CODE,
        }
    }

    /// Mode word the handler forwards to the screen's task entry
    /// (`FUN_0045da70` third argument).
    #[must_use]
    pub const fn mode(self) -> u32 {
        match self {
            Self::Gem => 2,
            Self::Cash => 3,
            Self::Cancel => 0,
        }
    }

    /// Button behind one control code (`None` for any other control).
    #[must_use]
    pub const fn from_code(code: u32) -> Option<Self> {
        match code {
            SHOPPING_BAG_ADD_GEM_CODE => Some(Self::Gem),
            SHOPPING_BAG_ADD_CASH_CODE => Some(Self::Cash),
            SHOPPING_BAG_ADD_CANCEL_CODE => Some(Self::Cancel),
            _ => None,
        }
    }
}

/// The mounted sheet: the item the notice named.
///
/// The show arm parses the item id out of the notice text with `atol`
/// and stores the record's code at dialog `+0x10`; both come from the
/// queued notice, so the sheet carries exactly that one item word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopAddSheet {
    item_id: u32,
}

impl ShopAddSheet {
    /// Mount the sheet for one item word.
    #[must_use]
    pub const fn mount(item_id: u32) -> Self {
        Self { item_id }
    }

    /// The item the sheet's two price cells and both buttons add.
    #[must_use]
    pub const fn item_id(self) -> u32 {
        self.item_id
    }
}

/// Button under one native pixel, resolved against the staged sheet
/// rects. The sheet's children are stored parent-relative and staged at
/// the parsed frame origin (`stage_at_origin`), so the placements are
/// already canvas rects.
#[must_use]
pub fn add_sheet_button_at(
    placements: &[ScenePlacement],
    x: i32,
    y: i32,
) -> Option<ShopAddSheetButton> {
    placements.iter().find_map(|placed| {
        ShopAddSheetButton::from_code(placed.code).filter(|_| rect_hit(&placed.rect, x, y))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avatar::ScenePlacement;
    use o2jam_render::Rect;

    fn placement(code: u32, rect: Rect) -> ScenePlacement {
        ScenePlacement {
            id: format!("{code:#x}"),
            code,
            sprite: None,
            rect,
            role: crate::avatar::PlacementRole::Single,
        }
    }

    #[test]
    fn buttons_forward_the_pinned_modes_and_cancel_orders_none() {
        // Exe: `FUN_0045da70` (VA `0x45da70`) forwards (0xf, code, mode, 0)
        // with 2 / 3 / 0 for gem / cash / cancel; `FUN_0049c960`'s
        // (0x11,0x18) arm takes the 2 and 3 branches only.
        assert_eq!(ShopAddSheetButton::Gem.mode(), 2);
        assert_eq!(ShopAddSheetButton::Cash.mode(), 3);
        assert_eq!(ShopAddSheetButton::Cancel.mode(), 0);
        assert_eq!(
            SHOPPING_BAG_ADD_BUTTON_CODES,
            [
                ShopAddSheetButton::Gem.code(),
                ShopAddSheetButton::Cash.code(),
                ShopAddSheetButton::Cancel.code(),
            ]
        );
        assert_eq!(
            ShopAddSheetButton::from_code(0x8220_0002),
            Some(ShopAddSheetButton::Gem)
        );
        assert_eq!(
            ShopAddSheetButton::from_code(SHOPPING_BAG_ADD_ITEMNAME_CODE),
            None,
            "the text cells are not buttons"
        );
    }

    #[test]
    fn the_press_resolves_only_inside_a_staged_button_rect() {
        // Exe: `FUN_00546bc0` walks the placed rects and hands the
        // containing control to the dialog handler.
        let placements = [
            placement(
                SHOPPING_BAG_ADD_CASH_CODE,
                Rect {
                    x: 171,
                    y: 207,
                    w: 127,
                    h: 38,
                },
            ),
            placement(
                SHOPPING_BAG_ADD_CANCEL_CODE,
                Rect {
                    x: 107,
                    y: 265,
                    w: 123,
                    h: 32,
                },
            ),
        ];
        assert_eq!(
            add_sheet_button_at(&placements, 200, 220),
            Some(ShopAddSheetButton::Cash)
        );
        assert_eq!(
            add_sheet_button_at(&placements, 150, 280),
            Some(ShopAddSheetButton::Cancel)
        );
        assert_eq!(
            add_sheet_button_at(&placements, 10, 10),
            None,
            "a press off every staged button resolves nothing"
        );
    }
}
