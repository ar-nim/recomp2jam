//! UI-effect ids used by shell handler branches (ticket #721).
//!
//! The 7.55 emitter at VA `0x551870` (file `0x151870`) takes a cache slot
//! below `0x34`; a null sample slot returns failure, and an active sample
//! is stopped before the new one starts. The slot is *not* the decimal
//! sample name: the boot bank table at VA `0x67f728` (file `0x27f728`,
//! stride `0x48`) adds each bank's base to the fetch ordinal written by
//! the entry fetcher (`0x54eca0`). Bank 0 `bgEffect.ojm` has base `0`.
//!
//! Evidence: `/home/arnim/scratch/ui-sfx-static-findings.md`, sections 1–2
//! (emitter dossier `ev_de048ee2…`, bank-name dossier
//! `ev_a9fb8aef…`, and the per-handler dossiers cited per interaction).

/// Highest cache slot the 7.55 emitter accepts (ids `0..0x33`).
pub const UI_EFFECT_SLOT_COUNT: usize = 0x34;

/// Cache-slot base of boot bank 1 `O2PlanetNPC.ojm` (mode-2 base field of
/// boot-table row 1, file `0x27f76c`). The bank loader adds it to each
/// entry's fetch ordinal, and the one-shot emitter reads the same cache
/// (`+0x34150 + slot*4`), so the NPC voices share the `bgEffect` slot space
/// rather than needing a second bank handle. Evidence
/// `ev_23e475341762311355b441470328949b7abfe0118c606639fb20ec5203fe78aa`
/// (loader `FUN_00550db0`, emitter `FUN_00551870`),
/// `ev_a9fb8aefefa70e2a45105090df82976fd44527a81a7029fd83d4f64e1a2bfd3e`
/// (row bases).
pub const NPC_VOICE_BANK_BASE: u8 = 0x28;

/// One shopmaster greeting voice index. The Item Shop press on
/// `IDC_IMAGE_SSHOP_SHOPMASTER` (`0x14600053`) cues slot
/// `0x28 + index`, then advances the index and wraps it to `4` once it
/// passes `6`. The exe keeps the counter in global `DAT_0067e018`, whose
/// value in the shipped image is `4`, so the greetings cycle
/// `4 → 5 → 6 → 4`. Evidence
/// `ev_b236b6fb27b6987b6621cf0a97a232115de11ddc0f7446331dec113f5f370044`
/// (`FUN_00498bc0`, file `0x98bc0`; the arm's five `DAT_0067e018` reads
/// and writes are `ev_028d2a07575a39b5718afa7837a82627c21d9185760fd4541e8afb72248eb04c`,
/// the initial value `ev_82458183e7edcc8adbc30fbac48beab4093200016fbec6e62f45ad26b5f316fe`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShopGreeting {
    /// Mode-2 index 4 of `O2PlanetNPC.ojm`, cache slot `0x2c`.
    #[default]
    First = 4,
    /// Mode-2 index 5, cache slot `0x2d`.
    Second = 5,
    /// Mode-2 index 6, cache slot `0x2e`.
    Third = 6,
}

impl ShopGreeting {
    /// The greeting's index in the exe's mode-2 bank.
    #[must_use]
    pub const fn index(self) -> u8 {
        self as u8
    }

    /// The index the next press cues, exactly the exe's wrap
    /// (`index + 1`, and `> 6` returns to `4`; modeled as the cycle
    /// rather than arithmetic so the wrap cannot drift).
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::First => Self::Second,
            Self::Second => Self::Third,
            Self::Third => Self::First,
        }
    }
}

/// One pinned UI-effect cache slot: the id the exe passes to `0x551870`
/// from the handler branch named by the variant. Several branches share
/// a slot; the variant keeps the caller's intent at the call site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiEffectId {
    /// Dialog OK / accept: exe `0x4345b0` and `0x434c00`, slot `0x01`.
    DialogAccept,
    /// Planet emblem pick: exe `0x48e316`, slot `0x01`.
    EmblemPick,
    /// Dialog decline / cancel: exe `0x4345fc` and `0x434c4c`, slot `0x02`.
    DialogDecline,
    /// Close with confirm (planet exit disc, exe `0x48e087`), slot `0x05`.
    PlanetExit,
    /// Channel row join (exe `0x47530d`), slot `0x09`.
    ChannelRowJoin,
    /// Option tab switch (sheet switch codes `0x25600018/19`,
    /// `0x2660000e/f`, `0x2f600010/11`): each re-enters that sheet's
    /// EXIT arm, which cues slot `0x02` (`FUN_004383d0` case
    /// `0x25200017`, `FUN_0043b2b0` case `0x26200012`, `FUN_00439f40`
    /// case `0x2f20000f`; `ev_3b9c75e0e984ec8f910643ff9bc61365b26e84d4a9419d0a1dc0396919b53812`,
    /// `ev_2f581ba4ac754afd7b0c8866210effb1cd2d8b814ef6bcce536000bc28b79af4`).
    OptionTabSwitch,
    /// Sound-tab slider apply (exe `0x43b552`), slot `0x02`.
    SliderApply,
    /// Channel BACK / EXIT (exe `0x48ff45`), slot `0x23`.
    ChannelExit,
    /// MyRoom WEBAVATAR notice (exe `0x4a3ee0`, file `0xa3eb0`,
    /// EV `ev_aa64e525…`), slot `0x0D` = decimal sound 13.
    WebAvatarNotice,
    /// Waiting START press (exe `0x4b235e`, file `0xb235e`, in
    /// `FUN_004B22D0`): slot `0x20`, emitted after the download-stand
    /// check and before the group gate.
    WaitingStart,
    /// Waiting music-select open (`IDC_BUTTON_SWAIT_MUSELECT`
    /// `0x16200003`, master only): slot `0x22`. Three exe hosts read the
    /// same control: `FUN_004b2540` at file `0xb2673`, `FUN_004b6620` at
    /// file `0xb6a1c` (message `0x7ef` arm) and `FUN_004ac280` at file
    /// `0xac456`; each restages the dialog and posts modal type `7`.
    /// Evidence
    /// `ev_d16af81ddee5a2629e40cf70bcaae41432d971451b1cd39650f07819a7fb0b6d`,
    /// `ev_00f1c4d01b025534d209a400a2d97a14c4ab1d7c22cd9737900ff29074bb5eb6`.
    WaitingMusicSelect,
    /// MusicShop BACK plate press (`IDC_BUTTON_MSHOP_EXIT`
    /// `0x1a200008`): slot `0x23`. Exe host `FUN_004c7f70` at file
    /// `0xc827b` cues, posts modal type `2`, then sends host message
    /// `0x138f` (5007). Evidence
    /// `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`.
    MusicShopExit,
    /// Result BACK (`0x17200005`) and unblocked RETRY (`0x17202006`)
    /// presses: slot `0x23`, cued before the `4021`/`4010` send. The
    /// sibling-blocked RETRY arm posts its notice with no cue. Exe
    /// host `FUN_004c2cf0` (VA `0x4c2cf0`, file `0xc2cf0`), evidence
    /// `ev_8bff9f077b2d3dea7b877adc67300870ac5c58474ddf97164f2a3a932cef80c8`.
    ResultBackRetry,
    /// Room BACK press (`IDC_BUTTON_SROOM_BACK` `0x13200002`): slot
    /// `0x23`, cued (when no dialog is held) before the `2021` send.
    /// Exe host `FUN_0048fd20` (VA `0x48fd20`, file `0x8fd20`),
    /// evidence
    /// `ev_7173f7abde5ebef5173d0a9481638f66a11c593680ba429d5f2547c99b040a10`.
    RoomBack,
    /// Waiting BACK press (`IDC_BUTTON_SWAIT_BACK` `0x16200002`):
    /// slot `0x23`, cued on the send arm before `3005`. Exe host
    /// `FUN_004b81e0` (VA `0x4b81e0`, file `0xb81e0`), evidence
    /// `ev_4bfa26817a8460ae43514d102c33e8052e4bf2dc6bc433facb590d0191d62b5c`.
    WaitingBack,
    /// MyRoom BACK press (`0x15200002`): slot `0x23`, cued before the
    /// `5007` send. Exe host `FUN_004a3ee0` (VA `0x4a3ee0`, file
    /// `0xa3ee0`), evidence
    /// `ev_6fa17da3ed5657a5585369baf123a1965213be3ae1388adc0627401f54800364`.
    MyRoomBack,
    /// Room scene-shortcut press (Item Shop `0x13200008`, MyRoom
    /// `0x13200009`, MusicShop `0x13200037`): slot `0x0a`, cued
    /// before the state change and `5006`. Exe host `FUN_0048fd20`
    /// (VA `0x48fd20`, file `0x8fd20`), evidence
    /// `ev_7173f7abde5ebef5173d0a9481638f66a11c593680ba429d5f2547c99b040a10`.
    RoomSceneShortcut,
    /// Item Shop category-tab press (`0x1420100a..0e`): slot `0x0a`,
    /// cued unconditionally at the head of the arm. Exe host
    /// `FUN_00498bc0` (VA `0x498bc0`, file `0x98bc0`), evidence
    /// `ev_cc108a2ccc4b35bdccbc42023b9b1b63fba2c2991dbbb5233b357577983f41bf`.
    ShopCategoryTab,
    /// Item Shop submenu-tab press (`0x14208012..17`): slot `0x0a`,
    /// cued only when the caption word for the selected category and
    /// slot is not `-1` (table at VA `0x648530`, stride `0x18`).
    /// Exe host `FUN_00498bc0` (VA `0x498bc0`, file `0x98bc0`),
    /// evidence `ev_cc108a2ccc4b35bdccbc42023b9b1b63fba2c2991dbbb5233b357577983f41bf`,
    /// table read
    /// `ev_410c6d1860f436b6f87bbb1c085ebf73c18c47b6794fb7ca8ff267a2263e7f80`.
    ShopSubmenuTab,
    /// Room list paging press (`IDC_BUTTON_SROOM_LEFT` `0x1320000c`,
    /// `IDC_BUTTON_SROOM_RIGHT` `0x1320000d`): slot `0x06`, cued as
    /// the page word steps by six. Exe host `FUN_0048fd20` (VA
    /// `0x48fd20`, file `0x8fd20`), evidence
    /// `ev_7173f7abde5ebef5173d0a9481638f66a11c593680ba429d5f2547c99b040a10`.
    RoomPage,
    /// Waiting map-arrow press (`0x1620000c`/`0x1620000d`): slot
    /// `0x06`, cued after the optional master-only map cycle, for
    /// either role. Exe host `FUN_004b81e0` (VA `0x4b81e0`, file
    /// `0xb81e0`), evidence
    /// `ev_4bfa26817a8460ae43514d102c33e8052e4bf2dc6bc433facb590d0191d62b5c`.
    WaitingMapArrow,
    /// Item Shop goods-list scroll, backward spend (notify word
    /// `0x14`, negative delta): slot `0x13`. Exe host `FUN_0049c840`
    /// (VA `0x49c840`, file `0x9c840`), evidence
    /// `ev_aa89263d4b01c73c179ca747ac8193223b4bb873ca53ffbfd9d8560b2b516ba1`.
    ShopListScrollBackward,
    /// Item Shop goods-list scroll, forward spend (notify word
    /// `0x13`, positive delta): slot `0x14`. Exe host `FUN_0049c640`
    /// (VA `0x49c640`, file `0x9c640`), evidence
    /// `ev_aa89263d4b01c73c179ca747ac8193223b4bb873ca53ffbfd9d8560b2b516ba1`.
    ShopListScrollForward,
    /// Item Shop ext-menu theme-tab press (`0x1420109b..a6`): slot
    /// `0x1c`, cued at the head of the arm. Exe host `FUN_00498bc0`
    /// (VA `0x498bc0`, file `0x98bc0`), evidence
    /// `ev_cc108a2ccc4b35bdccbc42023b9b1b63fba2c2991dbbb5233b357577983f41bf`.
    ShopThemeTab,
    /// MyRoom worn-well press (`0x15600013..22`) on a worn item:
    /// slot `0x1f`, cued before the equip send (or its refusal).
    /// Exe host `FUN_004a49f0` (VA `0x4a49f0`, file `0xa49f0`),
    /// evidence
    /// `ev_0458ef68a6aeaab61a8c595a8a09717b9083aa43c4d61d343b3c4f5014b1cf66`.
    MyRoomWellPress,
    /// MyRoom bag-cell press (`0x15600023..2c`) on the inventory
    /// face with a non-default record: slot `0x18`, cued after the
    /// selection is recorded and before the special-item confirms.
    /// Exe host `FUN_004a3ee0` (VA `0x4a3ee0`, file `0xa3ee0`), gated
    /// on the face word getter `FUN_004a77c0` (file `0xa77c0`) and
    /// the record-pair compare against `DAT_00779934/38`. Evidence
    /// `ev_9ffe393b11a18702d38ac485cc5b70ae627c6264afb712bcddeeb2dd2a737dc5`.
    MyRoomBagCellPress,
    /// Waiting team-button press (`0x16201004..0b`) on the allowed
    /// arm: slot `0x21`, cued before the `4004` send. The refused
    /// arm (non-master byte zero with the ready byte set) only
    /// relights the own team and cues nothing. Exe host
    /// `FUN_004b22d0` (VA `0x4b22d0`, file `0xb22d0`). Evidence
    /// `ev_a8ab19dd43ce4414728f2b7629951136f526fb8a7cf06bf44ca4e0ac9cc4196a`.
    WaitingTeamPress,
    /// Room CREATE press (`0x13200007`) whose song scan found an
    /// installed Easy-chart record: slot `0x01`, cued before the
    /// create sheet posts. The no-song refusal arm is silent.
    /// Exe host `FUN_0048fd20` case `0x13200007` (VA `0x48fd20`,
    /// file `0x8fd20`). Evidence
    /// `ev_a18677af21749730914737c52ec5c089a88a0e44bf94abe1e46c850a043bdafa`.
    RoomCreateMount,
    /// Item Shop shopmaster press (`IDC_IMAGE_SSHOP_SHOPMASTER`
    /// `0x14600053`): one of the three NPC greeting voices, slots
    /// `0x2c`/`0x2d`/`0x2e` (`O2PlanetNPC.ojm` mode-2 indices `4`/`5`/`6`).
    /// Exe host `FUN_00498bc0` (file `0x98bc0`) cues
    /// `0x551870(DAT_0067e018 + 0x28, 0)`, advances the index and wraps it
    /// past `6` to `4`. Evidence
    /// `ev_b236b6fb27b6987b6621cf0a97a232115de11ddc0f7446331dec113f5f370044`.
    ShopMasterGreeting(ShopGreeting),
}

impl UiEffectId {
    /// Exe cache slot carried by the emitter call.
    #[must_use]
    pub const fn slot(self) -> u8 {
        match self {
            Self::DialogAccept | Self::EmblemPick => 0x01,
            Self::DialogDecline | Self::SliderApply | Self::OptionTabSwitch => 0x02,
            Self::PlanetExit => 0x05,
            Self::ChannelRowJoin => 0x09,
            Self::ChannelExit
            | Self::MusicShopExit
            | Self::ResultBackRetry
            | Self::RoomBack
            | Self::WaitingBack
            | Self::MyRoomBack => 0x23,
            Self::WebAvatarNotice => 0x0D,
            Self::WaitingStart => 0x20,
            Self::WaitingMusicSelect => 0x22,
            Self::RoomSceneShortcut | Self::ShopCategoryTab | Self::ShopSubmenuTab => 0x0A,
            Self::RoomPage | Self::WaitingMapArrow => 0x06,
            Self::ShopListScrollBackward => 0x13,
            Self::ShopListScrollForward => 0x14,
            Self::ShopThemeTab => 0x1C,
            Self::MyRoomWellPress => 0x1F,
            Self::MyRoomBagCellPress => 0x18,
            Self::WaitingTeamPress => 0x21,
            Self::RoomCreateMount => 0x01,
            Self::ShopMasterGreeting(greeting) => {
                NPC_VOICE_BANK_BASE.saturating_add(greeting.index())
            }
        }
    }

    /// The canonical pinned cue for one emitter slot, if this cluster
    /// names it. Slots outside `0..0x34` are rejected like the exe's
    /// emitter bound.
    #[must_use]
    pub fn from_slot(slot: u8) -> Option<Self> {
        match slot {
            0x01 => Some(Self::DialogAccept),
            0x02 => Some(Self::DialogDecline),
            0x05 => Some(Self::PlanetExit),
            0x09 => Some(Self::ChannelRowJoin),
            0x06 => Some(Self::RoomPage),
            0x0A => Some(Self::RoomSceneShortcut),
            0x0D => Some(Self::WebAvatarNotice),
            0x13 => Some(Self::ShopListScrollBackward),
            0x14 => Some(Self::ShopListScrollForward),
            0x1C => Some(Self::ShopThemeTab),
            0x18 => Some(Self::MyRoomBagCellPress),
            0x1F => Some(Self::MyRoomWellPress),
            0x21 => Some(Self::WaitingTeamPress),
            0x20 => Some(Self::WaitingStart),
            0x22 => Some(Self::WaitingMusicSelect),
            0x23 => Some(Self::ChannelExit),
            0x2C => Some(Self::ShopMasterGreeting(ShopGreeting::First)),
            0x2D => Some(Self::ShopMasterGreeting(ShopGreeting::Second)),
            0x2E => Some(Self::ShopMasterGreeting(ShopGreeting::Third)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ShopGreeting, UiEffectId, NPC_VOICE_BANK_BASE, UI_EFFECT_SLOT_COUNT};

    /// Seam: pure constant-table round trip over the pinned emitter slot
    /// set; exe emitter `FUN_00551870` accepts slots below `0x34`
    /// (`ev_de048ee24121e6981c9ed6aff2d88235f8af29ca70a5200d80c284c79282c52d`).
    /// Each variant's slot is pinned by the per-handler evidence in this
    /// module and its own test below.
    #[test]
    fn pinned_effects_round_trip_through_their_cache_slots() {
        for effect in [
            UiEffectId::DialogAccept,
            UiEffectId::DialogDecline,
            UiEffectId::PlanetExit,
            UiEffectId::ChannelRowJoin,
            UiEffectId::ChannelExit,
            UiEffectId::WebAvatarNotice,
            UiEffectId::WaitingStart,
            UiEffectId::WaitingMusicSelect,
            UiEffectId::MusicShopExit,
            UiEffectId::ResultBackRetry,
            UiEffectId::RoomBack,
            UiEffectId::WaitingBack,
            UiEffectId::MyRoomBack,
            UiEffectId::RoomSceneShortcut,
            UiEffectId::ShopCategoryTab,
            UiEffectId::ShopSubmenuTab,
            UiEffectId::RoomPage,
            UiEffectId::WaitingMapArrow,
            UiEffectId::ShopListScrollBackward,
            UiEffectId::ShopListScrollForward,
            UiEffectId::ShopThemeTab,
            UiEffectId::MyRoomWellPress,
            UiEffectId::MyRoomBagCellPress,
            UiEffectId::WaitingTeamPress,
            UiEffectId::RoomCreateMount,
            UiEffectId::ShopMasterGreeting(ShopGreeting::First),
            UiEffectId::ShopMasterGreeting(ShopGreeting::Second),
            UiEffectId::ShopMasterGreeting(ShopGreeting::Third),
        ] {
            let named = UiEffectId::from_slot(effect.slot())
                .expect("every pinned caller names a slot the reverse map knows");
            assert_eq!(
                named.slot(),
                effect.slot(),
                "the reverse map answers inside the caller's slot"
            );
            assert!(usize::from(effect.slot()) < UI_EFFECT_SLOT_COUNT);
        }
        assert_eq!(
            UiEffectId::from_slot(UiEffectId::OptionTabSwitch.slot()),
            Some(UiEffectId::DialogDecline),
            "slot 2 has three named callers; dialog decline is canonical"
        );
        assert_eq!(
            UiEffectId::from_slot(UiEffectId::ChannelRowJoin.slot()),
            Some(UiEffectId::ChannelRowJoin),
            "slot 9 has one named caller in this cluster: row join"
        );
        assert_eq!(
            UiEffectId::from_slot(UiEffectId::MusicShopExit.slot()),
            Some(UiEffectId::ChannelExit),
            "slot 23 has two named callers; channel exit is canonical"
        );
        assert_eq!(
            UiEffectId::from_slot(UiEffectId::EmblemPick.slot()),
            Some(UiEffectId::DialogAccept),
            "slot 1 has two named callers; dialog OK is canonical"
        );
        assert_eq!(
            UiEffectId::from_slot(UiEffectId::ShopCategoryTab.slot()),
            Some(UiEffectId::RoomSceneShortcut),
            "slot 0x0a has three named callers; the room shortcut is canonical"
        );
        assert_eq!(
            UiEffectId::from_slot(UiEffectId::WaitingMapArrow.slot()),
            Some(UiEffectId::RoomPage),
            "slot 6 has two named callers; room paging is canonical"
        );
        assert_eq!(
            UiEffectId::from_slot(UiEffectId::ResultBackRetry.slot()),
            Some(UiEffectId::ChannelExit),
            "slot 0x23 has several named callers; channel exit is canonical"
        );
    }

    /// Seam: pure slot table for the per-state cue arms; every variant's
    /// comment above carries the handler file offset and evidence id.
    /// Exe emitter `FUN_00551870` slot domain is `0..0x33`
    /// (`ev_de048ee24121e6981c9ed6aff2d88235f8af29ca70a5200d80c284c79282c52d`).
    #[test]
    fn per_state_cue_arms_name_their_pinned_slots() {
        // Exe pins (file offsets in `.text`, VA = file + 0x400000):
        // Result BACK/RETRY `FUN_004c2cf0` file `0xc2d34`/`0xc2e98`
        // slot `0x23`; Room BACK `FUN_0048fd20` file `0x8ff45` slot
        // `0x23`, shortcuts file `0x900ff` slot `0x0a`, paging file
        // `0x901f0`/`0x9024e` slot `6`; Waiting BACK/map
        // `FUN_004b81e0` file `0xb840c` slot `0x23`, file `0xb8344`
        // slot `6`; MyRoom BACK `FUN_004a3ee0` file `0xa4057` slot
        // `0x23`, well press `FUN_004a49f0` file `0xa4ab9` slot
        // `0x1f`; Shop tabs `FUN_00498bc0` file `0x98c8f` slot `0x0a`,
        // theme file `0x9941e` slot `0x1c`; shop scroll
        // `FUN_0049c640` file `0x9c653` slot `0x14`, `FUN_0049c840`
        // file `0x9c853` slot `0x13`. Evidence ids are cited per
        // variant in this module.
        assert_eq!(UiEffectId::ResultBackRetry.slot(), 0x23);
        assert_eq!(UiEffectId::RoomBack.slot(), 0x23);
        assert_eq!(UiEffectId::WaitingBack.slot(), 0x23);
        assert_eq!(UiEffectId::MyRoomBack.slot(), 0x23);
        assert_eq!(UiEffectId::RoomSceneShortcut.slot(), 0x0A);
        assert_eq!(UiEffectId::ShopCategoryTab.slot(), 0x0A);
        assert_eq!(UiEffectId::ShopSubmenuTab.slot(), 0x0A);
        assert_eq!(UiEffectId::RoomPage.slot(), 6);
        assert_eq!(UiEffectId::WaitingMapArrow.slot(), 6);
        assert_eq!(UiEffectId::ShopListScrollBackward.slot(), 0x13);
        assert_eq!(UiEffectId::ShopListScrollForward.slot(), 0x14);
        assert_eq!(UiEffectId::ShopThemeTab.slot(), 0x1C);
        assert_eq!(UiEffectId::MyRoomWellPress.slot(), 0x1F);
        // Bag-cell `0x18` (`FUN_004a3ee0`), team `0x21`
        // (`FUN_004b22d0`), CREATE mount `1` (`FUN_0048fd20` case
        // `0x13200007`): fresh batch evidence cited per variant.
        assert_eq!(UiEffectId::MyRoomBagCellPress.slot(), 0x18);
        assert_eq!(UiEffectId::WaitingTeamPress.slot(), 0x21);
        assert_eq!(UiEffectId::RoomCreateMount.slot(), 0x01);
    }

    /// Seam: pure slot equality. Exe Sound-tab slider apply calls
    /// `FUN_00551870(2,0)` (handler `FUN_0043b2b0`, file `0x43b552`);
    /// dialog decline shares slot 2 (`0x4345fc`/`0x434c4c`)
    /// (`ev_3b9c75e0e984ec8f910643ff9bc61365b26e84d4a9419d0a1dc0396919b53812`).
    #[test]
    fn slider_apply_and_dialog_decline_share_slot_two() {
        assert_eq!(
            UiEffectId::SliderApply.slot(),
            UiEffectId::DialogDecline.slot()
        );
        assert_eq!(UiEffectId::SliderApply.slot(), 2);
    }

    /// Seam: pure slot table. Exe option-sheet switch codes
    /// `0x25600018/19`, `0x2660000e/f`, `0x2f600010/11` re-enter each
    /// sheet's EXIT arm (`0x25200017`, `0x26200012`, `0x2f20000f`),
    /// which calls `FUN_00551870(2,0)`; ChannelRowJoin stays on slot 9
    /// (`FUN_00475260` at `0x47530d` calls `FUN_00551870(9,0)`)
    /// (`ev_3b9c75e0e984ec8f910643ff9bc61365b26e84d4a9419d0a1dc0396919b53812`,
    /// `ev_2f581ba4ac754afd7b0c8866210effb1cd2d8b814ef6bcce536000bc28b79af4`,
    /// `ev_38cd70ac729d3aa4671a943fdd6ea527b9824947ef7a46892a6c90a942dfb64d`).
    #[test]
    fn option_tab_switch_rides_the_exit_slot_two() {
        assert_eq!(UiEffectId::OptionTabSwitch.slot(), 2);
        assert_eq!(
            UiEffectId::OptionTabSwitch.slot(),
            UiEffectId::SliderApply.slot()
        );
        assert_eq!(UiEffectId::ChannelRowJoin.slot(), 9);
    }

    /// Seam: pure slot table. Exe Waiting MUSELECT `0x16200003` cues slot
    /// `0x22` in `FUN_004b2540`/`FUN_004b6620`/`FUN_004ac280`; MusicShop
    /// EXIT `0x1a200008` cues slot `0x23` in `FUN_004c7f70`
    /// (`ev_d16af81ddee5a2629e40cf70bcaae41432d971451b1cd39650f07819a7fb0b6d`,
    /// `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`).
    #[test]
    fn waiting_music_select_and_music_shop_exit_name_their_slots() {
        // Exe pins: MUSELECT `0x16200003` cues slot `0x22` in
        // `FUN_004b2540` (file `0xb2673`), `FUN_004b6620` (file
        // `0xb6a1c`) and `FUN_004ac280` (file `0xac456`); MusicShop
        // EXIT `0x1a200008` cues slot `0x23` in `FUN_004c7f70` (file
        // `0xc827b`). Evidence
        // `ev_d16af81ddee5a2629e40cf70bcaae41432d971451b1cd39650f07819a7fb0b6d`,
        // `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`.
        assert_eq!(UiEffectId::WaitingMusicSelect.slot(), 0x22);
        assert_eq!(UiEffectId::MusicShopExit.slot(), 0x23);
        assert_eq!(
            UiEffectId::MusicShopExit.slot(),
            UiEffectId::ChannelExit.slot()
        );
    }

    /// Seam: pure constant table. Exe `FUN_00498bc0` (file `0x98bc0`)
    /// cues `FUN_00551870(DAT_0067e018 + 0x28, 0)`, advances the global
    /// and wraps to 4 past 6; boot loader `FUN_00550db0` adds row-1 base
    /// `0x28` and the initial global value is 4
    /// (`ev_b236b6fb27b6987b6621cf0a97a232115de11ddc0f7446331dec113f5f370044`,
    /// `ev_82458183e7edcc8adbc30fbac48beab4093200016fbec6e62f45ad26b5f316fe`,
    /// `ev_a9fb8aefefa70e2a45105090df82976fd44527a81a7029fd83d4f64e1a2bfd3e`).
    #[test]
    fn shopmaster_greeting_names_the_three_npc_voice_slots() {
        // Exe pins: `FUN_00498bc0` (file `0x98bc0`) cues
        // `0x551870(DAT_0067e018 + 0x28, 0)`, advances the global and wraps
        // it to `4` past `6`; the boot loader (`FUN_00550db0`) adds row 1's
        // mode-2 base `0x28` to each `O2PlanetNPC.ojm` fetch ordinal. The
        // shipped value of `DAT_0067e018` is `4`. Evidence
        // `ev_b236b6fb27b6987b6621cf0a97a232115de11ddc0f7446331dec113f5f370044`,
        // `ev_82458183e7edcc8adbc30fbac48beab4093200016fbec6e62f45ad26b5f316fe`,
        // `ev_a9fb8aefefa70e2a45105090df82976fd44527a81a7029fd83d4f64e1a2bfd3e`.
        assert_eq!(NPC_VOICE_BANK_BASE, 0x28);
        assert_eq!(
            UiEffectId::ShopMasterGreeting(ShopGreeting::First).slot(),
            0x2c
        );
        assert_eq!(
            UiEffectId::ShopMasterGreeting(ShopGreeting::Second).slot(),
            0x2d
        );
        assert_eq!(
            UiEffectId::ShopMasterGreeting(ShopGreeting::Third).slot(),
            0x2e
        );
        assert_eq!(ShopGreeting::default(), ShopGreeting::First, "initial 4");
        assert_eq!(
            [
                ShopGreeting::First,
                ShopGreeting::First.next(),
                ShopGreeting::First.next().next(),
                ShopGreeting::First.next().next().next(),
            ],
            [
                ShopGreeting::First,
                ShopGreeting::Second,
                ShopGreeting::Third,
                ShopGreeting::First,
            ],
            "the press cycle is 4 -> 5 -> 6 -> 4"
        );
    }

    /// OPEN DEVIATION: the reverse map is a shell helper, not exe code.
    /// The emitter rejects slots outside `0..0x33`
    /// (`ev_de048ee24121e6981c9ed6aff2d88235f8af29ca70a5200d80c284c79282c52d`)
    /// but no static return value pins `from_slot`'s negative answers.
    /// Next evidence step: keep as seam guard over the pinned table.
    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn an_unpinned_or_out_of_range_slot_names_no_effect() {
        assert_eq!(UiEffectId::from_slot(0), None);
        assert_eq!(UiEffectId::from_slot(0x34), None);
        assert_eq!(UiEffectId::from_slot(0xFF), None);
    }
}
