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
    /// Option tab switch (exe `0x435b90` family), slot `0x09`.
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
}

impl UiEffectId {
    /// Exe cache slot carried by the emitter call.
    #[must_use]
    pub const fn slot(self) -> u8 {
        match self {
            Self::DialogAccept | Self::EmblemPick => 0x01,
            Self::DialogDecline | Self::SliderApply => 0x02,
            Self::PlanetExit => 0x05,
            Self::ChannelRowJoin | Self::OptionTabSwitch => 0x09,
            Self::ChannelExit | Self::MusicShopExit => 0x23,
            Self::WebAvatarNotice => 0x0D,
            Self::WaitingStart => 0x20,
            Self::WaitingMusicSelect => 0x22,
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
            0x0D => Some(Self::WebAvatarNotice),
            0x20 => Some(Self::WaitingStart),
            0x22 => Some(Self::WaitingMusicSelect),
            0x23 => Some(Self::ChannelExit),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{UiEffectId, UI_EFFECT_SLOT_COUNT};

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
            Some(UiEffectId::ChannelRowJoin),
            "slot 9 has two named callers; row join is canonical"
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
    }

    #[test]
    fn slider_apply_and_dialog_decline_share_slot_two() {
        assert_eq!(
            UiEffectId::SliderApply.slot(),
            UiEffectId::DialogDecline.slot()
        );
        assert_eq!(UiEffectId::SliderApply.slot(), 2);
    }

    #[test]
    fn tab_switch_and_channel_row_join_share_slot_nine() {
        assert_eq!(
            UiEffectId::OptionTabSwitch.slot(),
            UiEffectId::ChannelRowJoin.slot()
        );
        assert_eq!(UiEffectId::ChannelRowJoin.slot(), 9);
    }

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

    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn an_unpinned_or_out_of_range_slot_names_no_effect() {
        assert_eq!(UiEffectId::from_slot(0), None);
        assert_eq!(UiEffectId::from_slot(0x34), None);
        assert_eq!(UiEffectId::from_slot(0xFF), None);
    }
}
