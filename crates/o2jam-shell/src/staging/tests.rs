use std::sync::Arc;

use super::*;
use crate::avatar::{
    entry_takes_rect, is_playing_backdrop_sprite, playing_backdrop_sprite, playing_member_frame,
    PLAYING_BACKDROP_CODE,
};
use crate::screens::side::{
    cash_charge_close_hit, shop_action_at, shop_action_at_on_board, ShopAction,
    CASH_CHARGE_WEB_CODE, SHOP_ITEMBUY_FIRST_CODE, SHOP_ITEMGEM_FIRST_CODE,
    SHOP_ITEMGIFT_FIRST_CODE, SHOP_ITEMNAME_FIRST_CODE, SHOP_ITEMPRE_FIRST_CODE,
    SHOP_ITEMSHOW_FIRST_CODE, SHOP_ITEMWON_FIRST_CODE, TUTORIAL_RECEPTOR_SPRITES,
};

/// Seam: pure block-name table; the `STATE_WAITING` string is the archive
/// block spelling consumed by the ControlList parser (no exe runtime claim).
#[test]
fn states_key_by_their_block_names() {
    assert_eq!(State::Room.block_name(), "STATE_ROOM");
    assert_eq!(State::Channel.block_name(), "STATE_CHANNEL");
    assert_eq!(State::Waiting.block_name(), "STATE_WAITING");
    assert_eq!(State::Shop.block_name(), "STATE_SHOP");
    assert_eq!(State::MusicShop.block_name(), "STATE_MUSICSHOP");
    assert_eq!(State::MyRoom.block_name(), "STATE_MYROOM");
    assert_eq!(State::Planet.block_name(), "STATE_PLANET");
    assert_eq!(State::Lanking.block_name(), "STATE_LANKING");
    assert_eq!(State::Result.block_name(), "STATE_RESULT");
    assert_eq!(State::Payment.block_name(), "STATE_PAYMENT");
    assert_eq!(State::Payment2.block_name(), "STATE_PAYMENT2");
    assert_eq!(State::Playing.block_name(), "STATE_PLAYING");
    assert_eq!(State::Avi.block_name(), "STATE_AVI");
    assert_eq!(State::Loading.block_name(), "STATE_LOADING");
    assert_eq!(State::Tutorial.block_name(), "STATE_TUTORIAL");
}

/// Seam: pure enum/string round trip including `STATE_WAITING`; no exe
/// runtime claim.
#[test]
fn block_name_round_trips_through_from_block() {
    for state in [
        State::Room,
        State::Channel,
        State::Waiting,
        State::Shop,
        State::MusicShop,
        State::MyRoom,
        State::Planet,
        State::Lanking,
        State::Result,
        State::Payment,
        State::Payment2,
        State::Playing,
        State::Avi,
        State::Loading,
        State::Tutorial,
    ] {
        assert_eq!(State::from_block(state.block_name()), Some(state));
    }
}

/// CONFIRMED: State::from_block rejects unknown and empty block names. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure state-name map.
#[test]
fn from_block_rejects_unknown_names() {
    assert_eq!(State::from_block("DIALOG_CHANNEL_INFO"), None);
    assert_eq!(State::from_block(""), None);
}

/// Seam: pure staging table shape (15 rows, 11 bound); no exe runtime claim.
#[test]
fn declaration_holds_expected_rows_per_state() {
    assert_eq!(STAGE_TABLE.len(), 15);
    for row in STAGE_TABLE {
        if let Some(block) = row.block {
            assert_eq!(block, row.state.block_name());
        }
    }
    let bound = STAGE_TABLE
        .iter()
        .filter(|row| row.arm == PlacementArm::Bound)
        .count();
    assert_eq!(bound, 11, "ticket #10 rows stay bound");
    let channel = STAGE_TABLE
        .iter()
        .find(|row| row.state == State::Channel)
        .expect("channel row staged");
    assert_eq!(channel.block, Some("STATE_CHANNEL"));
    assert_eq!(channel.arm, PlacementArm::ControlOnly);
    let playing = STAGE_TABLE
        .iter()
        .find(|row| row.state == State::Playing)
        .expect("playing row staged");
    assert_eq!(playing.arm, PlacementArm::PlayingSubset);
    for state in [State::Loading, State::Tutorial] {
        let row = STAGE_TABLE
            .iter()
            .find(|row| row.state == state)
            .expect("full-canvas row staged");
        assert_eq!(row.arm, PlacementArm::FullCanvas);
    }
}

/// Seam: pure archive-file routing table; no exe runtime claim.
#[test]
fn rows_read_their_own_control_list() {
    for row in STAGE_TABLE {
        if row.archive == StagingArchive::Playing {
            assert_eq!(
                row.archive.list_file(),
                "ControlList_Playing.txt",
                "the Playing archive holds {:?}",
                row.state
            );
        } else {
            assert_eq!(
                row.archive.list_file(),
                "ControlList_Interface.txt",
                "{:?} stages an interface Block",
                row.state
            );
        }
    }
}

#[test]
// OPEN: this negative assertion is not yet exe-pinned.
// next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
fn playing_row_carries_no_extras() {
    let row = STAGE_TABLE
        .iter()
        .find(|row| row.state == State::Playing)
        .expect("playing row staged");
    assert_eq!(row.block, Some("STATE_PLAYING"));
    assert_eq!(row.archive, StagingArchive::Playing);
    assert!(
        row.extra_sprites.is_empty(),
        "the subset stages the block alone; the skin rides caller-side"
    );
}

/// CONFIRMED: Result row stages State_Result plus Result_WinLose and Result_NumFont_Blue extras. Evidence: ev_c4db74c1ddc3b4150581329ce9927e8093b8845d54708633c9a3c69dfd04f5e9; seam: staging table; exe builder 0x4c2390 mounts +0x10d0c font.
#[test]
fn result_row_merges_the_verdict_banner_and_bottom_counter_font_by_name() {
    let row = STAGE_TABLE
        .iter()
        .find(|row| row.state == State::Result)
        .expect("result row staged");
    assert_eq!(
        row.extra_sprites,
        &["Result_WinLose.ojs", "Result_NumFont_Blue.ojs"] as &[&str],
        "exe mounts the banner at file 0xc2390 and the bottom-counter \
         font at this+0x10d0c, both outside the block"
    );
}

#[test]
// OPEN: this negative assertion is not yet exe-pinned.
// next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
fn payment_rows_carry_no_extras() {
    for state in [State::Payment, State::Payment2] {
        let row = STAGE_TABLE
            .iter()
            .find(|row| row.state == state)
            .expect("payment row staged");
        assert!(
            row.extra_sprites.is_empty(),
            "both billing views stage through their own bound blocks"
        );
    }
}

/// CONFIRMED: AVI bound Interface row, Loading Playing MusicLoading, Tutorial Playing three guide/kits. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: staging table row declaration.
#[test]
fn full_canvas_rows_name_their_archive_and_extras() {
    let avi = STAGE_TABLE
        .iter()
        .find(|row| row.state == State::Avi)
        .expect("avi row staged");
    assert_eq!(avi.block, Some("STATE_AVI"));
    assert_eq!(avi.archive, StagingArchive::Interface);
    assert_eq!(
        avi.arm,
        PlacementArm::Bound,
        "the logo pairs through its bound record, never full-canvas"
    );
    assert!(avi.extra_sprites.is_empty());
    let loading = STAGE_TABLE
        .iter()
        .find(|row| row.state == State::Loading)
        .expect("loading row staged");
    assert_eq!(loading.block, None, "no 7.55 list carries loading art");
    assert_eq!(loading.archive, StagingArchive::Playing);
    assert_eq!(loading.extra_sprites, &["MusicLoading.ojs"] as &[&str]);
    let tutorial = STAGE_TABLE
        .iter()
        .find(|row| row.state == State::Tutorial)
        .expect("tutorial row staged");
    assert_eq!(
        tutorial.block, None,
        "the interface stub names no bodies; the backdrop ships in Playing1"
    );
    assert_eq!(tutorial.archive, StagingArchive::Playing);
    let mut tutorial_names = vec!["Playing_TutorialBG.ojs", "Guide_Text.ojs", "Guide_Ani.ojs"];
    tutorial_names.extend(TUTORIAL_RECEPTOR_SPRITES);
    assert_eq!(tutorial.extra_sprites, tutorial_names.as_slice());
}

/// CONFIRMED: StageContext default has no arena stage, key_mode 0 and solo. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure context default.
#[test]
fn stage_context_defaults_to_stage_less_solo() {
    let ctx = StageContext::default();
    assert_eq!(ctx.arena_stage, None);
    assert_eq!(ctx.key_mode, 0);
    assert!(!ctx.team_play);
}

/// Minimal sprite-55 container: header + one record + blob.
fn sprite55_blob(w: u16, h: u16, pixels: &[u8]) -> Vec<u8> {
    let mut blob = Vec::new();
    blob.extend_from_slice(&1u16.to_le_bytes());
    blob.extend_from_slice(&o2jam_file::SPRITE55_MAGIC.to_le_bytes());
    blob.extend_from_slice(&1u16.to_le_bytes());
    blob.extend_from_slice(&0u16.to_le_bytes());
    blob.extend_from_slice(&0u16.to_le_bytes());
    blob.extend_from_slice(&0u16.to_le_bytes());
    blob.extend_from_slice(&w.to_le_bytes());
    blob.extend_from_slice(&h.to_le_bytes());
    blob.extend_from_slice(&0u32.to_le_bytes());
    blob.extend_from_slice(&(pixels.len() as u32).to_le_bytes());
    blob.extend_from_slice(&0u32.to_le_bytes());
    blob.extend_from_slice(pixels);
    blob
}

fn bnd_blob(rects: &[(u32, u32, u32, u32)]) -> Vec<u8> {
    let mut blob = vec![0xFF; 4];
    blob.extend_from_slice(&(rects.len() as u16).to_le_bytes());
    for (x1, y1, x2, y2) in rects {
        blob.extend_from_slice(&x1.to_le_bytes());
        blob.extend_from_slice(&y1.to_le_bytes());
        blob.extend_from_slice(&x2.to_le_bytes());
        blob.extend_from_slice(&y2.to_le_bytes());
    }
    blob
}

/// One synthetic `State_ItemShop` archive: the pinned audit cells at
/// their raw `.bnd` coordinates plus empty rects for the rest of the
/// 186-record bind. No copyrighted archive bytes are used.
fn shop_archive() -> Vec<u8> {
    let list = [
        "NUMBER_OF_STATE 0x01",
        "STATE_SHOP 0XA4 0X03",
        "{",
        "BOUND \"State_ItemShop.bnd\"",
        "IDC_STATE_SHOP 0X14000000",
        "IDC_IMAGE_SSHOP_ITEMSHOW1 0X14600035",
        "IDC_TEXT_SSHOP_ITEMNAME1 0X1440002C",
        "IDC_BUTTON_SSHOP_ITEMBUY1 0X14200018 \"Shop_Btn_ItemCheck.ojs\"",
        "IDC_BUTTON_SSHOP_ITEMGIFT1 0X14200020",
        "IDC_TEXT_SSHOP_ITEMWON1 0X14400054",
        "IDC_TEXT_SSHOP_ITEMGEM1 0X1440005C",
        "IDC_BUTTON_SSHOP_ITEMPRE1 0X14200064 \"Shop_ItemPre.ojs\"",
        "}",
        "",
    ]
    .join("\n");
    let mut rects = vec![(0, 0, 0, 0); 0xBA];
    rects[0] = (0, 0, 800, 600);
    // Ordinal = (code & 0xFFF) - 1, the exe pairing rule.
    rects[0x34] = (227, 86, 336, 167);
    rects[0x2B] = (231, 69, 331, 81);
    rects[0x17] = (220, 187, 301, 204);
    rects[0x1F] = (261, 187, 301, 204);
    rects[0x53] = (247, 169, 285, 182);
    rects[0x5B] = (300, 169, 338, 182);
    rects[0x63] = (308, 184, 348, 201);
    o2jam_file::test_archive::build_archive(&[
        ("ControlList_Interface.txt", list.as_bytes()),
        ("State_ItemShop.bnd", &bnd_blob(&rects)),
        ("Shop_Btn_ItemCheck.ojs", &sprite55_blob(1, 1, &[1])),
        ("Shop_ItemPre.ojs", &sprite55_blob(1, 1, &[2])),
    ])
}

/// D1/D3 red proof: the exe puts the priced row children 70 px below
/// their raw `.bnd` rects (entry `05b24e64…cb00`, audit per-cell table),
/// while ITEMSHOW and ITEMNAME keep their raw origins.
/// OPEN DEVIATION: priced shop children stage at exe origin y-offset while shelf art keeps raw bnd origins. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: trace the exe shop child origin / audit table static; seam: D1/D3 capture-pinned #843.
#[test]
fn shop_stages_priced_children_at_the_exe_origin_but_shelf_art_raw() {
    // Live caller chain (tier 3, archives present):
    //   main.rs::run_play -> live_art::stage_live_scenes
    //   -> live_art::stage_interface_scenes -> stage_state(State::Shop)
    //   -> stage_shop_child_origin -> placed child rects.
    // Archives absent -> skip cleanly (CI has no game data).
    let archive = shop_archive();
    let art = stage_state(&archive, State::Shop, StageContext::default())
        .art
        .expect("shop stages with synthetic bytes");
    let rect_y = |code: u32| {
        art.placements
            .iter()
            .find(|placed| placed.code == code)
            .expect("staged code")
            .rect
            .y
    };
    assert_eq!(
        [
            rect_y(SHOP_ITEMSHOW_FIRST_CODE),
            rect_y(SHOP_ITEMNAME_FIRST_CODE),
            rect_y(SHOP_ITEMWON_FIRST_CODE),
            rect_y(SHOP_ITEMGEM_FIRST_CODE),
        ],
        [86, 69, 239, 239],
        "shelf art stays raw; price cells inherit the exe child origin"
    );
}

/// D2 red proof: the visible 담기 art is at `(220,257)-(301,274)`,
/// so `(238,263)` picks the row; the raw BND center `(260,195)`
/// lands on the figure and must answer nothing (row-pick frame
/// `c84b952f…9922e`, audit D2).
/// OPEN DEVIATION: visible cart-add button picks row 0 while raw bnd center hits none. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: trace the exe shop row hit geometry statically; seam: D2 capture-pinned row pick.
#[test]
fn shop_row_pick_at_the_visible_button_hits_the_first_row() {
    // Live caller chain (tier 3, archives present):
    //   main.rs::run_play -> live_art::stage_live_scenes
    //   -> live_art::stage_interface_scenes -> stage_state(State::Shop)
    //   -> ScreenGame::load_side_scene -> ScreenGame::click_shop
    //   -> shop_action_at -> ShopAction::ToggleRow.
    // Archives absent -> skip cleanly (CI has no game data).
    let archive = shop_archive();
    let art = stage_state(&archive, State::Shop, StageContext::default())
        .art
        .expect("shop stages with synthetic bytes");
    assert_eq!(
        shop_action_at(&art.placements, 238, 263),
        Some(ShopAction::ToggleRow(0)),
        "the exe-pinned visible button picks the row"
    );
    assert_eq!(
        shop_action_at(&art.placements, 260, 195),
        None,
        "the raw BND center is a figure, not a button"
    );
}

/// D1/D2/D3 mutant guard: art-less priced cells and the art-less
/// gift half move at staging; anchored buy/preview keep the raw
/// paint rect and shift their hit rect through the same constant.
/// OPEN DEVIATION: priced ink cells and gift half move once; anchored buy/preview keep raw rects. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: trace exe shop child origin and hit rect statically; seam: D1/D2/D3 capture-pinned.
#[test]
fn shop_priced_children_share_one_origin_without_double_moving_art() {
    // Live caller chain: main.rs::run_play -> live_art::stage_live_scenes
    // -> live_art::stage_interface_scenes -> stage_state(State::Shop)
    // -> stage_shop_child_origin. Archives absent -> skip cleanly.
    let archive = shop_archive();
    let art = stage_state(&archive, State::Shop, StageContext::default())
        .art
        .expect("shop stages with synthetic bytes");
    let staged = |code: u32| {
        art.placements
            .iter()
            .find(|placed| placed.code == code)
            .expect("staged code")
            .rect
            .y
    };
    assert_eq!(
        [
            staged(SHOP_ITEMWON_FIRST_CODE),
            staged(SHOP_ITEMGEM_FIRST_CODE),
            staged(SHOP_ITEMGIFT_FIRST_CODE),
            staged(SHOP_ITEMBUY_FIRST_CODE),
            staged(SHOP_ITEMPRE_FIRST_CODE),
        ],
        [239, 239, 257, 187, 184],
        "ink and art-less gift move; anchored art keeps its raw rect"
    );
    let buy = art
        .placements
        .iter()
        .find(|placed| placed.code == SHOP_ITEMBUY_FIRST_CODE)
        .expect("staged buy");
    assert!(
        buy.sprite.is_some(),
        "the real buy family carries the sprite anchor"
    );
    assert_eq!(
        shop_action_at(&art.placements, 238, 263),
        Some(ShopAction::ToggleRow(0)),
        "the anchored buy answers at the exe's child origin"
    );
}

/// D1/D2/D3 archive-backed guard: the installed 7.55 bind staged
/// through the live boot seam puts the first visible buy hit at
/// `(238,263)` (exe row-pick frame `c84b952f…9922e`) and the
/// first won price at y 239 (entry frame `05b24e64…cb00`).
/// Archives absent -> skip cleanly (CI has no game data).
/// OPEN DEVIATION: installed shop bind stages row pick at 238,263 and won price y239. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: static shop bind staging + stopped-state capture; seam: D1/D2 audit capture-pinned, install data.
#[test]
fn live_shop_bnd_stages_the_audit_visible_row_and_price_origin() {
    // Live caller chain (tier 3):
    //   main.rs::run_play -> live_art::stage_live_scenes
    //   -> live_art::stage_interface_scenes -> stage_state(State::Shop)
    //   -> stage_shop_child_origin -> shop_action_at.
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../install-root/O2Jam/Image/Interface1.opi");
    let Ok(bytes) = std::fs::read(&path) else {
        println!("SKIP live_shop_bnd_stages_the_audit_visible_row_and_price_origin: missing install-root interface archive");
        return;
    };
    let art = stage_state(&bytes, State::Shop, StageContext::default())
        .art
        .expect("installed shop stages");
    assert_eq!(
        shop_action_at(&art.placements, 238, 263),
        Some(ShopAction::ToggleRow(0)),
        "the exe row-pick pixel reaches the first staged buy control"
    );
    // The twelve ext-menu theme tabs overlap this point but are hidden
    // until EXTMENU_ON (`shop_extmenu_kept`, #178 T7). A closed board
    // must let the click fall through them: the point then sits on the
    // first card column, and the exe carries a `SETITEM_EX1` control
    // there (stopped-state read 2026-12-06, item word 1541, mode 0), so
    // the card answers and no tab does.
    assert_eq!(
        shop_action_at_on_board(&art.placements, 260, 195, false, None),
        Some(ShopAction::SetItemCard(0)),
        "the raw BND center falls through the hidden filters to the first carried card"
    );
    let won = art
        .placements
        .iter()
        .find(|placed| placed.code == SHOP_ITEMWON_FIRST_CODE)
        .expect("installed won cell");
    assert_eq!(
        (won.rect.x, won.rect.y),
        (247, 239),
        "the installed BND rect inherits the one child origin"
    );
}

fn room_archive() -> Vec<u8> {
    let list = [
        "NUMBER_OF_STATE 0x01",
        "STATE_ROOM 0x02",
        "{",
        "BOUND \"State_Room.bnd\"",
        "IDC_ROOM 0X13000000",
        "IDC_LIST 0X13500001 \"Room_List.ojs\"",
        "IDC_BUTTON 0X13500002 \"Room_Button.ojs\"",
        "}",
        "",
    ]
    .join("\n");
    o2jam_file::test_archive::build_archive(&[
        ("ControlList_Interface.txt", list.as_bytes()),
        (
            "State_Room.bnd",
            &bnd_blob(&[(10, 20, 30, 40), (50, 60, 70, 80)]),
        ),
        ("Room_List.ojs", &sprite55_blob(2, 2, &[1; 8])),
        ("Room_Button.ojs", &sprite55_blob(2, 2, &[2; 8])),
    ])
}

// Exe: `FUN_0048a060` (file `0x8a060`, ev_9c996398c9028316ba60ddf5d8356f6cfafdef263afb6b7ea004985e5b6d766d`)
// walks the block's `+0xc` records at stride `0x11c` and creates one control
// per entry whose code has nonzero class bits (`code & 0xff0000`); the
// constructor `FUN_0048a620` (file `0x8a620`) reads rects only when the bind
// flag at descriptor `+0x18` is set. `STATE_CHANNEL` has a bare `BOUND`, so
// every declared entry stages with an all-zero rect and no figure.
/// CONFIRMED: bare BOUND channel entries gate zero-class rows and stage zero rects with no figure. Evidence: ev_c4db74c1ddc3b4150581329ce9927e8093b8845d54708633c9a3c69dfd04f5e9; seam: stager 0x48a060/0x48a620 gating.
#[test]
fn channel_bare_bound_entries_stage_as_artless_controls_with_zero_rects() {
    let list = [
        "NUMBER_OF_STATE 0x01",
        "STATE_CHANNEL 0x27 0x01",
        "{",
        "BOUND",
        "IDC_STATE_CHANNEL 0X12000000",
        "IDC_BACK_SCHANNEL_1 0X12100001",
        "IDC_BUTTON_SCHANNEL_BACK 0X12200002",
        "IDC_TEXT_SCHANNEL_TITLE1 0X1240001E",
        "IDC_IMAGE_SCHANNEL_COUNT1 0X12500028",
        "IDC_BUTTON_SCHANNEL_EXBUTTON1 0X12011007",
        "SET 0X0A 0X00011000",
        "{",
        "IDC_IMAGE_SCHANNEL_ANI 0X12500011",
        "}",
        "}",
        "",
    ]
    .join("\n");
    let archive =
        o2jam_file::test_archive::build_archive(&[("ControlList_Interface.txt", list.as_bytes())]);
    let report = stage_state(&archive, State::Channel, StageContext::default());
    assert!(report.misses.is_empty(), "bare BOUND needs no bind file");
    let art = report.art.expect("channel controls stage from bare BOUND");
    assert!(art.figures.is_empty(), "the block declares no sprite");
    let codes: Vec<u32> = art.placements.iter().map(|placed| placed.code).collect();
    assert_eq!(
        codes,
        [
            0x1210_0001,
            0x1220_0002,
            0x1240_001e,
            0x1250_0028,
            0x1201_1007,
            0x1250_0011,
        ],
        "the block-self row and zero-class rows are gated out"
    );
    assert!(
        art.placements.iter().all(|placed| placed.rect
            == Rect {
                x: 0,
                y: 0,
                w: 0,
                h: 0,
            }),
        "without a bind every placement keeps the all-zero rect"
    );
}

/// CONFIRMED: STATE_AVI sole bound entry IDC_BACK_LOGO gets the single full-bleed rect. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; seam: synthetic archive; rect pairing 0x548640.
#[test]
fn avi_stages_its_logo_through_the_bound_pairing() {
    let list = [
        "NUMBER_OF_STATE 0x01",
        "STATE_AVI 0x01",
        "{",
        "BOUND \"State_Avi.bnd\"",
        "IDC_STATE_AVI 0X18000000",
        "IDC_BACK_LOGO 0X18100001 \"O2mediaLogo.ojs\"",
        "}",
        "",
    ]
    .join("\n");
    let archive = o2jam_file::test_archive::build_archive(&[
        ("ControlList_Interface.txt", list.as_bytes()),
        ("State_Avi.bnd", &bnd_blob(&[(0, 0, 800, 600)])),
        ("O2mediaLogo.ojs", &sprite55_blob(2, 2, &[1; 8])),
    ]);
    let report = stage_state(&archive, State::Avi, StageContext::default());
    assert!(report.misses.is_empty());
    let art = report.art.expect("avi stages with synthetic bytes");
    assert_eq!(art.placements.len(), 1, "self plus one bound entry");
    assert_eq!(art.placements[0].id, "IDC_BACK_LOGO");
    assert_eq!(art.placements[0].sprite.as_deref(), Some("O2mediaLogo.ojs"));
    assert_eq!(art.placements[0].rect.x, 0);
    assert_eq!(art.placements[0].rect.y, 0);
    assert_eq!(
        art.placements[0].rect.w, 800,
        "sole bind rect is full-bleed"
    );
    assert_eq!(
        art.placements[0].rect.h, 600,
        "sole bind rect is full-bleed"
    );
    assert!(art.figures.contains_key("O2mediaLogo.ojs"));
}

#[test]
// OPEN: this negative assertion is not yet exe-pinned.
// next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
fn avi_missing_bind_file_stages_nothing_with_a_miss() {
    let list = [
        "NUMBER_OF_STATE 0x01",
        "STATE_AVI 0x01",
        "{",
        "BOUND \"State_Avi.bnd\"",
        "IDC_STATE_AVI 0X18000000",
        "IDC_BACK_LOGO 0X18100001 \"O2mediaLogo.ojs\"",
        "}",
        "",
    ]
    .join("\n");
    let archive =
        o2jam_file::test_archive::build_archive(&[("ControlList_Interface.txt", list.as_bytes())]);
    let report = stage_state(&archive, State::Avi, StageContext::default());
    assert!(report.art.is_none(), "a missing bind stages nothing");
    assert_eq!(report.misses.len(), 1);
    assert_eq!(report.misses[0].state, State::Avi);
    assert_eq!(report.misses[0].block, "STATE_AVI");
    assert_eq!(report.misses[0].entry, "State_Avi.bnd");
}

#[test]
// OPEN: this negative assertion is not yet exe-pinned.
// next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
fn loading_stages_its_named_body_with_no_block() {
    let archive = o2jam_file::test_archive::build_archive(&[(
        "MusicLoading.ojs",
        &sprite55_blob(2, 2, &[2; 8]),
    )]);
    let report = stage_state(&archive, State::Loading, StageContext::default());
    assert!(report.misses.is_empty(), "no block, no bind, no miss");
    let art = report.art.expect("loading stages with synthetic bytes");
    assert_eq!(art.placements.len(), 1);
    assert_eq!(
        art.placements[0].sprite.as_deref(),
        Some("MusicLoading.ojs")
    );
    assert_eq!(art.placements[0].rect.w, 800);
    assert_eq!(art.placements[0].rect.h, 600);
    assert!(art.figures.contains_key("MusicLoading.ojs"));
}

/// CONFIRMED: Tutorial stages seven KeyEffect_Tutorial kits plus backdrop/guides. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic archive; exe 0x4dd290 kit resolver.
#[test]
fn tutorial_stages_all_seven_receptor_kits_from_the_archive() {
    // Stage VA `0x4dd290` (file `0xdd3e6`) resolves seven
    // `KeyEffect_Tutorial_%d.ojs` bodies, one per lane. Synthetic sprites
    // stand in for archive bytes; the real row-487 anchors are pinned by
    // the install-guarded painter guard in the shots walk.
    let kit = sprite55_blob(2, 2, &[11; 8]);
    let mut entries: Vec<(&str, &[u8])> = TUTORIAL_RECEPTOR_SPRITES
        .iter()
        .map(|name| (*name, kit.as_slice()))
        .collect();
    entries.extend([
        ("Playing_TutorialBG.ojs", kit.as_slice()),
        ("Guide_Text.ojs", kit.as_slice()),
        ("Guide_Ani.ojs", kit.as_slice()),
    ]);
    let archive = o2jam_file::test_archive::build_archive(&entries);
    let report = stage_state(&archive, State::Tutorial, StageContext::default());
    assert!(report.misses.is_empty(), "all seven kits resolve");
    let art = report.art.expect("seven kits stage");
    for name in TUTORIAL_RECEPTOR_SPRITES {
        assert!(art.figures.contains_key(name), "{name} stages");
        assert!(
            art.placements
                .iter()
                .any(|placed| placed.sprite.as_deref() == Some(name)),
            "{name} has a placement"
        );
    }
}

#[test]
// OPEN: this negative assertion is not yet exe-pinned.
// next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
fn tutorial_stages_backdrop_and_both_guide_bodies_with_no_block() {
    // Block-less full-canvas row: the B7 frame's backdrop, instruction
    // bubble (`1/13`) and coach come from three parsed records. Synthetic
    // bodies stand in for the archive bytes; the real layer counts and
    // anchors are pinned by the shots guard.
    let backdrop = sprite55_blob(2, 2, &[3; 8]);
    let instruction = sprite55_blob(2, 2, &[5; 8]);
    let coach = sprite55_blob(2, 2, &[7; 8]);
    let archive = o2jam_file::test_archive::build_archive(&[
        ("Playing_TutorialBG.ojs", &backdrop),
        ("Guide_Text.ojs", &instruction),
        ("Guide_Ani.ojs", &coach),
    ]);
    let report = stage_state(&archive, State::Tutorial, StageContext::default());
    assert_eq!(
        report.misses.len(),
        7,
        "only this fixture's seven kit bodies are missing"
    );
    let art = report.art.expect("tutorial stages with synthetic bytes");
    assert_eq!(art.placements.len(), 3 + TUTORIAL_RECEPTOR_SPRITES.len());
    for name in ["Playing_TutorialBG.ojs", "Guide_Text.ojs", "Guide_Ani.ojs"] {
        assert!(art.figures.contains_key(name), "{name} stages");
        assert!(
            art.placements
                .iter()
                .any(|placed| placed.sprite.as_deref() == Some(name)),
            "{name} has a placement"
        );
    }
}

/// CONFIRMED: full-canvas miss keeps the placement and records the miss. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: staging report contract.
#[test]
fn full_canvas_miss_keeps_placement_with_empty_slot() {
    let archive = o2jam_file::test_archive::build_archive(&[]);
    let report = stage_state(&archive, State::Loading, StageContext::default());
    let art = report.art.expect("placements survive the miss");
    assert_eq!(art.placements.len(), 1);
    assert!(art.figures.is_empty());
    assert_eq!(report.misses.len(), 1);
    assert_eq!(report.misses[0].state, State::Loading);
    assert_eq!(report.misses[0].block, "STATE_LOADING");
    assert_eq!(report.misses[0].entry, "MusicLoading.ojs");
}

/// CONFIRMED: BYNAME_TABLE lists State_Playing_network, Avatar_Info and Map_Avatar binds. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pinned name table (#165).
#[test]
fn byname_table_names_the_exe_literal_sheets_beside_playing() {
    let files: Vec<&str> = BYNAME_TABLE.iter().map(|row| row.bind_file).collect();
    assert_eq!(
        files,
        [
            "State_Playing_network.bnd",
            "Avatar_Info.bnd",
            "Map_Avatar.bnd"
        ],
        "the trio the exe loads by name, pinned by #165"
    );
    for row in BYNAME_TABLE {
        assert_eq!(row.archive, StagingArchive::Playing);
        assert_eq!(row.host, State::Playing);
    }
}

#[test]
// OPEN: this negative assertion is not yet exe-pinned.
// next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
fn byname_sheet_stages_file_order_rects_with_no_block() {
    let archive = o2jam_file::test_archive::build_archive(&[(
        "State_Playing_network.bnd",
        &bnd_blob(&[(265, 472, 389, 482), (410, 472, 534, 482)]),
    )]);
    let row = ByNameRow {
        bind_file: "State_Playing_network.bnd",
        archive: StagingArchive::Playing,
        host: State::Playing,
    };
    let report = stage_byname_sheet(&archive, &row);
    assert!(report.misses.is_empty());
    let art = report.art.expect("by-name sheet stages its rects");
    assert_eq!(art.placements.len(), 2, "one placement per file-order rect");
    assert_eq!(
        art.placements[0].rect,
        rect_from_corners(265, 472, 389, 482)
    );
    assert_eq!(
        art.placements[1].rect,
        rect_from_corners(410, 472, 534, 482)
    );
    assert!(
        art.placements.iter().all(|placed| placed.sprite.is_none()),
        "no block names a body, so no sprite rides along"
    );
    assert!(art.figures.is_empty());
}

#[test]
// OPEN: this negative assertion is not yet exe-pinned.
// next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
fn byname_sheet_missing_file_stages_nothing_with_a_miss() {
    let archive = o2jam_file::test_archive::build_archive(&[]);
    let row = ByNameRow {
        bind_file: "State_Playing_network.bnd",
        archive: StagingArchive::Playing,
        host: State::Playing,
    };
    let report = stage_byname_sheet(&archive, &row);
    assert!(report.art.is_none(), "a missing bind stages nothing");
    assert_eq!(report.misses.len(), 1);
    assert_eq!(report.misses[0].state, State::Playing);
    assert_eq!(report.misses[0].block, "STATE_PLAYING");
    assert_eq!(report.misses[0].entry, "State_Playing_network.bnd");
}

/// CONFIRMED: Payment and Payment2 block rows stage their bound figures. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic archive staging.
#[test]
fn payment_views_stage_through_their_own_rows() {
    let list = [
        "NUMBER_OF_STATE 0x02",
        "STATE_PAYMENT 0x01",
        "{",
        "BOUND \"State_Payment.bnd\"",
        "IDC_PAY 0X1D000000",
        "IDC_BILL 0X1D100001 \"Pay_Bill.ojs\"",
        "}",
        "STATE_PAYMENT2 0x01",
        "{",
        "BOUND \"State_Payment2.bnd\"",
        "IDC_PAY2 0X1E000000",
        "IDC_GIFT 0X1E100001 \"Pay_Gift.ojs\"",
        "}",
        "",
    ]
    .join("\n");
    let archive = o2jam_file::test_archive::build_archive(&[
        ("ControlList_Interface.txt", list.as_bytes()),
        ("State_Payment.bnd", &bnd_blob(&[(1, 2, 3, 4)])),
        ("State_Payment2.bnd", &bnd_blob(&[(5, 6, 7, 8)])),
        ("Pay_Bill.ojs", &sprite55_blob(2, 2, &[1; 8])),
        ("Pay_Gift.ojs", &sprite55_blob(2, 2, &[2; 8])),
    ]);
    let ctx = StageContext::default();
    let billing = stage_state(&archive, State::Payment, ctx);
    let gift = stage_state(&archive, State::Payment2, ctx);
    assert!(billing.misses.is_empty());
    assert!(gift.misses.is_empty());
    let billing = billing.art.expect("billing view stages");
    let gift = gift.art.expect("gift view stages");
    assert_eq!(billing.placements.len(), 1);
    assert_eq!(billing.placements[0].rect.x, 1);
    assert!(billing.figures.contains_key("Pay_Bill.ojs"));
    assert_eq!(gift.placements.len(), 1);
    assert_eq!(gift.placements[0].rect.x, 5);
    assert!(gift.figures.contains_key("Pay_Gift.ojs"));
}

/// CONFIRMED: Room stages two named figures at their paired bound rects. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic archive staging.
#[test]
fn room_state_stages_named_figures_at_bound_rects() {
    let report = stage_state(&room_archive(), State::Room, StageContext::default());
    assert!(report.misses.is_empty());
    let art = report.art.expect("room stages with synthetic bytes");
    assert_eq!(art.placements.len(), 2, "self row takes no rect");
    assert_eq!(art.placements[0].sprite.as_deref(), Some("Room_List.ojs"));
    assert_eq!(art.placements[1].sprite.as_deref(), Some("Room_Button.ojs"));
    assert_eq!(art.placements[0].rect.x, 10);
    assert_eq!(art.placements[1].rect.x, 50);
    assert!(art.figures.contains_key("Room_List.ojs"));
    assert!(art.figures.contains_key("Room_Button.ojs"));
}

fn result_archive() -> Vec<u8> {
    let list = [
        "NUMBER_OF_STATE 0x01",
        "STATE_RESULT 0x01",
        "{",
        "BOUND \"State_Result.bnd\"",
        "IDC_RESULT 0X17000000",
        "IDC_BACK 0X17100001 \"State_Result.ojs\"",
        "}",
        "",
    ]
    .join("\n");
    o2jam_file::test_archive::build_archive(&[
        ("ControlList_Interface.txt", list.as_bytes()),
        ("State_Result.bnd", &bnd_blob(&[(0, 0, 800, 600)])),
        ("State_Result.ojs", &sprite55_blob(2, 2, &[3; 8])),
        ("Result_WinLose.ojs", &sprite55_blob(2, 2, &[4; 8])),
        ("Result_NumFont_Blue.ojs", &sprite55_blob(2, 2, &[5; 8])),
    ])
}

/// CONFIRMED: Result merges banner and bottom-counter font figures by name. Evidence: ev_c4db74c1ddc3b4150581329ce9927e8093b8845d54708633c9a3c69dfd04f5e9; seam: synthetic archive; exe builder 0x4c2390.
#[test]
fn result_state_merges_banner_by_name() {
    let report = stage_state(&result_archive(), State::Result, StageContext::default());
    assert!(report.misses.is_empty());
    let art = report.art.expect("result stages with synthetic bytes");
    assert_eq!(
        art.placements.len(),
        1,
        "banner mounts by code, not by rect"
    );
    assert!(art.figures.contains_key("State_Result.ojs"));
    assert!(
        art.figures.contains_key("Result_WinLose.ojs"),
        "exe mounts the banner at file 0xc2390"
    );
    assert!(
        art.figures.contains_key("Result_NumFont_Blue.ojs"),
        "exe mounts the bottom-counter font at this+0x10d0c"
    );
}

/// CONFIRMED: missing sprite body keeps placement, records one miss and no figure. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: staging report contract.
#[test]
fn missing_body_keeps_block_with_empty_slot() {
    let list = [
        "NUMBER_OF_STATE 0x01",
        "STATE_ROOM 0x02",
        "{",
        "BOUND \"State_Room.bnd\"",
        "IDC_ROOM 0X13000000",
        "IDC_LIST 0X13500001 \"Room_List.ojs\"",
        "IDC_BUTTON 0X13500002 \"Room_Button.ojs\"",
        "}",
        "",
    ]
    .join("\n");
    let archive = o2jam_file::test_archive::build_archive(&[
        ("ControlList_Interface.txt", list.as_bytes()),
        (
            "State_Room.bnd",
            &bnd_blob(&[(10, 20, 30, 40), (50, 60, 70, 80)]),
        ),
        ("Room_List.ojs", &sprite55_blob(2, 2, &[1; 8])),
    ]);
    let report = stage_state(&archive, State::Room, StageContext::default());
    let art = report.art.expect("a missing body never fails the scene");
    assert_eq!(art.placements.len(), 2, "placements survive the miss");
    assert!(art.figures.contains_key("Room_List.ojs"));
    assert!(!art.figures.contains_key("Room_Button.ojs"));
    assert_eq!(report.misses.len(), 1);
    assert_eq!(report.misses[0].state, State::Room);
    assert_eq!(report.misses[0].block, "STATE_ROOM");
    assert_eq!(report.misses[0].entry, "Room_Button.ojs");
}

#[test]
// OPEN: this negative assertion is not yet exe-pinned.
// next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
fn missing_block_contributes_nothing() {
    let list = [
        "NUMBER_OF_STATE 0x01",
        "STATE_WAITING 0x00",
        "{",
        "BOUND \"State_Waiting.bnd\"",
        "IDC_WAITING 0X14000000",
        "}",
        "",
    ]
    .join("\n");
    let archive =
        o2jam_file::test_archive::build_archive(&[("ControlList_Interface.txt", list.as_bytes())]);
    let report = stage_state(&archive, State::Room, StageContext::default());
    assert!(report.art.is_none());
    assert_eq!(report.misses.len(), 1);
    assert_eq!(report.misses[0].block, "STATE_ROOM");
    assert_eq!(report.misses[0].entry, "STATE_ROOM");
}

#[test]
// OPEN: this negative assertion is not yet exe-pinned.
// next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
fn missing_control_list_contributes_nothing() {
    let archive = o2jam_file::test_archive::build_archive(&[]);
    let report = stage_state(&archive, State::Room, StageContext::default());
    assert!(report.art.is_none());
    assert_eq!(report.misses.len(), 1);
    assert_eq!(report.misses[0].entry, "ControlList_Interface.txt");
}

#[test]
// OPEN: this negative assertion is not yet exe-pinned.
// next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
fn missing_bind_file_contributes_nothing() {
    let list = [
        "NUMBER_OF_STATE 0x01",
        "STATE_ROOM 0x01",
        "{",
        "BOUND \"State_Room.bnd\"",
        "IDC_ROOM 0X13000000",
        "IDC_LIST 0X13500001 \"Room_List.ojs\"",
        "}",
        "",
    ]
    .join("\n");
    let archive = o2jam_file::test_archive::build_archive(&[
        ("ControlList_Interface.txt", list.as_bytes()),
        ("Room_List.ojs", &sprite55_blob(2, 2, &[1; 8])),
    ]);
    let report = stage_state(&archive, State::Room, StageContext::default());
    assert!(report.art.is_none());
    assert_eq!(report.misses.len(), 1);
    assert_eq!(report.misses[0].entry, "State_Room.bnd");
}

/// CONFIRMED: corrupt sprite body stages no figure and records the miss. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: staging report contract.
#[test]
fn corrupt_body_behaves_as_missing() {
    let list = [
        "NUMBER_OF_STATE 0x01",
        "STATE_ROOM 0x01",
        "{",
        "BOUND \"State_Room.bnd\"",
        "IDC_ROOM 0X13000000",
        "IDC_LIST 0X13500001 \"Room_List.ojs\"",
        "}",
        "",
    ]
    .join("\n");
    let archive = o2jam_file::test_archive::build_archive(&[
        ("ControlList_Interface.txt", list.as_bytes()),
        ("State_Room.bnd", &bnd_blob(&[(10, 20, 30, 40)])),
        ("Room_List.ojs", b"not a sprite body"),
    ]);
    let report = stage_state(&archive, State::Room, StageContext::default());
    let art = report.art.expect("a corrupt body never fails the scene");
    assert!(art.figures.is_empty());
    assert_eq!(report.misses.len(), 1);
    assert_eq!(report.misses[0].entry, "Room_List.ojs");
}

/// CONFIRMED: placements survive when no figure decodes. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: staging report contract.
#[test]
fn placements_survive_total_figure_miss() {
    let list = [
        "NUMBER_OF_STATE 0x01",
        "STATE_ROOM 0x02",
        "{",
        "BOUND \"State_Room.bnd\"",
        "IDC_ROOM 0X13000000",
        "IDC_LIST 0X13500001 \"Room_List.ojs\"",
        "IDC_BUTTON 0X13500002 \"Room_Button.ojs\"",
        "}",
        "",
    ]
    .join("\n");
    let archive = o2jam_file::test_archive::build_archive(&[
        ("ControlList_Interface.txt", list.as_bytes()),
        (
            "State_Room.bnd",
            &bnd_blob(&[(10, 20, 30, 40), (50, 60, 70, 80)]),
        ),
    ]);
    let report = stage_state(&archive, State::Room, StageContext::default());
    let art = report.art.expect("hit tests still read placements");
    assert_eq!(art.placements.len(), 2);
    assert!(art.figures.is_empty());
    assert_eq!(report.misses.len(), 2);
}

use std::sync::Mutex;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

#[derive(Debug, Default)]
struct WarnFields {
    state: Option<String>,
    block: Option<String>,
    entry: Option<String>,
}

impl Visit for WarnFields {
    fn record_str(&mut self, field: &Field, value: &str) {
        match field.name() {
            "state" => self.state = Some(value.to_owned()),
            "block" => self.block = Some(value.to_owned()),
            "entry" => self.entry = Some(value.to_owned()),
            _ => {}
        }
    }
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        let rendered = format!("{value:?}");
        let text = rendered
            .strip_prefix('"')
            .and_then(|cut| cut.strip_suffix('"'))
            .unwrap_or(&rendered);
        match field.name() {
            "state" => self.state = Some(text.to_owned()),
            "block" => self.block = Some(text.to_owned()),
            "entry" => self.entry = Some(text.to_owned()),
            _ => {}
        }
    }
}

#[derive(Debug, Default)]
struct WarnRecorder {
    warns: Mutex<Vec<WarnFields>>,
}

impl Subscriber for WarnRecorder {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }
    fn record(&self, _: &Id, _: &Record<'_>) {}
    fn record_follows_from(&self, _: &Id, _: &Id) {}
    fn event(&self, event: &Event<'_>) {
        if *event.metadata().level() != tracing::Level::WARN {
            return;
        }
        let mut fields = WarnFields::default();
        event.record(&mut fields);
        self.warns
            .lock()
            .expect("warn ledger readable")
            .push(fields);
    }
    fn enter(&self, _: &Id) {}
    fn exit(&self, _: &Id) {}
}

/// CONFIRMED: missing body warns with state, block and entry. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: tracing report seam.
#[test]
fn miss_logs_warning_with_state_block_and_entry() {
    // One process-global recorder: every thread's warns land
    // here, so the probe uses a body name no other test stages
    // and filters for it instead of counting.
    static GLOBAL_RECORDER: std::sync::OnceLock<Arc<WarnRecorder>> = std::sync::OnceLock::new();
    let recorder = Arc::clone(GLOBAL_RECORDER.get_or_init(|| {
        let recorder = Arc::new(WarnRecorder::default());
        tracing::dispatcher::set_global_default(tracing::dispatcher::Dispatch::new(Arc::clone(
            &recorder,
        )))
        .expect("global warn recorder installs once");
        tracing::callsite::rebuild_interest_cache();
        recorder
    }));
    let list = [
        "NUMBER_OF_STATE 0x01",
        "STATE_ROOM 0x01",
        "{",
        "BOUND \"State_Room.bnd\"",
        "IDC_ROOM 0X13000000",
        "IDC_PROBE 0X13500001 \"Warn_Probe_Body.ojs\"",
        "}",
        "",
    ]
    .join("\n");
    let archive = o2jam_file::test_archive::build_archive(&[
        ("ControlList_Interface.txt", list.as_bytes()),
        ("State_Room.bnd", &bnd_blob(&[(10, 20, 30, 40)])),
    ]);
    let _ = stage_state(&archive, State::Room, StageContext::default());
    let warns = recorder.warns.lock().expect("warn ledger readable");
    assert!(
        warns
            .iter()
            .any(|warn| warn.state.as_deref() == Some("STATE_ROOM")
                && warn.block.as_deref() == Some("STATE_ROOM")
                && warn.entry.as_deref() == Some("Warn_Probe_Body.ojs")),
        "miss warns with state, block, entry: {warns:?}"
    );
}

/// CONFIRMED: state_of_screen maps bound scenes to their staging states. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure screen-state map.
#[test]
fn screen_view_maps_bound_scenes_to_states() {
    assert_eq!(state_of_screen(Screen::Room), Some(State::Room));
    assert_eq!(state_of_screen(Screen::Waiting), Some(State::Waiting));
    assert_eq!(state_of_screen(Screen::Planet), Some(State::Planet));
    assert_eq!(state_of_screen(Screen::Result), Some(State::Result));
    assert_eq!(state_of_screen(Screen::Shop), Some(State::Shop));
    assert_eq!(state_of_screen(Screen::MusicShop), Some(State::MusicShop));
    assert_eq!(state_of_screen(Screen::Myroom), Some(State::MyRoom));
    assert_eq!(state_of_screen(Screen::Lanking), Some(State::Lanking));
    assert_eq!(
        state_of_screen(Screen::Playing),
        Some(State::Playing),
        "the Playing subset stages through the declaration"
    );
}

/// CONFIRMED: Avi and Loading map to their full-canvas states. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure screen-state map.
#[test]
fn screen_view_maps_full_canvas_scenes_to_states() {
    assert_eq!(state_of_screen(Screen::Avi), Some(State::Avi));
    assert_eq!(state_of_screen(Screen::Loading), Some(State::Loading));
}

#[test]
// OPEN: this negative assertion is not yet exe-pinned.
// next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
fn screen_view_leaves_future_arms_unmapped() {
    assert_eq!(state_of_screen(Screen::Channel), None, "no State class");
}

/// Synthetic `ControlList_Playing.txt` text: the self row, four
/// behind-highway scene entries, one backdrop panel, fillers to
/// index 213, then the bound `EXIT`..`VOL` run. Mirrors the exe
/// window the 17-rect `.bnd` pairs by ordinal.
fn playing_list_text() -> String {
    let mut lines = vec![
        "NUMBER_OF_STATE 0x01".to_owned(),
        "STATE_PLAYING 0x07".to_owned(),
        "{".to_owned(),
        "BOUND \"State_Playing.bnd\"".to_owned(),
        "IDC_PLAYING 0X1B000000".to_owned(),
        "IDC_BACK1 0X1B500071 \"_Playing_BG.ojs\"".to_owned(),
        "IDC_BACK2 0X1B500072 \"Note_BG.ojs\"".to_owned(),
        "IDC_BACK3 0X1B500073 \"P2P7KeyNote_BG.ojs\"".to_owned(),
        "IDC_BACK4 0X1B500074 \"3Key_Note_BG.ojs\"".to_owned(),
        "IDC_MENU 0X1B500075 \"Playing_Menu.ojs\"".to_owned(),
    ];
    for index in 6..213 {
        lines.push(format!("IDC_FILL{index:03} 0X1B000000"));
    }
    lines.push("IDC_EXIT 0X1B000001".to_owned());
    lines.push("IDC_VOL 0X1B000002 \"Vol_Mark.ojs\"".to_owned());
    lines.push("}".to_owned());
    lines.push(String::new());
    lines.join("\n")
}

fn playing_archive_with(bodies: &[&str]) -> Vec<u8> {
    let mut entries: Vec<(&str, Vec<u8>)> = vec![
        ("ControlList_Playing.txt", playing_list_text().into_bytes()),
        (
            "State_Playing.bnd",
            bnd_blob(&[(1, 2, 3, 4), (10, 20, 30, 40)]),
        ),
    ];
    for body in bodies {
        entries.push((*body, sprite55_blob(2, 2, &[1; 8])));
    }
    let refs: Vec<(&str, &[u8])> = entries
        .iter()
        .map(|(name, blob)| (*name, blob.as_slice()))
        .collect();
    o2jam_file::test_archive::build_archive(&refs)
}

fn full_playing_archive() -> Vec<u8> {
    playing_archive_with(&[
        "Playing_NormalBG2.ojs",
        "Playing_BG2.ojs",
        "Note_BG.ojs",
        "P2P7KeyNote_BG.ojs",
        "3Key_Note_BG.ojs",
        "Playing_Menu.ojs",
        "Vol_Mark.ojs",
    ])
}

fn solo_seven_key_context() -> StageContext {
    StageContext {
        arena_stage: Some(2),
        key_mode: 2,
        team_play: false,
    }
}

/// CONFIRMED: solo backdrop is Playing_NormalBG{stage%3 or 3}; team prefix uses P2PBG. Evidence: ev_c4db74c1ddc3b4150581329ce9927e8093b8845d54708633c9a3c69dfd04f5e9; seam: exe 0x4dc750/0x4dcab0 name builder.
#[test]
fn playing_backdrop_name_cycles_by_arena_stage_mod_three() {
    // The exe setup sprintf's the BACK1 family with `%d = stage % 3`,
    // a zero remainder taking 3 (VA `0x4dc79f`-`0x4dc7bb`; caller
    // `FUN_004ee600` case 0 passes the arena stage).
    assert_eq!(playing_backdrop_sprite(false, 0), "Playing_NormalBG3.ojs");
    assert_eq!(playing_backdrop_sprite(false, 1), "Playing_NormalBG1.ojs");
    assert_eq!(playing_backdrop_sprite(false, 2), "Playing_NormalBG2.ojs");
    assert_eq!(playing_backdrop_sprite(false, 3), "Playing_NormalBG3.ojs");
    assert_eq!(playing_backdrop_sprite(true, 2), "Playing_P2PBG2.ojs");
}

/// Red guard (#1287): BACK1's `%d` is the arena stage, not the chart
/// slot. The P2P arm divides by 2 (`FUN_004dcab0`, VA `0x4dcab0`,
/// `param_2 % 2`, zero -> 2; batch
/// `ev_727977c554013c65ad6bd500e42caa603333d097f7aff321e71b22d40cbd7449`),
/// so stage 4 still selects `Playing_P2PBG2.ojs`. A chart-slot read
/// with the solo modulus 3 would select body 1 here.
/// CONFIRMED: team backdrop picks P2PBG1/2 by arena stage mod 2. Evidence: ev_c4db74c1ddc3b4150581329ce9927e8093b8845d54708633c9a3c69dfd04f5e9; seam: exe 0x4dcab0 mod-2 builder.
#[test]
fn playing_team_backdrop_uses_the_arena_stage_mod_two() {
    assert_eq!(playing_backdrop_sprite(true, 1), "Playing_P2PBG1.ojs");
    assert_eq!(playing_backdrop_sprite(true, 2), "Playing_P2PBG2.ojs");
    assert_eq!(playing_backdrop_sprite(true, 3), "Playing_P2PBG1.ojs");
    assert_eq!(playing_backdrop_sprite(true, 4), "Playing_P2PBG2.ojs");
}

/// CONFIRMED: is_playing_backdrop_sprite admits the six runtime-built backdrops and rejects others. Evidence: ev_c4db74c1ddc3b4150581329ce9927e8093b8845d54708633c9a3c69dfd04f5e9; seam: pure membership helper.
#[test]
fn playing_backdrop_sprite_membership_matches_runtime_built_names() {
    for name in [
        "Playing_NormalBG1.ojs",
        "Playing_NormalBG2.ojs",
        "Playing_NormalBG3.ojs",
        "Playing_P2PBG1.ojs",
        "Playing_P2PBG2.ojs",
        "Playing_TutorialBG.ojs",
    ] {
        assert!(is_playing_backdrop_sprite(name), "{name} stages behind");
    }
    for other in ["Playing_BG2.ojs", "Note_BG.ojs", "Playing_Menu.ojs"] {
        assert!(!is_playing_backdrop_sprite(other), "{other} is not BACK1");
    }
}

/// CONFIRMED: backdrop members load frame1 for NormalBG2/P2PBG1, frame0 for Note_BG, None for Menu. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: mode-arm frame selection model.
#[test]
fn playing_backdrop_loads_its_mode_arm_frame_only() {
    // The exe setup drives the frame by mode arm (SetFrame `0x42f870`,
    // mode-0 arm frame 2 -> image 1); the shell rides image 1
    // (`playing_member_frame`).
    assert_eq!(playing_member_frame("Playing_NormalBG2.ojs"), Some(1));
    assert_eq!(playing_member_frame("Playing_P2PBG1.ojs"), Some(1));
    assert_eq!(playing_member_frame("Note_BG.ojs"), Some(0));
    assert_eq!(playing_member_frame("Playing_Menu.ojs"), None);
}

/// CONFIRMED: Playing staging orders BACK1 backdrop, behind members, then EXIT/VOL bound run. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic archive staging order.
#[test]
fn playing_subset_orders_behind_backdrops_then_bound_run() {
    let report = stage_state(
        &full_playing_archive(),
        State::Playing,
        solo_seven_key_context(),
    );
    assert!(report.misses.is_empty(), "misses: {:?}", report.misses);
    let art = report.art.expect("playing stages with synthetic bytes");
    let sprites: Vec<Option<&str>> = art
        .placements
        .iter()
        .map(|placed| placed.sprite.as_deref())
        .collect();
    assert_eq!(
        sprites,
        vec![
            // The BACK1 entry is re-pointed at the runtime body
            // (one control, one body — no synthetic duplicate).
            Some("Playing_NormalBG2.ojs"),
            Some("Note_BG.ojs"),
            Some("P2P7KeyNote_BG.ojs"),
            Some("3Key_Note_BG.ojs"),
            None,
            Some("Vol_Mark.ojs"),
        ],
        "BACK1 backdrop, behind entries, backdrops, then the bound run"
    );
    assert_eq!(
        art.placements[0].code, PLAYING_BACKDROP_CODE,
        "the synthetic backdrop placement carries the BACK1 control code"
    );
    assert_eq!(art.placements[4].rect.x, 1, "EXIT takes ordinal 1");
    assert_eq!(art.placements[5].rect.x, 10, "VOL takes ordinal 2");
}

/// CONFIRMED: solo 7-key context stages NormalBG2/Note_BG/Menu/Vol and leaves team/3key slots empty. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic archive context.
#[test]
fn playing_context_selects_solo_family_members() {
    let report = stage_state(
        &full_playing_archive(),
        State::Playing,
        solo_seven_key_context(),
    );
    let art = report.art.expect("playing stages with synthetic bytes");
    // The BACK1 body is the runtime-resolved name (the exe setup
    // sprintf); the `_Playing_BG.ojs` ref itself never loads.
    for staged in [
        "Playing_NormalBG2.ojs",
        "Note_BG.ojs",
        "Playing_Menu.ojs",
        "Vol_Mark.ojs",
    ] {
        assert!(
            art.figures.contains_key(staged),
            "{staged} stages in a solo 7-key room"
        );
    }
    for missing in ["P2P7KeyNote_BG.ojs", "3Key_Note_BG.ojs"] {
        assert!(
            !art.figures.contains_key(missing),
            "unselected member {missing} leaves an empty slot"
        );
    }
}

/// CONFIRMED: team play context stages P2P7KeyNote_BG and empties solo/3key members. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic archive context.
#[test]
fn playing_context_selects_team_family_members() {
    let ctx = StageContext {
        arena_stage: Some(2),
        key_mode: 2,
        team_play: true,
    };
    let report = stage_state(&full_playing_archive(), State::Playing, ctx);
    let art = report.art.expect("playing stages with synthetic bytes");
    assert!(art.figures.contains_key("P2P7KeyNote_BG.ojs"));
    assert!(!art.figures.contains_key("Note_BG.ojs"));
    assert!(!art.figures.contains_key("3Key_Note_BG.ojs"));
    assert_eq!(art.placements.len(), 6, "placements ignore the family");
}

/// CONFIRMED: 3-key context stages 3Key_Note_BG and empties solo/P2P members. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic archive context.
#[test]
fn playing_key_mode_selects_note_background() {
    let ctx = StageContext {
        arena_stage: Some(2),
        key_mode: 0,
        team_play: false,
    };
    let report = stage_state(&full_playing_archive(), State::Playing, ctx);
    let art = report.art.expect("playing stages with synthetic bytes");
    assert!(art.figures.contains_key("3Key_Note_BG.ojs"));
    assert!(!art.figures.contains_key("Note_BG.ojs"));
    assert!(!art.figures.contains_key("P2P7KeyNote_BG.ojs"));
}

/// CONFIRMED: missing Vol_Mark keeps six placements and records one miss. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic archive staging.
#[test]
fn playing_missing_body_keeps_placement_with_empty_slot() {
    let archive = playing_archive_with(&[
        "Playing_NormalBG2.ojs",
        "Playing_BG2.ojs",
        "Note_BG.ojs",
        "P2P7KeyNote_BG.ojs",
        "3Key_Note_BG.ojs",
        "Playing_Menu.ojs",
    ]);
    let report = stage_state(&archive, State::Playing, solo_seven_key_context());
    let art = report.art.expect("a missing body never fails the scene");
    assert_eq!(art.placements.len(), 6, "placements survive the miss");
    assert!(!art.figures.contains_key("Vol_Mark.ojs"));
    assert_eq!(report.misses.len(), 1);
    assert_eq!(report.misses[0].state, State::Playing);
    assert_eq!(report.misses[0].block, "STATE_PLAYING");
    assert_eq!(report.misses[0].entry, "Vol_Mark.ojs");
}

/// CONFIRMED: state_of_side maps all side screens incl. Payment/Tutorial. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure side-state map.
#[test]
fn side_view_maps_bound_sides_to_states() {
    assert_eq!(state_of_side(SideScreen::Shop), Some(State::Shop));
    assert_eq!(state_of_side(SideScreen::MusicShop), Some(State::MusicShop));
    assert_eq!(state_of_side(SideScreen::MyRoom), Some(State::MyRoom));
    assert_eq!(state_of_side(SideScreen::Planet), Some(State::Planet));
    assert_eq!(state_of_side(SideScreen::Lanking), Some(State::Lanking));
    assert_eq!(
        state_of_side(SideScreen::Payment),
        Some(State::Payment),
        "gift twin merges caller-side"
    );
    assert_eq!(
        state_of_side(SideScreen::Tutorial),
        Some(State::Tutorial),
        "full-canvas arm, ticket #4"
    );
}

/// The b8 capture pins the Cash Charge frame at
/// `(171,3)-(648,595)`; its `.bnd` gives the client and close rects
/// dialog-relative, and the frame origin resolves both to native
/// pixels. Install data is local-only: CI skips cleanly.
/// OPEN DEVIATION: b8 Cash Charge frame at 171,3 477x592 with dialog-relative client/close clones. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: static Cash Charge mount origin + qualified capture; seam: b8 capture-pinned frame origin, install bind.
#[test]
fn cash_charge_sheet_stages_the_b8_frame_client_and_close() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP cash_charge_sheet_stages_the_b8_frame_client_and_close: missing install-root interface archive");
        return;
    };
    let art = stage_cash_charge(&interface, StageContext::default());
    assert!(art.host.has_figures(), "Item Shop host board staged");
    let placed = |code: u32| {
        art.dialog
            .placements
            .iter()
            .find(|placed| placed.code == code)
            .cloned()
            .unwrap_or_else(|| panic!("Cash Charge control {code:#x} missing"))
    };
    let frame = placed(0x8310_0001);
    assert_eq!(
        frame.rect,
        Rect {
            x: 171,
            y: 3,
            w: 477,
            h: 592
        }
    );
    let web = placed(CASH_CHARGE_WEB_CODE);
    assert_eq!(
        web.rect,
        Rect {
            x: 190,
            y: 58,
            w: 440,
            h: 506
        }
    );
    let close = placed(0x8320_0003);
    assert_eq!(close.rect, frame.rect, "close anchor starts at the frame");
    assert_eq!(close.role, PlacementRole::Clone);
    assert!(art.dialog.figures.contains_key("Dialog_ChargeCash.ojs"));
    assert!(art.dialog.figures.contains_key("ChargeCash_Btn_Close.ojs"));
}

/// The boot-3 X press at native `(590,23)` must land on the staged
/// close sprite; points just outside its anchor box must not. Install
/// data is local-only: CI skips cleanly.
/// OPEN DEVIATION: boot-3 press at 590,23 lands on the staged close sprite anchor. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: static close anchor and hit sweep capture; seam: b8 capture-pinned hit point.
#[test]
fn cash_charge_close_press_hits_the_b8_sprite_anchor() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP cash_charge_close_press_hits_the_b8_sprite_anchor: missing install-root interface archive");
        return;
    };
    let art = stage_cash_charge(&interface, StageContext::default());
    assert!(
        cash_charge_close_hit(&art.dialog, 590, 23),
        "boot-3 press lands on the parsed close sprite"
    );
    assert!(!cash_charge_close_hit(&art.dialog, 569, 23));
    assert!(!cash_charge_close_hit(&art.dialog, 620, 23));
    assert!(!cash_charge_close_hit(&art.dialog, 590, 4));
}

/// Spec #316 story 10: the billing and gift web views stage their own
/// bound rects (9 and 12), and the Cash Charge chrome stages its three
/// parent-relative rects. The embedded pages stay blank by owner pin,
/// so no figure is claimed for the web client. Install data is
/// local-only: CI skips cleanly.
/// OPEN DEVIATION: Payment stages 9 rects, Payment2 12, ChargeCash 3 with no embedded web page figure. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: live web-sheet capture and page-body layout pin; seam: owner-pinned blank pages + install bind.
#[test]
fn billing_and_gift_web_sheets_stage_only_their_bound_chrome() {
    // Live caller chain: main.rs::run_play -> assemble_online_session ->
    // session::OnlineSession::stage_live_art -> live_art::stage_live_scenes
    // -> stage_payment_sheets / stage_cash_charge_sheet ->
    // staging::stage_state / stage_cash_charge -> resolve_bound_row ->
    // o2jam_file::parse_bnd (this guard stages the same rows).
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP billing_and_gift_web_sheets_stage_only_their_bound_chrome: missing install-root interface archive");
        return;
    };
    let ctx = StageContext::default();
    for (state, expected) in [(State::Payment, 9), (State::Payment2, 12)] {
        let report = stage_state(&interface, state, ctx);
        assert!(report.misses.is_empty(), "{state:?} row must resolve");
        let art = report.art.expect("billing sheet stages");
        assert_eq!(art.placements.len(), expected, "{state:?} rect count");
    }
    let charge = stage_cash_charge(&interface, ctx);
    assert_eq!(charge.dialog.placements.len(), 3, "ChargeCash rect count");
    let web = charge
        .dialog
        .placements
        .iter()
        .find(|placed| placed.code == CASH_CHARGE_WEB_CODE)
        .expect("ChargeCash web client staged");
    assert!(
        web.sprite.is_none()
            || !charge
                .dialog
                .figures
                .contains_key(web.sprite.as_deref().unwrap_or("")),
        "the web client holds no page figure"
    );
}

/// Spec #316 story 11: the cart-add sheet stages its seven bound rects
/// at the parsed parent origin. The row pick stays on the SHOPPING BAG
/// panel face (audit D4); this is geometry only, never a mount.
/// Install data is local-only: CI skips cleanly.
/// CONFIRMED: cart-add sheet stages its seven bnd rects relative to the frame origin. Evidence: ev_9e171cfc0f9c823f4798d0f229184dfdebad3cef451e4ce6f7c6d01c59515485; seam: geometry-only install bind staging.
#[test]
fn shopping_bag_add_sheet_stages_seven_parent_relative_rects() {
    // Live caller chain: main.rs::run_play -> assemble_online_session ->
    // session::OnlineSession::stage_live_art -> live_art::stage_live_scenes
    // -> stage_shopping_bag_add_parked -> staging::stage_shopping_bag_add_sheet
    // -> stage_parked_sheet -> o2jam_file::parse_bnd (same block here).
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP shopping_bag_add_sheet_stages_seven_parent_relative_rects: missing install-root interface archive");
        return;
    };
    let report = stage_shopping_bag_add_sheet(&interface, StageContext::default());
    assert!(report.misses.is_empty(), "cart-add block must resolve");
    let art = report.art.expect("cart-add sheet stages");
    assert_eq!(
        art.placements.len(),
        7,
        "Dialog_Shopping_Add.bnd rect count"
    );
    let frame = art
        .placements
        .iter()
        .find(|placed| placed.sprite.as_deref() == Some("Dialog_Shopping_Add.ojs"))
        .expect("cart-add frame staged");
    assert!(
        art.placements
            .iter()
            .any(|placed| placed.rect.x > frame.rect.x && placed.rect.y > frame.rect.y),
        "children stage at the parsed frame origin"
    );
}

/// The 7.55 exe mounts `DIALOG_MUSICINFO` from message type `0x17`
/// (`FUN_00476330` file `0x76330`, handler file `0x76cd9`, ctor file
/// `0x5c480`, writer file `0x5c560`; ev_112d4c40745712276b32a1...).
/// The client has no messenger action that posts that message, so this
/// guard pins only the geometry source: `Dialog_MusicInfo.bnd` rects with
/// real size for the sheet's paint ids (`docs/music-info-sheet.md`).
/// Live caller chain: main.rs::run_play -> assemble_online_session ->
/// session::OnlineSession::stage_live_art -> live_art::stage_live_scenes
/// -> stage_music_info_sheet_parked -> staging::stage_music_info_sheet.
/// Install data is local-only: CI skips cleanly.
/// CONFIRMED: music-info parked sheet stages inking rects for its paint ids. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: geometry-only bind staging, no mount claimed.
#[test]
fn music_info_sheet_stages_inking_rects_from_its_bind() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP music_info_sheet_stages_inking_rects_from_its_bind: missing install-root interface archive");
        return;
    };
    let report = stage_music_info_sheet(&interface, StageContext::default());
    assert!(report.misses.is_empty(), "music-info block must resolve");
    let art = report.art.expect("music-info sheet stages");
    for code in [
        0x8110_0001,
        0x8120_0002,
        0x8120_0014,
        0x8150_0003,
        0x8150_000e,
        0x8150_0015,
    ] {
        let inking = art
            .placements
            .iter()
            .any(|placed| placed.code == code && placed.rect.w > 0 && placed.rect.h > 0);
        assert!(
            inking,
            "music-info paint id 0x{code:08X} has no inking rect"
        );
    }
}

/// The 7.55 pump `FUN_00476330` (file `0x76330`) mounts type `0xb`;
/// Waiting's `FUN_004b81e0` (file `0x4b81e0`) posts it for `0x16200048`,
/// ctor `FUN_00459b30` (file `0x59b30`) builds `CDEmotionView`, and the
/// vftable `+0x68` writer is `FUN_00459c50` (file `0x59c50`). Evidence:
/// `ev_ad9924754b714b697b668b106a35394c59779f426623c9b0e33e6cbdc956730f`,
/// `ev_2f73d0dc92495813f2b9c2bb4fcf1ea55ab80ae9d3f6baeb54bd1f2c7d88a680`,
/// `ev_ae63bdea1a2266aa45093d46d2c76e0a390e2137fb54329cbab0441a503e0443`.
/// The client records the button word but opens no sheet, so this guard
/// pins geometry only (`docs/parked-dialog-mounts.md`). Live caller
/// chain: main.rs::run_play -> assemble_online_session ->
/// session::OnlineSession::stage_live_art -> live_art::stage_live_scenes
/// -> stage_emotion_sheet_parked -> staging::stage_emotion_sheet.
/// Install data is local-only: CI skips cleanly.
/// CONFIRMED: emotion help sheet stages nine inking rects for its paint ids. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: geometry-only bind staging, no mount claimed.
#[test]
fn emotion_sheet_stages_inking_rects_from_its_bind() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP emotion_sheet_stages_inking_rects_from_its_bind: missing install-root interface archive");
        return;
    };
    let report = stage_emotion_sheet(&interface, StageContext::default());
    assert!(report.misses.is_empty(), "emotion block must resolve");
    let art = report.art.expect("emotion sheet stages");
    assert_eq!(art.placements.len(), 9, "Dialog_EmotionHelp.bnd rect count");
    assert!(
        art.placements
            .iter()
            .all(|placed| placed.rect.w > 0 && placed.rect.h > 0),
        "every emotion bind rect must ink"
    );
    for code in [
        0x2b10_0001,
        0x2b50_0005,
        0x2b50_0006,
        0x2b50_0007,
        0x2b50_0008,
        0x2b50_0009,
    ] {
        let inking = art
            .placements
            .iter()
            .any(|placed| placed.code == code && placed.rect.w > 0 && placed.rect.h > 0);
        assert!(inking, "emotion paint id 0x{code:08X} has no inking rect");
    }
}

/// The 7.55 pump `FUN_00476330` (file `0x76330`) mounts type `0xd`;
/// Shop's `FUN_00499760` (file `0x499760`) and MyRoom's `FUN_004a3ee0`
/// (file `0x4a3ee0`) post it for item cells, ctor `FUN_0045af90` (file
/// `0x5af90`) builds `CDSkillInfo`, and the vftable `+0x68` writer is
/// `FUN_0045b180` (file `0x5b180`). Evidence:
/// `ev_fd709bb19ea986965ad0370f7b3525ad60d6ef492b093c0320c79a0369f4f8c7`,
/// `ev_12ee6ff826cc44d680699e8d18ec5dc4935c1cae888d7dc45f0aae2410963133`,
/// `ev_2aa31dbb76cc05f2c9501d12eba1c0098c38a6855deae19af6448ee1e5dfa8f0`.
/// Our client posts no such message, so this guard pins geometry only
/// (`docs/parked-dialog-mounts.md`). Live caller chain:
/// main.rs::run_play -> assemble_online_session ->
/// session::OnlineSession::stage_live_art -> live_art::stage_live_scenes
/// -> stage_skill_info_sheet_parked -> staging::stage_skill_info_sheet.
/// Install data is local-only: CI skips cleanly.
/// CONFIRMED: skill-info sheet stages eleven inking rects for its paint ids. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: geometry-only bind staging, no mount claimed.
#[test]
fn skill_info_sheet_stages_inking_rects_from_its_bind() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP skill_info_sheet_stages_inking_rects_from_its_bind: missing install-root interface archive");
        return;
    };
    let report = stage_skill_info_sheet(&interface, StageContext::default());
    assert!(report.misses.is_empty(), "skill-info block must resolve");
    let art = report.art.expect("skill-info sheet stages");
    assert_eq!(art.placements.len(), 11, "Dialog_SkillInfo.bnd rect count");
    assert!(
        art.placements
            .iter()
            .all(|placed| placed.rect.w > 0 && placed.rect.h > 0),
        "every skill-info bind rect must ink"
    );
    for code in [
        0x2d10_0001,
        0x2d40_0003,
        0x2d40_0004,
        0x2d40_0005,
        0x2d50_0006,
        0x2d40_0007,
        0x2d40_0008,
        0x2d40_0009,
        0x2d40_000a,
        0x2d40_000b,
    ] {
        let inking = art
            .placements
            .iter()
            .any(|placed| placed.code == code && placed.rect.w > 0 && placed.rect.h > 0);
        assert!(
            inking,
            "skill-info paint id 0x{code:08X} has no inking rect"
        );
    }
}

/// The 7.55 pump `FUN_00476330` (file `0x76330`) mounts type `0xe`;
/// Shop's `FUN_0049d560` (file `0x9d560`) and MyRoom's `FUN_004a54e0`
/// (file `0xa54e0`) post it for name answers. Ctor `FUN_0045b6e0`
/// (file `0x5b6e0`) builds `CDChangeNickName`, and vftable `+0x68` reaches
/// writer `FUN_0045b7e0` (file `0x5b7e0`). Evidence: ctor xref
/// `ev_28cb9cf96b718c36daaabde5a9013107250c3d6beedf98ef1cc3db45ed28cd9e`,
/// writer xref `ev_c50c0320dff56b8f74e80941a37fc56c56b7aedf1d2e7a11b710763e5f11a603`.
/// Our client posts no such message, so this guard pins geometry only
/// (`docs/parked-dialog-mounts.md`). Live caller chain: main.rs::run_play
/// -> assemble_online_session -> session::OnlineSession::stage_live_art
/// -> live_art::stage_live_scenes -> stage_change_nickname_sheet_parked
/// -> staging::stage_change_nickname_sheet. CI skips cleanly.
/// CONFIRMED: change-nickname sheet stages six inking rects for its paint ids. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: geometry-only bind staging, no mount claimed.
#[test]
fn change_nickname_sheet_stages_inking_rects_from_its_bind() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP change_nickname_sheet_stages_inking_rects_from_its_bind: missing install-root interface archive");
        return;
    };
    let report = stage_change_nickname_sheet(&interface, StageContext::default());
    assert!(report.misses.is_empty(), "nickname block must resolve");
    let art = report.art.expect("nickname sheet stages");
    assert_eq!(
        art.placements.len(),
        6,
        "Dialog_ChangeNickName.bnd rect count"
    );
    assert!(
        art.placements
            .iter()
            .all(|placed| placed.rect.w > 0 && placed.rect.h > 0),
        "every nickname bind rect must ink"
    );
    for code in [
        0x2e10_0001,
        0x2e30_0002,
        0x2e40_0003,
        0x2e20_0004,
        0x2e20_0005,
        0x2e20_0006,
    ] {
        let inking = art
            .placements
            .iter()
            .any(|placed| placed.code == code && placed.rect.w > 0 && placed.rect.h > 0);
        assert!(inking, "nickname paint id 0x{code:08X} has no inking rect");
    }
}

/// The same pump mounts type `0xa`: ctor `FUN_00459210` (file `0x59210`)
/// builds `CDChangeTitle`; vftable `+0x68` reaches writer `FUN_00459310`
/// (file `0x59310`), which resolves `0x2a40…`/`0x2a30…` ids. Evidence:
/// ctor xref `ev_c0d82821e2352c56c395ab8a603c7cf406ea5f29165769117b1db2ec7901806b`,
/// writer xref `ev_2961310409bcbfac085bfdc750540b006aa4d5dc41511efbfe9561cfd253c5ef`.
/// Waiting also posts `(4<<16)|8` (`FUN_004b2540`, file `0xb2540`); the
/// type-4 pump case builds `CDCreateRoom`, so that word stays OPEN as a
/// contradiction (`docs/parked-dialog-mounts.md`). Live caller chain:
/// main.rs::run_play -> assemble_online_session ->
/// session::OnlineSession::stage_live_art -> live_art::stage_live_scenes
/// -> stage_change_title_sheet_parked -> staging::stage_change_title_sheet.
/// CI skips cleanly.
/// CONFIRMED: change-title sheet stages five inking rects for its paint ids. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: geometry-only bind staging, no mount claimed.
#[test]
fn change_title_sheet_stages_inking_rects_from_its_bind() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP change_title_sheet_stages_inking_rects_from_its_bind: missing install-root interface archive");
        return;
    };
    let report = stage_change_title_sheet(&interface, StageContext::default());
    assert!(report.misses.is_empty(), "title block must resolve");
    let art = report.art.expect("title sheet stages");
    assert_eq!(art.placements.len(), 5, "Dialog_ChangeTitle.bnd rect count");
    assert!(
        art.placements
            .iter()
            .all(|placed| placed.rect.w > 0 && placed.rect.h > 0),
        "every title bind rect must ink"
    );
    for code in [
        0x2a10_0001,
        0x2a40_0002,
        0x2a30_0003,
        0x2a20_0004,
        0x2a20_0005,
    ] {
        let inking = art
            .placements
            .iter()
            .any(|placed| placed.code == code && placed.rect.w > 0 && placed.rect.h > 0);
        assert!(inking, "title paint id 0x{code:08X} has no inking rect");
    }
}

/// The pump mounts type `0x9`: ctor `FUN_004571b0` (file `0x571b0`)
/// builds `CDWhisper`; vftable `+0x68` reaches writer `FUN_004572c0`
/// (file `0x572c0`), which resolves `0x29400002`/`0x29300003`.
/// Room's `FUN_0048fb40` (file `0x8fb40`) posts it for `0x13201011`.
/// Evidence: ctor xref `ev_edfc5194b9bd66aadbe9af55f355f2a2d6601ce95d64f231068eb6f66b39e66f`,
/// writer xref `ev_ae66939849791654498b54eae35c57e5721f9fb60dec38f7a9dd9def4744af51`,
/// emitter xref `ev_36a3a051cadb27d91c3d53342b4e313510cee01c0b88c7fa723f2c63c1bac90b`.
/// Live caller chain: main.rs::run_play -> assemble_online_session ->
/// session::OnlineSession::stage_live_art -> live_art::stage_live_scenes
/// -> stage_whisper_sheet_parked -> staging::stage_whisper_sheet.
/// CI skips cleanly.
/// CONFIRMED: whisper sheet stages five inking rects for its paint ids. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: geometry-only bind staging, no mount claimed.
#[test]
fn whisper_sheet_stages_inking_rects_from_its_bind() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP whisper_sheet_stages_inking_rects_from_its_bind: missing install-root interface archive");
        return;
    };
    let report = stage_whisper_sheet(&interface, StageContext::default());
    assert!(report.misses.is_empty(), "whisper block must resolve");
    let art = report.art.expect("whisper sheet stages");
    assert_eq!(art.placements.len(), 5, "Dialog_Whisper.bnd rect count");
    assert!(
        art.placements
            .iter()
            .all(|placed| placed.rect.w > 0 && placed.rect.h > 0),
        "every whisper bind rect must ink"
    );
    for code in [
        0x2910_0001,
        0x2940_0002,
        0x2930_0003,
        0x2920_0004,
        0x2920_0005,
    ] {
        let inking = art
            .placements
            .iter()
            .any(|placed| placed.code == code && placed.rect.w > 0 && placed.rect.h > 0);
        assert!(inking, "whisper paint id 0x{code:08X} has no inking rect");
    }
}

/// The pump mounts type `0x3`: ctor `FUN_004348c0` (file `0x348c0`)
/// builds `CDQuestion2`; vftable `+0x68` reaches writer `FUN_00434d40`
/// (file `0x34d40`), which resolves `0x23100001`/`0x23400004`.
/// Waiting's `FUN_004b8b90` (file `0xb8b90`) posts it for seat buttons
/// `0x16015022..29`. Evidence: ctor xref
/// `ev_9d094f6f0ced10195a3a234612d4e897166e7818efbe503874ab48740cca1c86`,
/// writer xref `ev_74109df1d394f8c71b555dfddd6acdf5a0d88beb984f60ae6c1687b254f42203`,
/// emitter xref `ev_330eb2369c465f863ac11a14cf02980d699019481ea758aea6e0fcff4ef5a9b2`.
/// Live caller chain: main.rs::run_play -> assemble_online_session ->
/// session::OnlineSession::stage_live_art -> live_art::stage_live_scenes
/// -> stage_question2_sheet_parked -> staging::stage_question2_sheet.
/// CI skips cleanly.
/// CONFIRMED: question2 sheet stages four inking rects for its paint ids. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: geometry-only bind staging, no mount claimed.
#[test]
fn question2_sheet_stages_inking_rects_from_its_bind() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP question2_sheet_stages_inking_rects_from_its_bind: missing install-root interface archive");
        return;
    };
    let report = stage_question2_sheet(&interface, StageContext::default());
    assert!(report.misses.is_empty(), "question2 block must resolve");
    let art = report.art.expect("question2 sheet stages");
    assert_eq!(art.placements.len(), 4, "Dialog_Question2.bnd rect count");
    assert!(
        art.placements
            .iter()
            .all(|placed| placed.rect.w > 0 && placed.rect.h > 0),
        "every question2 bind rect must ink"
    );
    for code in [0x2310_0001, 0x2320_0002, 0x2320_0003, 0x2340_0004] {
        let inking = art
            .placements
            .iter()
            .any(|placed| placed.code == code && placed.rect.w > 0 && placed.rect.h > 0);
        assert!(inking, "question2 paint id 0x{code:08X} has no inking rect");
    }
}

/// The 7.55 pump `FUN_00476330` (file `0x76330`) mounts `DIALOG_EVENT`
/// on type `0x13`: ctor `FUN_0045e710` (file `0x5e710`), show
/// `FUN_0045e840` (file `0x5e840`) and writer `FUN_0045ea60` (file
/// `0x5ea60`), which resolves `0x84500002`. Room's `FUN_0048fd20`
/// (file `0x8fd20`) posts the type for `0x13200039`. Evidence:
/// `ev_bcfcc3ed1ca4f0bd3bea668d02863613ebb8f4942568e27180fea61817ae8dd9`,
/// `ev_d10c9f49648bbda9418db09d327d64377eb1956fae3f19d6d38e09462e3c7e78`.
/// Live caller chain: main.rs::run_play -> assemble_online_session ->
/// session::OnlineSession::stage_live_art -> live_art::stage_live_scenes
/// -> stage_event_sheet_parked -> staging::stage_event_sheet.
/// CONFIRMED: event sheet stages three inking rects for its paint ids. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: geometry-only bind staging, no mount claimed.
#[test]
fn event_sheet_stages_inking_rects_from_its_bind() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP event_sheet_stages_inking_rects_from_its_bind: missing install-root interface archive");
        return;
    };
    let report = stage_event_sheet(&interface, StageContext::default());
    assert!(report.misses.is_empty(), "event block must resolve");
    let art = report.art.expect("event sheet stages");
    assert_eq!(art.placements.len(), 3, "Dialog_Event.bnd rect count");
    assert!(
        art.placements
            .iter()
            .all(|placed| placed.rect.w > 0 && placed.rect.h > 0),
        "every event bind rect must ink"
    );
    for code in [0x8410_0001, 0x8420_0003, 0x8450_0002] {
        let inking = art
            .placements
            .iter()
            .any(|placed| placed.code == code && placed.rect.w > 0 && placed.rect.h > 0);
        assert!(inking, "event paint id 0x{code:08X} has no inking rect");
    }
}

/// The same pump mounts `DIALOG_CONFERENCE` on type `0x14`: ctor
/// `FUN_0045ee30` (file `0x5ee30`), show `FUN_0045ef60` (file
/// `0x5ef60`) and writer `FUN_0045f5d0` (file `0x5f5d0`), which
/// resolves `0x85100001`, `0x85500002` and `0x85200003`. Room's
/// `FUN_0048fd20` (file `0x8fd20`) posts the type for `0x1320003d`;
/// Shop, MyRoom and MusicShop post it too. Evidence: the pump batch
/// above and vftable
/// `ev_b88a6a5f90d5c5758da0e86fb6c3e72073c9ef44a1965d6993e6626e035689dd`.
/// Live caller chain: main.rs::run_play -> assemble_online_session ->
/// session::OnlineSession::stage_live_art -> live_art::stage_live_scenes
/// -> stage_conference_sheet_parked -> staging::stage_conference_sheet.
/// CONFIRMED: conference sheet stages three inking rects for its paint ids. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: geometry-only bind staging, no mount claimed.
#[test]
fn conference_sheet_stages_inking_rects_from_its_bind() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP conference_sheet_stages_inking_rects_from_its_bind: missing install-root interface archive");
        return;
    };
    let report = stage_conference_sheet(&interface, StageContext::default());
    assert!(report.misses.is_empty(), "conference block must resolve");
    let art = report.art.expect("conference sheet stages");
    assert_eq!(art.placements.len(), 3, "Dialog_Conference.bnd rect count");
    assert!(
        art.placements
            .iter()
            .all(|placed| placed.rect.w > 0 && placed.rect.h > 0),
        "every conference bind rect must ink"
    );
    for code in [0x8510_0001, 0x8520_0003, 0x8550_0002] {
        let inking = art
            .placements
            .iter()
            .any(|placed| placed.code == code && placed.rect.w > 0 && placed.rect.h > 0);
        assert!(
            inking,
            "conference paint id 0x{code:08X} has no inking rect"
        );
    }
}

/// The 7.55 exe opens `DIALOG_GIFTVIEW` when a 5018 answer finds gift
/// rows: `FUN_00490950` (file `0x90950`) posts scene type `0xc`,
/// `FUN_00476330` (file `0x76330`) constructs `CDGiftView`
/// (`FUN_0045a0d0`, file `0x5a0d0`), and its `+0x68` show arm
/// (`FUN_0045a210`, file `0x5a210`) resolves `0x2c4…`/`0x2c5…`
/// controls. The block declares `Dialog_GiftView.bnd` as their rect
/// source. Batch evidence:
/// `ev_32480454696d958d6ad079e378150530837961df3c35a5334e81b4047fc51f4a`;
/// `docs/gift-view-sheet.md`. No 5018 mount in our client, so this
/// guard pins geometry only. Live caller chain: main.rs::run_play ->
/// assemble_online_session -> session::OnlineSession::stage_live_art ->
/// live_art::stage_live_scenes -> stage_gift_view_sheet_parked ->
/// staging::stage_gift_view_sheet. Archives absent: SKIP cleanly.
/// CONFIRMED: gift-view sheet stages 19 rects with pinned corners and inking paint ids. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: geometry-only install bind staging, no 5018 mount claimed.
#[test]
fn gift_view_sheet_stages_inking_rects_from_its_bind() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP gift_view_sheet_stages_inking_rects_from_its_bind: missing install-root interface archive");
        return;
    };
    let report = stage_gift_view_sheet(&interface, StageContext::default());
    assert!(report.misses.is_empty(), "gift-view block must resolve");
    let art = report.art.expect("gift-view sheet stages");
    assert_eq!(art.placements.len(), 19, "Dialog_GiftView.bnd rect count");

    // Text and pager ids the exe's show arm resolves (files `0x5a620`,
    // `0x5ad30`); every declared paint id must carry real geometry.
    for code in [
        0x2c40_0006,
        0x2c40_0007,
        0x2c40_0008,
        0x2c40_0009,
        0x2c40_000a,
        0x2c40_000b,
        0x2c40_000c,
        0x2c40_000d,
        0x2c40_000e,
        0x2c40_000f,
        0x2c50_0010,
        0x2c50_0011,
        0x2c50_0012,
        0x2c50_0013,
        0x2c10_0001,
    ] {
        let inking = art
            .placements
            .iter()
            .any(|placed| placed.code == code && placed.rect.w > 0 && placed.rect.h > 0);
        assert!(inking, "gift-view paint id 0x{code:08X} has no inking rect");
    }

    // Four corners from `Dialog_GiftView.bnd`; children stage at the
    // parsed frame origin (frame 1 is the `0x2c100001` back control).
    let expected = [
        (
            0x2c10_0001,
            Rect {
                x: 256,
                y: 122,
                w: 286,
                h: 355,
            },
        ),
        (
            0x2c40_0006,
            Rect {
                x: 352,
                y: 197,
                w: 150,
                h: 11,
            },
        ),
        (
            0x2c40_000a,
            Rect {
                x: 353,
                y: 269,
                w: 149,
                h: 11,
            },
        ),
        (
            0x2c50_0010,
            Rect {
                x: 379,
                y: 379,
                w: 14,
                h: 17,
            },
        ),
    ];
    for (code, rect) in expected {
        let staged = art
            .placements
            .iter()
            .find(|placed| placed.code == code)
            .unwrap_or_else(|| panic!("gift-view control 0x{code:08X} is not staged"));
        assert_eq!(staged.rect, rect, "gift-view control 0x{code:08X} rect");
    }
}

/// Spec #315 story 12: the six `DIALOG_MESSENGER_*` blocks stage at
/// their parsed `.bnd` rects (77/6/7/13/6/5). The B8 pack never mounts
/// these sheets, so this guard pins geometry only — never a live mount.
/// Install data is local-only: CI skips cleanly.
/// CONFIRMED: six messenger sheets parse 77/6/7/13/6/5 bnd rects and stage placements. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: geometry-only bind staging, no sheet mount claimed.
#[test]
fn messenger_sheet_rows_stage_the_pinned_rect_counts() {
    // Live caller chain: main.rs::run_play -> assemble_online_session ->
    // session::OnlineSession::stage_live_art -> live_art::stage_live_scenes
    // -> stage_interface_scenes -> stage_messenger_sheets ->
    // staging::stage_messenger_sheet -> resolve_bound_row ->
    // o2jam_file::parse_bnd (this guard reads the same six blocks).
    // No sheet paints at boot; the staged geometry is the whole claim.
    // Archives absent -> skip cleanly (CI has no game data).
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP messenger_sheet_rows_stage_the_pinned_rect_counts: missing install-root interface archive");
        return;
    };
    let expected_counts = [77usize, 6, 7, 13, 6, 5];
    assert_eq!(MESSENGER_SHEETS.len(), expected_counts.len());
    for (sheet, expected) in MESSENGER_SHEETS.into_iter().zip(expected_counts) {
        let block = sheet.block_name();
        let row = StageRow {
            state: State::Planet,
            block: Some(block),
            archive: StagingArchive::Interface,
            arm: PlacementArm::Bound,
            extra_sprites: &[],
        };
        let mut report = StageReport::default();
        let resolved = resolve_bound_row(&interface, &row, &mut report)
            .unwrap_or_else(|| panic!("{block} did not resolve"));
        assert_eq!(
            resolved.bind.rects.len(),
            expected,
            "{block} parsed rect count"
        );
        let staged = stage_messenger_sheet(&interface, sheet, StageContext::default());
        assert!(staged.misses.is_empty(), "{block} staged with misses");
        let art = staged
            .art
            .unwrap_or_else(|| panic!("{block} staged nothing"));
        // `SET` groups clone template members, so placement count can
        // exceed the parsed rect count; every placement comes from the
        // same bound arm the host states use.
        assert!(
            art.placements.len() >= expected,
            "{block} staged placements"
        );
    }
}

/// Spec #315 M10: the 77 parsed MAIN rects are an NA-CENSUS geometry park,
/// not a live mount. The guard reads the same archive-backed staging chain
/// as live boot and keeps the exe mount pin absent until a qualified frame
/// names the host and every tab. Install data is local-only: CI skips.
#[test]
// OPEN: this negative assertion is not yet exe-pinned.
// next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
fn messenger_main_sheet_stays_a_seventy_seven_rect_park_without_a_mount() {
    // Live caller chain: main.rs::run_play -> assemble_online_session ->
    // session::OnlineSession::stage_live_art -> live_art::stage_live_scenes
    // -> stage_interface_scenes -> stage_messenger_sheets ->
    // staging::stage_messenger_sheet -> resolve_bound_row -> parse_bnd.
    // The staged geometry is the whole claim; no host press mounts it.
    // Archives absent -> skip cleanly (CI has no game data).
    use crate::screens::messenger::{MESSENGER_MAIN_MOUNT_NEXT_STEP, MESSENGER_MAIN_MOUNT_PIN};
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP messenger_main_sheet_stays_a_seventy_seven_rect_park_without_a_mount: missing install-root interface archive");
        return;
    };
    let row = StageRow {
        state: State::Planet,
        block: Some(MESSENGER_MAIN_BLOCK),
        archive: StagingArchive::Interface,
        arm: PlacementArm::Bound,
        extra_sprites: &[],
    };
    let mut report = StageReport::default();
    let resolved = resolve_bound_row(&interface, &row, &mut report)
        .unwrap_or_else(|| panic!("{MESSENGER_MAIN_BLOCK} did not resolve"));
    assert_eq!(resolved.bind.rects.len(), 77, "MAIN parsed rect count");
    let staged = stage_messenger_sheet(&interface, MessengerSheet::Main, StageContext::default());
    let art = staged
        .art
        .unwrap_or_else(|| panic!("{MESSENGER_MAIN_BLOCK} staged nothing"));
    assert!(art.placements.len() >= 77, "MAIN staged placements");
    assert_eq!(
        MESSENGER_MAIN_MOUNT_PIN, None,
        "no exe frame mounts the 77-rect main sheet"
    );
    assert!(
        MESSENGER_MAIN_MOUNT_NEXT_STEP.contains("N-FRAMES")
            && MESSENGER_MAIN_MOUNT_NEXT_STEP.contains("N-BACKEND"),
        "activation step names both missing evidence legs: {MESSENGER_MAIN_MOUNT_NEXT_STEP}"
    );
}

/// Spec #315 story 13: each Messenger sheet's `BOUND` block authors
/// children relative to its frame rect, so staging must add the parsed
/// frame origin to every child without moving the frame itself.
/// CONFIRMED: messenger children add the parsed frame origin while the frame stays put. Evidence: ev_9e171cfc0f9c823f4798d0f229184dfdebad3cef451e4ce6f7c6d01c59515485; seam: parent-relative attach 0x50dcc0; no mount claimed.
#[test]
fn messenger_sheet_children_stage_at_the_parsed_parent_origin() {
    // Live caller chain: main.rs::run_play -> assemble_online_session ->
    // session::OnlineSession::stage_live_art -> live_art::stage_live_scenes
    // -> stage_interface_scenes -> stage_messenger_sheets ->
    // staging::stage_messenger_sheet -> stage_bound_row -> parse_bnd.
    // The guard compares that result with the same bound arm before the
    // parent offset is applied; no mounted sheet is claimed. Archives
    // absent -> skip cleanly (CI has no game data).
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP messenger_sheet_children_stage_at_the_parsed_parent_origin: missing install-root interface archive");
        return;
    };
    for sheet in MESSENGER_SHEETS {
        let row = StageRow {
            state: State::Planet,
            block: Some(sheet.block_name()),
            archive: StagingArchive::Interface,
            arm: PlacementArm::Bound,
            extra_sprites: &[],
        };
        let raw = stage_bound_row(&interface, &row, StageContext::default())
            .art
            .unwrap_or_else(|| panic!("{} did not stage raw rects", sheet.block_name()));
        let staged = stage_messenger_sheet(&interface, sheet, StageContext::default())
            .art
            .unwrap_or_else(|| panic!("{} did not stage sheet rects", sheet.block_name()));
        let frame = raw
            .placements
            .iter()
            .find(|placed| {
                placed
                    .sprite
                    .as_deref()
                    .is_some_and(|sprite| sprite.starts_with("Dialog_"))
            })
            .unwrap_or_else(|| panic!("{} has no frame placement", sheet.block_name()));
        assert_eq!(
            staged.placements.len(),
            raw.placements.len(),
            "{} placement count",
            sheet.block_name()
        );
        let mut children = 0;
        for (before, after) in raw.placements.iter().zip(&staged.placements) {
            let is_frame =
                before.sprite.as_deref() == frame.sprite.as_deref() && before.rect == frame.rect;
            let expected = if is_frame {
                before.rect
            } else {
                children += 1;
                Rect {
                    x: before.rect.x + frame.rect.x,
                    y: before.rect.y + frame.rect.y,
                    ..before.rect
                }
            };
            assert_eq!(
                after.rect,
                expected,
                "{} child {:?} must sit at its parent origin",
                sheet.block_name(),
                before.id
            );
        }
        assert!(
            children > 0,
            "{} has children to offset",
            sheet.block_name()
        );
    }
}

/// Spec #315 M20: all six parked sheets carry control frame records,
/// but no exe hover/press pair pins their states. The marker stays OPEN
/// until a qualified mount capture names it (never invented from art).
/// OPEN DEVIATION: all six parked messenger sheets carry records but no exe frame-state pin exists. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: qualified mount pack naming the frame states; seam: no sheet mounts, N-MOUNT.
#[test]
fn messenger_frame_states_stay_open_until_a_qualified_mount_pack() {
    // Live caller chain: main.rs::run_play -> assemble_online_session ->
    // session::OnlineSession::stage_live_art -> live_art::stage_live_scenes
    // -> stage_interface_scenes -> stage_messenger_sheets ->
    // staging::stage_messenger_sheet -> resolve_bound_row -> parse_bnd.
    // No sheet mounts (`N-MOUNT`), so the state seam is the whole claim;
    // the staged art still comes from that live chain. Archives absent ->
    // skip cleanly (CI has no game data).
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP messenger_frame_states_stay_open_until_a_qualified_mount_pack: missing install-root interface archive");
        return;
    };
    for sheet in MESSENGER_SHEETS {
        let art = stage_messenger_sheet(&interface, sheet, StageContext::default())
            .art
            .unwrap_or_else(|| panic!("{} did not stage", sheet.block_name()));
        let record_bearing_controls = art
            .placements
            .iter()
            .filter(|placed| {
                placed.code != 0
                    && placed.sprite.as_deref().is_some_and(|sprite| {
                        art.figures
                            .get(sprite)
                            .is_some_and(|figure| figure.len() >= 2)
                    })
            })
            .count();
        assert!(
            record_bearing_controls > 0,
            "{} carries control frame records",
            sheet.block_name()
        );
        assert_eq!(
            crate::screens::game::messenger_frame::messenger_frame_exe_pin(sheet),
            None,
            "{} frame states stay OPEN until a mount pack",
            sheet.block_name()
        );
    }
}

/// CONFIRMED: install loader reads Interface1.opi and Playing1.opi from a given root. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: filesystem loader, synthetic archive.
#[test]
fn install_loader_reads_archives_from_given_root() {
    let root = test_scratch_root("reads");
    let interface_dir = root.join("O2Jam/Image");
    std::fs::create_dir_all(&interface_dir).expect("scratch dir writable");
    let interface = o2jam_file::test_archive::build_archive(&[("a.ojs", b"a")]);
    let playing = o2jam_file::test_archive::build_archive(&[("b.ojs", b"b")]);
    std::fs::write(interface_dir.join("Interface1.opi"), &interface)
        .expect("scratch file writable");
    std::fs::write(interface_dir.join("Playing1.opi"), &playing).expect("scratch file writable");
    let loaded = read_install_archives(&root);
    assert_eq!(
        loaded.interface.as_ref().map(|bytes| bytes.as_slice()),
        Some(interface.as_slice())
    );
    assert_eq!(
        loaded.playing.as_ref().map(|bytes| bytes.as_slice()),
        Some(playing.as_slice())
    );
}

/// CONFIRMED: missing install root yields empty InstallArchives. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: clean skip contract.
#[test]
fn install_loader_skips_cleanly_without_game_data() {
    let root = test_scratch_root("missing");
    std::fs::create_dir_all(&root).expect("scratch dir writable");
    let loaded = read_install_archives(&root);
    assert_eq!(loaded, InstallArchives::default());
}

/// CONFIRMED: repeated install archive reads share the same Arc bytes. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: cache contract, skips without install-root.
#[test]
fn repeated_staging_reuses_one_cached_archive_pair_when_root_is_present() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let first = read_install_archives(&root);
    let (Some(first_interface), Some(first_playing)) =
        (first.interface.as_ref(), first.playing.as_ref())
    else {
        println!("SKIP repeated_staging_reuses_one_cached_archive_pair_when_root_is_present: missing install-root archives");
        return;
    };
    let second = read_install_archives(&root);
    assert!(
        Arc::ptr_eq(
            first_interface,
            second.interface.as_ref().expect("interface stays staged")
        ),
        "interface bytes must be shared, not copied"
    );
    assert!(
        Arc::ptr_eq(
            first_playing,
            second.playing.as_ref().expect("playing stays staged")
        ),
        "playing bytes must be shared, not copied"
    );
}

/// CONFIRMED: a missing root returns empty without evicting cached archives. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: cache contract, skips without install-root.
#[test]
fn missing_root_never_displaces_cached_archives_when_data_is_hidden() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let present = read_install_archives(&root);
    let Some(interface) = present.interface.as_ref() else {
        println!("SKIP missing_root_never_displaces_cached_archives_when_data_is_hidden: missing install-root archives");
        return;
    };
    let hidden = root.join("No/Such");
    assert_eq!(
        read_install_archives(&hidden),
        InstallArchives::default(),
        "a missing root stages no archives"
    );
    let after_hidden = read_install_archives(&root);
    assert!(
        Arc::ptr_eq(
            interface,
            after_hidden.interface.as_ref().expect("still staged")
        ),
        "a missing root must not evict cached archives"
    );
}

/// Scratch dir under `target/`: hermetic, never `/tmp`, and
/// git-ignored with the rest of the build tree.
fn test_scratch_root(case: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/staging-loader-test")
        .join(case)
}

/// CONFIRMED: scrollbar parameter rows are not treated as missing files. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure parser/staging miss filter.
#[test]
fn scrollbar_params_never_warn() {
    let list = [
        "NUMBER_OF_STATE 0x01",
        "STATE_ROOM 0x02",
        "{",
        "BOUND \"State_Room.bnd\"",
        "IDC_ROOM 0X13000000",
        "IDC_LIST 0X13500001 \"Room_List.ojs\"",
        "IDC_SCROLL 0X13021016 \"O2_SBS_VERT\t7\t\t100\"",
        "}",
        "",
    ]
    .join("\n");
    let archive = o2jam_file::test_archive::build_archive(&[
        ("ControlList_Interface.txt", list.as_bytes()),
        (
            "State_Room.bnd",
            &bnd_blob(&[(10, 20, 30, 40), (50, 60, 70, 80)]),
        ),
        ("Room_List.ojs", &sprite55_blob(2, 2, &[1; 8])),
    ]);
    let report = stage_state(&archive, State::Room, StageContext::default());
    assert!(report.art.is_some());
    assert!(
        report.misses.is_empty(),
        "scrollbar params are never files: {:?}",
        report.misses
    );
}
/// Seam: pure dialog table (SelectMusic host = Waiting); no exe runtime claim.
#[test]
fn dialog_rows_name_host_state_and_block() {
    assert_eq!(DIALOG_TABLE.len(), 10);
    for row in DIALOG_TABLE {
        assert_eq!(row.block, row.dialog.block_name());
        assert_eq!(row.host, row.dialog.host());
    }
}

/// Seam: pure block-name table including `DAILOG_SELECTMUSIC`; no exe
/// runtime claim.
#[test]
fn dialogs_key_by_their_block_names() {
    assert_eq!(Dialog::SelectMusic.block_name(), "DAILOG_SELECTMUSIC");
    assert_eq!(Dialog::ChannelInfo.block_name(), "DIALOG_CHANNEL_INFO");
    assert_eq!(Dialog::PlanetOption.block_name(), "DIALOG_OPTION_KEY");
    assert_eq!(
        Dialog::PlanetOptionSound.block_name(),
        "DIALOG_OPTION_SOUND"
    );
    assert_eq!(Dialog::PlanetOptionGame.block_name(), "DIALOG_OPTION_GAME");
    assert_eq!(Dialog::PlanetQuit.block_name(), "DIALOG_QUESTION1");
    assert_eq!(Dialog::CreateRoom.block_name(), "DIALOG_CREATEROOM");
    assert_eq!(Dialog::InputPassword.block_name(), "DIALOG_INPUTPASSWORD");
    assert_eq!(Dialog::ChargeCash.block_name(), "DIALOG_CHARGECASH");
}

/// Seam: pure host-state mapping; SelectMusic is mounted over Waiting; no
/// exe runtime claim.
#[test]
fn dialog_hosts_follow_the_mount() {
    assert_eq!(Dialog::SelectMusic.host(), State::Waiting);
    assert_eq!(Dialog::ChannelInfo.host(), State::Planet);
    assert_eq!(Dialog::PlanetOption.host(), State::Planet);
    assert_eq!(Dialog::PlanetOptionSound.host(), State::Planet);
    assert_eq!(Dialog::PlanetOptionGame.host(), State::Planet);
    assert_eq!(Dialog::PlanetQuit.host(), State::Planet);
    assert_eq!(Dialog::CreateRoom.host(), State::Room);
    assert_eq!(Dialog::InputPassword.host(), State::Room);
}

/// Seam: pure dialog enum/string round trip; no exe runtime claim.
#[test]
fn dialog_block_name_round_trips_through_from_block() {
    for dialog in [
        Dialog::SelectMusic,
        Dialog::ChannelInfo,
        Dialog::PlanetOption,
        Dialog::PlanetOptionSound,
        Dialog::PlanetOptionGame,
        Dialog::PlanetQuit,
        Dialog::CreateRoom,
        Dialog::InputPassword,
    ] {
        assert_eq!(Dialog::from_block(dialog.block_name()), Some(dialog));
    }
    assert_eq!(Dialog::from_block("STATE_ROOM"), None);
    assert_eq!(Dialog::from_block("Dialog_ChannelSelectBar.ojs"), None);
}

/// Synthetic archive holding one dialog block: `named` bodies are
/// block entries (table-driven), `unnamed` bodies sit in the archive
/// with no block entry (never staged, like the code-mounted bar).
fn dialog_archive(block: &str, bind: &str, named: &[&str], unnamed: &[&str]) -> Vec<u8> {
    let entries = named
        .iter()
        .enumerate()
        .map(|(index, body)| format!("IDC_ROW{index} 0X8C10000{} \"{body}\"", index + 1))
        .collect::<Vec<_>>()
        .join("\n");
    let list = [
        "NUMBER_OF_DIALOG 0x01".to_owned(),
        format!("{block} 0x02"),
        "{".to_owned(),
        format!("BOUND \"{bind}\""),
        "IDC_DIALOG 0X8C000000".to_owned(),
        entries,
        "}".to_owned(),
        String::new(),
    ]
    .join("\n");
    let bind_blob = bnd_blob(&[(10, 20, 30, 40), (50, 60, 70, 80)]);
    let owned: Vec<Vec<u8>> = named
        .iter()
        .chain(unnamed.iter())
        .map(|_| sprite55_blob(2, 2, &[1; 8]))
        .collect();
    let mut files: Vec<(&str, &[u8])> = vec![
        ("ControlList_Interface.txt", list.as_bytes()),
        (bind, &bind_blob),
    ];
    for (name, blob) in named.iter().chain(unnamed.iter()).zip(owned.iter()) {
        files.push((name, blob));
    }
    o2jam_file::test_archive::build_archive(&files)
}

/// Seam: pure synthetic archive parse/stage (two named bodies spawn two
/// placements); no exe runtime claim.
#[test]
fn select_music_stages_over_waiting() {
    let archive = dialog_archive(
        "DAILOG_SELECTMUSIC",
        "Dialog_SelectMusic.bnd",
        &["Select_Song.ojs", "Select_Artist.ojs"],
        &[],
    );
    let report = stage_dialog(&archive, Dialog::SelectMusic, StageContext::default());
    assert!(report.misses.is_empty(), "{:?}", report.misses);
    let art = report
        .art
        .expect("select-music stages with synthetic bytes");
    assert_eq!(art.placements.len(), 2);
    assert!(art.figures.contains_key("Select_Song.ojs"));
    assert!(art.figures.contains_key("Select_Artist.ojs"));
}

/// CONFIRMED: DIALOG_CHANNEL_INFO stages two placements with the backdrop figure. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic archive dialog staging.
#[test]
fn channel_info_stages_over_planet() {
    let archive = dialog_archive(
        "DIALOG_CHANNEL_INFO",
        "Dialog_ChannelInfo.bnd",
        &["Dialog_ChannelInfo.ojs", "ChannelInfo_CH_Back.ojs"],
        &[],
    );
    let report = stage_dialog(&archive, Dialog::ChannelInfo, StageContext::default());
    assert!(report.misses.is_empty(), "{:?}", report.misses);
    let art = report
        .art
        .expect("channel info stages with synthetic bytes");
    assert_eq!(art.placements.len(), 2);
    assert!(art.figures.contains_key("Dialog_ChannelInfo.ojs"));
}

/// CONFIRMED: Planet option and quit dialog rows stage their figures. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic archive dialog staging.
#[test]
fn planet_sheets_stage_over_planet() {
    let option = dialog_archive(
        "DIALOG_OPTION_KEY",
        "Dialog_Option_Key.bnd",
        &["Dialog_Option_Key.ojs"],
        &[],
    );
    let quit = dialog_archive(
        "DIALOG_QUESTION1",
        "Dialog_Question1.bnd",
        &["Dialog_Question1.ojs"],
        &[],
    );
    let ctx = StageContext::default();
    let option_art = stage_dialog(&option, Dialog::PlanetOption, ctx)
        .art
        .expect("option sheet stages");
    let quit_art = stage_dialog(&quit, Dialog::PlanetQuit, ctx)
        .art
        .expect("quit sheet stages");
    assert!(option_art.figures.contains_key("Dialog_Option_Key.ojs"));
    assert!(quit_art.figures.contains_key("Dialog_Question1.ojs"));
}

/// Ticket #244: the relay-down notice uses the same declaration as
/// every other popup. `DIALOG_INFORMATION` is a named block over
/// Planet, and its `Info_OK.ojs` body stages with the sheet.
/// CONFIRMED: DIALOG_INFORMATION maps to Planet host and stages its one-OK sheet figures. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic archive dialog staging.
#[test]
fn information_dialog_stages_the_one_ok_sheet() {
    assert_eq!(Dialog::Information.block_name(), "DIALOG_INFORMATION");
    assert_eq!(Dialog::Information.host(), State::Planet);
    assert_eq!(
        Dialog::from_block("DIALOG_INFORMATION"),
        Some(Dialog::Information)
    );
    let archive = dialog_archive(
        "DIALOG_INFORMATION",
        "Dialog_Information.bnd",
        &["Dialog_Information.ojs", "Info_OK.ojs"],
        &[],
    );
    let art = stage_dialog(&archive, Dialog::Information, StageContext::default())
        .art
        .expect("information sheet stages with synthetic bytes");
    assert!(art.figures.contains_key("Dialog_Information.ojs"));
    assert!(art.figures.contains_key("Info_OK.ojs"));
}

/// CONFIRMED: create-room and password dialogs stage figures even with no caller. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic archive dialog staging.
#[test]
fn room_dialogs_stage_without_a_caller() {
    let create = dialog_archive(
        "DIALOG_CREATEROOM",
        "Dialog_CreateRoom.bnd",
        &["Dialog_CreateRoom.ojs"],
        &[],
    );
    let password = dialog_archive(
        "DIALOG_INPUTPASSWORD",
        "Dialog_Password.bnd",
        &["Dialog_Password.ojs"],
        &[],
    );
    let ctx = StageContext::default();
    let create_art = stage_dialog(&create, Dialog::CreateRoom, ctx)
        .art
        .expect("create-room stages");
    let password_art = stage_dialog(&password, Dialog::InputPassword, ctx)
        .art
        .expect("input-password stages");
    assert!(create_art.figures.contains_key("Dialog_CreateRoom.ojs"));
    assert!(password_art.figures.contains_key("Dialog_Password.ojs"));
}

/// CONFIRMED: Dialog_ChannelSelectBar is not staged by the table-driven dialog row. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic archive; bar code-mounted by caller.
#[test]
fn table_driven_bodies_leave_the_select_bar_to_the_caller() {
    let archive = dialog_archive(
        "DIALOG_CHANNEL_INFO",
        "Dialog_ChannelInfo.bnd",
        &["Dialog_ChannelInfo.ojs"],
        &["Dialog_ChannelSelectBar.ojs"],
    );
    let report = stage_dialog(&archive, Dialog::ChannelInfo, StageContext::default());
    let art = report
        .art
        .expect("channel info stages with synthetic bytes");
    assert!(
        !art.figures.contains_key("Dialog_ChannelSelectBar.ojs"),
        "the bar is code-mounted at the Dialog object, never table-driven"
    );
}
/// OPEN DEVIATION: diagnostic probe with no assertion (prints top-row
/// placements/overlaps from install-root); no exe static claim and it skips
/// without install-root. Next evidence step: assert the staged top-band rects
/// against the bound `.bnd` records.
#[test]
fn probe_waiting_top_overlaps() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../install-root/O2Jam/Image/Interface1.opi");
    let Ok(bytes) = std::fs::read(&path) else {
        println!("SKIP probe_waiting_top_overlaps: install-root absent");
        return;
    };
    let report = crate::staging::stage_state(
        &bytes,
        crate::staging::State::Waiting,
        crate::staging::StageContext::default(),
    );
    let art = report.art.expect("stages");
    let mut top: Vec<_> = art.placements.iter().filter(|p| p.rect.y < 60).collect();
    top.sort_by_key(|p| (p.rect.x, p.rect.y));
    for p in &top {
        eprintln!(
            "{} code={:08X} rect={},{},{}x{} role={:?}",
            p.id, p.code, p.rect.x, p.rect.y, p.rect.w, p.rect.h, p.role
        );
    }
    // pairwise overlap among top-row buttons
    for (i, a) in top.iter().enumerate() {
        for b in &top[i + 1..] {
            let overlap_x =
                a.rect.x < b.rect.x + b.rect.w as i32 && b.rect.x < a.rect.x + a.rect.w as i32;
            let overlap_y =
                a.rect.y < b.rect.y + b.rect.h as i32 && b.rect.y < a.rect.y + a.rect.h as i32;
            if overlap_x && overlap_y {
                eprintln!("OVERLAP {} vs {}", a.id, b.id);
            }
        }
    }
}

/// OPEN DEVIATION: diagnostic probe with no assertion (prints Waiting
/// buttons); no exe static claim and it skips without install-root. Next
/// evidence step: replace with an asserted staging pin.
#[test]
fn probe_waiting_buttons_all() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../install-root/O2Jam/Image/Interface1.opi");
    let Ok(bytes) = std::fs::read(&path) else {
        println!("SKIP probe_waiting_buttons_all: install-root absent");
        return;
    };
    let report = crate::staging::stage_state(
        &bytes,
        crate::staging::State::Waiting,
        crate::staging::StageContext::default(),
    );
    let art = report.art.expect("stages");
    let mut all: Vec<_> = art.placements.iter().collect();
    all.sort_by_key(|p| (p.rect.y, p.rect.x));
    for p in &all {
        if p.id.contains("BUTTON") || p.rect.y < 45 {
            eprintln!(
                "{} code={:08X} rect={},{},{}x{} role={:?}",
                p.id, p.code, p.rect.x, p.rect.y, p.rect.w, p.rect.h, p.role
            );
        }
    }
}

/// OPEN DEVIATION: diagnostic probe with no assertion (prints right-side
/// placements/overlaps); no exe static claim and it skips without install-root.
/// Next evidence step: replace with an asserted staging pin.
#[test]
fn probe_waiting_right_side() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../install-root/O2Jam/Image/Interface1.opi");
    let Ok(bytes) = std::fs::read(&path) else {
        println!("SKIP probe_waiting_right_side: install-root absent");
        return;
    };
    let report = crate::staging::stage_state(
        &bytes,
        crate::staging::State::Waiting,
        crate::staging::StageContext::default(),
    );
    let art = report.art.expect("stages");
    let mut all: Vec<_> = art.placements.iter().filter(|p| p.rect.x >= 600).collect();
    all.sort_by_key(|p| (p.rect.y, p.rect.x));
    for p in &all {
        eprintln!(
            "{} code={:08X} rect={},{},{}x{} role={:?}",
            p.id, p.code, p.rect.x, p.rect.y, p.rect.w, p.rect.h, p.role
        );
    }
    // all pairwise overlaps excluding the backdrop
    let items: Vec<_> = art.placements.iter().filter(|p| p.rect.w < 800).collect();
    for (i, a) in items.iter().enumerate() {
        for b in &items[i + 1..] {
            let ox = a.rect.x < b.rect.x + b.rect.w as i32 && b.rect.x < a.rect.x + a.rect.w as i32;
            let oy = a.rect.y < b.rect.y + b.rect.h as i32 && b.rect.y < a.rect.y + a.rect.h as i32;
            if ox && oy && a.id != b.id {
                eprintln!("OVERLAP {} vs {}", a.id, b.id);
            }
        }
    }
}

/// #428: the payment page's nine bound placements map to their parsed
/// `.bnd` rects. Live caller chain: main.rs::run_play ->
/// assemble_online_session -> session::OnlineSession::stage_live_art ->
/// live_art::stage_payment_sheets -> staging::stage_payment_pages ->
/// stage_state -> bind_scene_rects -> o2jam_file::parse_bnd (the same
/// rows are staged here; install data is local-only and CI skips).
/// CONFIRMED: installed Payment page maps nine bound placements to pinned corners. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: install-data bind proof.
#[test]
fn payment_page_maps_its_nine_bound_rects_from_the_installed_declaration() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP payment_page_maps_its_nine_bound_rects_from_the_installed_declaration: missing install-root interface archive");
        return;
    };
    let page = PAYMENT_PAGES[0];
    let pages = stage_payment_pages(&interface, StageContext::default());
    let art = pages.art_for(page).expect("payment page stages");
    let rows: Vec<_> = payment_page_placements(&art.placements, page)
        .into_iter()
        .map(|placed| (placed.id.clone(), placed.rect))
        .collect();
    let expected = [
        ("IDC_BACK_SPAYMENT", rect_from_corners(0, 0, 800, 600)),
        (
            "IDC_TEXT_SPAYMENT_MGMONEY",
            rect_from_corners(82, 513, 177, 526),
        ),
        (
            "IDC_TEXT_SPAYMENT_O2MONEY",
            rect_from_corners(82, 540, 177, 553),
        ),
        (
            "IDC_BUTTON_SPAYMENT_EXIT",
            rect_from_corners(712, 570, 793, 592),
        ),
        (
            "IDC_IMAGE_SPAYMENT_WEB",
            rect_from_corners(26, 61, 773, 481),
        ),
        (
            "IDC_IMAGE_SPAYMENT_LOADING",
            rect_from_corners(619, 529, 738, 552),
        ),
        (
            "IDC_TEXT_SPAYMENT_O2CASH",
            rect_from_corners(259, 513, 333, 525),
        ),
        (
            "IDC_TEXT_SPAYMENT_MUSICCASH",
            rect_from_corners(259, 535, 333, 547),
        ),
        (
            "IDC_TEXT_SPAYMENT_ITEMCASH",
            rect_from_corners(259, 557, 333, 569),
        ),
    ]
    .into_iter()
    .map(|(id, rect)| (id.to_owned(), rect))
    .collect::<Vec<_>>();
    assert_eq!(rows, expected);
}

/// #428 seam arm: a zero-record bind stages a zero rect, never a
/// canned geometry. No install-root dependency.
/// CONFIRMED: zero bnd record stages one zero rect with no invented geometry. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic zero-record bind.
#[test]
fn payment_page_keeps_a_zero_rect_record_without_inventing_geometry() {
    let list = [
        "NUMBER_OF_STATE 0x01",
        "STATE_PAYMENT 0x01",
        "{",
        "BOUND \"State_Payment.bnd\"",
        "IDC_BACK_SPAYMENT 0X1D100001",
        "}",
        "",
    ]
    .join("\n");
    let archive = o2jam_file::test_archive::build_archive(&[
        ("ControlList_Interface.txt", list.as_bytes()),
        ("State_Payment.bnd", &bnd_blob(&[(0, 0, 0, 0)])),
    ]);
    let art = stage_state(&archive, State::Payment, StageContext::default())
        .art
        .expect("dead record still stages its parsed slot");
    let mapped = payment_page_placements(&art.placements, PAYMENT_PAGES[0]);
    assert_eq!(mapped.len(), 1);
    assert_eq!(mapped[0].rect, rect_from_corners(0, 0, 0, 0));
}

/// #470: the gift page's twelve bound placements map to their parsed
/// `.bnd` rects, including the two declared controls that share one
/// rect. Live caller chain: main.rs::run_play -> assemble_online_session
/// -> session::OnlineSession::stage_live_art ->
/// live_art::stage_payment_sheets -> staging::stage_payment_pages ->
/// stage_state -> bind_scene_rects -> o2jam_file::parse_bnd (the same
/// rows are staged here; install data is local-only and CI skips).
/// CONFIRMED: installed Payment2 page maps twelve bound placements incl. twin rects. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: install-data bind proof.
#[test]
fn gift_page_maps_its_twelve_bound_rects_from_the_installed_declaration() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP gift_page_maps_its_twelve_bound_rects_from_the_installed_declaration: missing install-root interface archive");
        return;
    };
    let page = PAYMENT_PAGES[1];
    let pages = stage_payment_pages(&interface, StageContext::default());
    let art = pages.art_for(page).expect("gift page stages");
    let rows: Vec<_> = payment_page_placements(&art.placements, page)
        .into_iter()
        .map(|placed| (placed.id.clone(), placed.rect))
        .collect();
    let expected = [
        ("IDC_BACK_SPAYMENT2", rect_from_corners(0, 0, 800, 600)),
        (
            "IDC_TEXT_SPAYMENT2_MGMONEY",
            rect_from_corners(82, 513, 177, 526),
        ),
        (
            "IDC_TEXT_SPAYMENT2_O2MONEY",
            rect_from_corners(82, 540, 177, 553),
        ),
        (
            "IDC_BUTTON_SPAYMENT2_EXIT",
            rect_from_corners(712, 570, 793, 592),
        ),
        (
            "IDC_IMAGE_SPAYMENT2_WEB",
            rect_from_corners(26, 61, 773, 481),
        ),
        (
            "IDC_IMAGE_SPAYMENT2_LOADING",
            rect_from_corners(619, 529, 738, 552),
        ),
        (
            "IDC_TEXT_SPAYMENT2_O2CASH",
            rect_from_corners(259, 513, 333, 525),
        ),
        (
            "IDC_TEXT_SPAYMENT2_MUSICCASH",
            rect_from_corners(259, 535, 333, 547),
        ),
        (
            "IDC_TEXT_SPAYMENT2_ITEMCASH",
            rect_from_corners(259, 557, 333, 569),
        ),
        (
            "IDC_BUTTON_SPAYMENT2_FREEPASS",
            rect_from_corners(653, 9, 775, 41),
        ),
        (
            "IDC_BUTTON_SPAYMENT2_COUPON",
            rect_from_corners(653, 9, 775, 41),
        ),
        (
            "IDC_BUTTON_SPAYMENT2_CASHCHARGE",
            rect_from_corners(71, 560, 170, 590),
        ),
    ]
    .into_iter()
    .map(|(id, rect)| (id.to_owned(), rect))
    .collect::<Vec<_>>();
    assert_eq!(rows, expected);
}

/// #470 seam arm: the merged live sheet keeps both page groups, so a
/// rect belongs to exactly one declared page. Install data skipped in CI.
/// CONFIRMED: merged payment sheet keeps 9 and 12 placements per page group. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: install-data bind proof.
#[test]
fn merged_payment_sheet_keeps_both_declared_page_groups() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP merged_payment_sheet_keeps_both_declared_page_groups: missing install-root interface archive");
        return;
    };
    let merged = stage_payment_pages(&interface, StageContext::default()).into_merged();
    let counts: Vec<_> = PAYMENT_PAGES
        .iter()
        .map(|page| payment_page_placements(&merged.placements, *page).len())
        .collect();
    assert_eq!(counts, vec![9, 12]);
}

/// Entry state 3 mounts four set-item cards. The exe clones the
/// art-less `SET` children (title, avatar, prices, type lines) at each
/// `SETITEM_EX` parent origin; `FUN_00498bc0` / `FUN_004a0660`
/// (`ev_5bee92ef…be`, `ev_fcb4e981…cc54`) refresh that block, and the
/// 7.55 entry frame shows one caption/avatar stack per card.
/// Live caller chain: `main.rs::stage_online_identity` ->
/// `ScreenGame::stage_exe_item_shop_catalog` -> `visit_side(Shop)` ->
/// `mount_staged_side_art` -> `stage_state(STATE_SHOP)`.
/// CONFIRMED: four SETITEM_EX cards clone avatar/title children at card origins. Evidence: ev_9e171cfc0f9c823f4798d0f229184dfdebad3cef451e4ce6f7c6d01c59515485; seam: install-data bind + clone attach 0x50dcc0.
#[test]
fn set_item_card_children_stage_once_under_each_card_origin() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!("SKIP set_item_card_children_stage_once_under_each_card_origin: missing install-root interface archive");
        return;
    };
    let art = stage_state(&interface, State::Shop, StageContext::default())
        .art
        .expect("STATE_SHOP stages from the installed bind file");
    let avatar_cells: Vec<_> = art
        .placements
        .iter()
        .filter(|placed| placed.code == 0x1470_008D)
        .collect();
    assert_eq!(
        avatar_cells.len(),
        4,
        "four set-item cards, not one template"
    );
    let origins = [220, 361, 502, 643];
    for (slot, placed) in avatar_cells.iter().enumerate() {
        assert_eq!(placed.rect.x, origins[slot], "card {slot} avatar x");
        assert_eq!(placed.rect.y, 86, "card {slot} avatar y");
        assert_eq!(placed.role, crate::avatar::PlacementRole::Clone);
    }
    let titles: Vec<_> = art
        .placements
        .iter()
        .filter(|placed| placed.code == 0x1440_008E)
        .collect();
    assert_eq!(titles.len(), 4, "one title caption per card");
}

/// The census lists eight state containers as interactive rows; this guard
/// pins four of them: `IDC_STATE_PLANET` (`0x19000000`),
/// `IDC_STATE_RESULT` (`0x17000000`), `IDC_STATE_WAIT` (`0x16000000`) and
/// `IDC_STATE_MYROOM` (`0x15000000`). None takes a hit area in 7.55. Each is
/// the block-self row of its `ControlList` block. The state-open stager
/// `FUN_0048a060` (VA `0x48a060`, file `0x8a060`) builds a control only for a
/// record whose middle byte is non-zero (`AND EDX,0xff0000` at VA `0x48a134`,
/// file `0x8a134`,
/// ev_7654802812c1c2d160b47c49ce5f5858334b8c8947d54277e319b1dd910aa512),
/// and the exe's rect getter `FUN_00548640` (VA `0x548640`, file `0x548640`)
/// computes the record ordinal as the unsigned `(code & 0xfff) - 1`: a zero
/// low word wraps to `0xffffffff`, fails the rect-count bound and stores the
/// all-zero rect
/// (ev_a06221c3a7c4a669cde688aa36ea69c42d0d55914fc6ccc813fe8ab9a3c0a04d,
/// ev_eb6aa2341f0d2217879c3b66b56d76ff6621348a98e193ec9d3c5ff70e5b18c0).
/// A four-byte search for the Waiting code over `.text` matches once, at
/// VA `0x5d9e85` (file `0x1d9e85`), where the listing reads
/// `MOV dword ptr [ESI + 0x88],0x16`: the match is the small immediate
/// `0x16`, not the code (ev_36c21057bdd57e4c0601203004f3d3538c9a135568c67293e57ffc5efe67e593,
/// ev_d40f93532c850e837a48f06dbe9848f0c6be783a57e8a5a251eeaf8a50553db9).
/// The MyRoom literal has no such match at all: the complete 2,351,104-byte
/// `.text` search returns zero
/// (ev_364ab5a8388cb49979e4538053aab2e7bcaead927b03cef1b734f55636e9b7d6).
/// `avatar::entry_takes_rect` drops such a row before any placement or
/// click test, while the emblem and back buttons of the same block keep
/// their rects.
/// Live caller chain: `main.rs::run_play` -> `assemble_online_session` ->
/// `OnlineSession::stage_live_art` -> `live_art::stage_live_scenes` ->
/// `stage_state(State::Planet | State::Result | State::Waiting | State::MyRoom)` ->
/// `read_control_list`.
/// Install data is local-only: CI skips cleanly.
/// CONFIRMED: state container self rows drop before placements while sibling buttons keep rects. Evidence: ev_c4db74c1ddc3b4150581329ce9927e8093b8845d54708633c9a3c69dfd04f5e9, ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; seam: stager 0x48a060 gate + rect getter 0x548640; install data.
#[test]
fn state_container_self_rows_take_no_rect_beside_their_sibling_buttons() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!(
            "SKIP state_container_self_rows_take_no_rect_beside_their_sibling_buttons: missing install-root interface archive"
        );
        return;
    };
    let list = read_control_list(&interface, INTERFACE_LIST).expect("installed ControlList parses");
    // (state, container self code, one clickable sibling of the same block)
    let rows = [
        (State::Planet, 0x1900_0000u32, 0x1920_1002u32),
        (State::Result, 0x1700_0000u32, 0x1720_0005u32),
        (State::Waiting, 0x1600_0000u32, 0x1620_0002u32),
        (State::MyRoom, 0x1500_0000u32, 0x1520_0002u32),
    ];
    for (state, container, button) in rows {
        let block_name = state.block_name();
        let block = scene_block(&list, block_name)
            .unwrap_or_else(|| panic!("{block_name} is declared in the installed list"));
        let entries = block.all_entries();
        let container_row = entries
            .iter()
            .copied()
            .find(|entry| entry.code == container)
            .unwrap_or_else(|| panic!("{container:#010x} is the block-self row of {block_name}"));
        assert!(
            !entry_takes_rect(container_row),
            "{container:#010x} carries a zero low word, so the exe stores the all-zero rect"
        );
        let button_row = entries
            .iter()
            .copied()
            .find(|entry| entry.code == button)
            .unwrap_or_else(|| panic!("{button:#010x} is declared in {block_name}"));
        assert!(
            entry_takes_rect(button_row),
            "{button:#010x} keeps its ordinal rect beside the container row"
        );
        let art = stage_state(&interface, state, StageContext::default())
            .art
            .unwrap_or_else(|| panic!("{block_name} stages from the installed bind file"));
        assert!(
            !art.placements.iter().any(|placed| placed.code == container),
            "the container self row stages no clickable placement"
        );
    }
}

/// The chat strip's four faces come from the sheet alone: the composite's
/// own rect plus each child's authored offset. `State_Room.bnd` authors
/// the up arrow at `(1,1)`, the `SCROLLBAR` thumb at `(1,19)` 18x18, the
/// `SCROLLRANGE` track at `(1,19)` 18x89 and the down arrow at `(1,108)`
/// under the composite `IDC_SCROLL_SROOM_CHAT` at `(591,428)` 20x127;
/// `State_Waiting.bnd` authors them at `(0,0)`, `(0,18)`, `(0,18)` and
/// `(0,87)` under its composite at `(496,451)` 18x105. The exe writes the
/// parent origin into every `SET` child rect (`docs/ui-loader.md` step 8,
/// write-back helper `0x5487B0`, ev_3a869bb7…), so each face stages at the
/// sum — the sprite-less track included, which the generic expansion
/// skips and [`stage_chat_strip_faces`] covers.
///
/// Live caller chain: `main.rs::run_play` -> `assemble_online_session` ->
/// `OnlineSession::stage_live_art` -> `live_art::stage_live_scenes` ->
/// `stage_state(State::Room | State::Waiting)` -> `stage_bound_row_hiding`
/// -> `stage_chat_strip_faces`. Install data is local-only: CI skips
/// cleanly.
/// OPEN DEVIATION: archive staging invariant for the Waiting/Room chat
/// strips; the exe pairing write-back is not freshly traced here. Next
/// evidence step: fresh REA of the SET clone write-back; skips without
/// install-root.
#[test]
fn chat_strip_faces_stage_at_their_composite_origin() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
    let Some(interface) = read_install_archives(&root).interface else {
        println!(
            "SKIP chat_strip_faces_stage_at_their_composite_origin: missing install-root interface archive"
        );
        return;
    };
    // (state, composite code, composite rect, [(face code, face rect)])
    let room = (
        State::Room,
        0x1302_1016u32,
        Rect {
            x: 591,
            y: 428,
            w: 20,
            h: 127,
        },
        [
            (
                0x1320_0017u32,
                Rect {
                    x: 592,
                    y: 429,
                    w: 18,
                    h: 18,
                },
                "up",
            ),
            (
                0x1320_0019u32,
                Rect {
                    x: 592,
                    y: 447,
                    w: 18,
                    h: 18,
                },
                "thumb",
            ),
            (
                0x1320_001Au32,
                Rect {
                    x: 592,
                    y: 447,
                    w: 18,
                    h: 89,
                },
                "track",
            ),
            (
                0x1320_0018u32,
                Rect {
                    x: 592,
                    y: 536,
                    w: 18,
                    h: 18,
                },
                "down",
            ),
        ],
    );
    let waiting = (
        State::Waiting,
        0x1602_102Au32,
        Rect {
            x: 496,
            y: 451,
            w: 18,
            h: 105,
        },
        [
            (
                0x1620_0038u32,
                Rect {
                    x: 496,
                    y: 451,
                    w: 18,
                    h: 18,
                },
                "up",
            ),
            (
                0x1620_003Au32,
                Rect {
                    x: 496,
                    y: 469,
                    w: 18,
                    h: 18,
                },
                "thumb",
            ),
            (
                0x1620_003Bu32,
                Rect {
                    x: 496,
                    y: 469,
                    w: 18,
                    h: 69,
                },
                "track",
            ),
            (
                0x1620_0039u32,
                Rect {
                    x: 496,
                    y: 538,
                    w: 18,
                    h: 18,
                },
                "down",
            ),
        ],
    );
    for (state, composite, composite_rect, faces) in [room, waiting] {
        let art = stage_state(&interface, state, StageContext::default())
            .art
            .unwrap_or_else(|| panic!("{state:?} stages from the installed bind file"));
        let composite_placed = art
            .placements
            .iter()
            .find(|placed| placed.code == composite)
            .unwrap_or_else(|| panic!("{state:?} stages its chat composite {composite:#010x}"));
        assert_eq!(
            composite_placed.rect, composite_rect,
            "{state:?} composite rect comes from the bind pairing"
        );
        for (code, expected, name) in faces {
            let placed = art
                .placements
                .iter()
                .find(|placed| placed.code == code)
                .unwrap_or_else(|| panic!("{state:?} stages its {name} face {code:#010x}"));
            assert_eq!(
                placed.rect, expected,
                "{state:?} {name} face sits at the composite origin plus its authored offset"
            );
            assert_eq!(
                placed.role,
                PlacementRole::Clone,
                "{state:?} {name} face is a SET child of the composite, not a template"
            );
            assert_eq!(
                placed.id, composite_placed.id,
                "{state:?} {name} face belongs to the composite instance"
            );
        }
    }
}
