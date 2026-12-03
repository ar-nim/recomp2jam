//! Per-seat Playing chrome: the occupied peer seat is the one gate.
//!
//! The 7.55 avatar builder walks eight wire seats, and only a seat whose
//! presence byte is set and whose member word carries worn art gets an
//! avatar object and chrome (VA `0x4da630`, file `0xda630`, `ev_c1b31
//! 04f…`). It then calls one painter per family with the wire seat and
//! that seat's packed, occupied-only ordinal (the `.bnd` base rect):
//! level text (`FUN_004e01d0`, file `0xe01d0`), nickname text
//! (`FUN_004e0350`, file `0xe0350`), nickname image and sign
//! (`FUN_004e0490`, file `0xe0490`), shadow (`FUN_004e00d0`, file
//! `0xe00d0`), rank (`FUN_004e1470`, file `0xe1470`), and the avatar
//! object itself (first loop of `FUN_004da630`). Evidence:
//! `ev_36c779bb79aa6b32c99d6b254c3bd5d6d7a1aec3c63950c449a7770c6b4eca6d`,
//! `ev_3967fe71a2f78dfde4fb9e654246ca49cb149fe5f3d0160cf4215a745514dd3f`,
//! `ev_42f018c6f4e46bc980f1ac545d80b774e1d8cb91b7e4ad098b5923cccbe7ec66`.
//!
//! The emblem painter (`FUN_004e08b0`, file `0xe08b0`,
//! `ev_2803f7ea94c0983adc8650a1fd45f1ed78592db434aad329d05c5d8118d532c7`)
//! addresses avatar-info rects 10..12 and has no resolved caller in REA;
//! emblems stay OPEN rather than invent a live chain.
//!
//! Geometry is never a literal here: it comes from the staged
//! `Avatar_Info.bnd` / `Map_Avatar.bnd` rects (`BYNAME_TABLE`), and the
//! template indices and offsets are the exe numbers in docs/
//! `playing-slot-chrome.md`.

use crate::avatar::{AvatarFigure, ScenePlacement};
use crate::playing::PlaySkin;
use o2jam_game::{PeerBars, PEER_SLOT_COUNT};
use o2jam_net::rooms::{JoinedRoom, RoomSlotState};
use o2jam_render::{
    draw_number, draw_text, fill_rect, pack_xrgb, scale_rect_to_frame, Frame, Rect,
};

/// Exe-literal bind sheets this painter reads; already staged beside
/// Playing by `live_art::stage_byname_sheets` through `BYNAME_TABLE`.
pub const AVATAR_INFO_BIND: &str = "Avatar_Info.bnd";
pub const MAP_AVATAR_BIND: &str = "Map_Avatar.bnd";

/// `Avatar_Info.bnd` template rects. The exe copies the occupied
/// seat's base rect and offsets the template by its origin (evidence
/// IDs above): level `+0x0`, nickname text `+0x10`, nickname image
/// `+0x20`, shadow `+0x30`, rank `+0x90`.
const LEVEL_TEMPLATE: usize = 0;
const NICKNAME_TEXT_TEMPLATE: usize = 1;
const NICKNAME_IMAGE_TEMPLATE: usize = 2;
const SHADOW_TEMPLATE: usize = 3;
const RANK_TEMPLATE: usize = 9;

/// Sign placement in `FUN_004e0490` (file `0xe0490`): x is 500 plus
/// the nickname text rect width, y is `0xbe + seat*0x28`.
const SIGN_X_BASE: i32 = 500;
const SIGN_Y_BASE: i32 = 0xbe;
const SIGN_ROW_STEP: i32 = 0x28;

/// Rank field in `FUN_004e1470` (file `0xe1470`): text starts at the
/// rank rect origin shifted `(-0x30, +0x1a)`.
const RANK_TEXT_DX: i32 = -0x30;
const RANK_TEXT_DY: i32 = 0x1a;

/// OHM mark y shift in `FUN_004e0b00` (file `0xe0b00`): the view goes
/// to `(seat base x, seat base y + 0xc)`; OHMEFFECT uses the base y.
pub const OHM_Y_OFFSET_NATIVE: i32 = 0xc;

const LEVEL_COLOR: u32 = pack_xrgb(0xFF, 0xFF, 0xFF);
const NICKNAME_COLOR: u32 = pack_xrgb(0xFF, 0xFF, 0xFF);
const NICKNAME_PLATE_COLOR: u32 = pack_xrgb(0x28, 0x38, 0x58);
const SHADOW_COLOR: u32 = pack_xrgb(0x08, 0x08, 0x08);
const RANK_COLOR: u32 = pack_xrgb(0xFF, 0xC8, 0x40);
const SIGN_COLOR: u32 = pack_xrgb(0xC0, 0xD8, 0xE8);

/// Display words of one occupied Playing seat. The wire room supplies
/// nickname and level; the 4015 rank mirror supplies the place byte
/// the rank painter reads. None of these words is a global switch.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlayingChromeSeat {
    /// Peer nickname, from its occupied joined-room member.
    pub nickname: String,
    /// Peer level, from that member record.
    pub level: u32,
    /// Rank place from the peer rank mirror; `0` means undelivered.
    pub rank: u8,
    /// Sign face selector from the member's gender byte.
    pub sign: u8,
}

/// The by-name sheet placements are unnamed file-order rects; keep
/// only the parsed geometry.
#[must_use]
pub fn byname_rects(placements: &[ScenePlacement]) -> Vec<Rect> {
    placements.iter().map(|placed| placed.rect).collect()
}

/// Stage one row per connected seat. A seat enters the row only when
/// the 4015 echo has seen that slot and the joined room still holds a
/// member there — the shell's form of the exe's presence-byte plus
/// member-word gate. The row is rebuilt from state, never cached.
#[must_use]
pub fn stage_playing_chrome(
    room: Option<&JoinedRoom>,
    peer_seen: &[bool; PEER_SLOT_COUNT],
    peers: &PeerBars,
) -> [Option<PlayingChromeSeat>; PEER_SLOT_COUNT] {
    let mut seats: [Option<PlayingChromeSeat>; PEER_SLOT_COUNT] = std::array::from_fn(|_| None);
    let Some(room) = room else {
        return seats;
    };
    for slot in &room.slots {
        let index = usize::from(slot.index);
        if !peer_seen.get(index).copied().unwrap_or(false) {
            continue;
        }
        if slot.state_code != RoomSlotState::Occupied as i32 {
            continue;
        }
        let Some(member) = slot.member.as_ref() else {
            continue;
        };
        if index >= PEER_SLOT_COUNT {
            continue;
        }
        seats[index] = Some(PlayingChromeSeat {
            nickname: member.nickname.clone(),
            level: u32::try_from(member.level).unwrap_or(0),
            rank: peers.rank_row(index).unwrap_or(0),
            sign: member.gender,
        });
    }
    seats
}

/// Shift one template rect by the seat's base rect origin.
fn shifted(template: Rect, base: Rect) -> Rect {
    Rect {
        x: base.x.saturating_add(template.x),
        y: base.y.saturating_add(template.y),
        w: template.w,
        h: template.h,
    }
}

fn native_x(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

/// A missing template paints nothing, never a frame-corner smudge.
const NO_RECT: Rect = Rect {
    x: 0,
    y: 0,
    w: 0,
    h: 0,
};

fn template(rects: &[Rect], index: usize) -> Rect {
    rects.get(index).copied().unwrap_or(NO_RECT)
}

/// Paint one family per occupied seat, at its own base rect. The
/// loop's packed ordinal counts occupied seats only, as the exe's
/// `local_140` does, so an empty lower seat never shifts a peer's ink.
pub fn paint_playing_slot_chrome(
    frame: &mut Frame<'_>,
    avatar_info: &[Rect],
    map_avatar: &[Rect],
    seats: &[Option<PlayingChromeSeat>; PEER_SLOT_COUNT],
    figures: &[Option<AvatarFigure>; PEER_SLOT_COUNT],
    now_ms: u64,
) {
    let mut packed = 0usize;
    for (wire_seat, seat) in seats.iter().enumerate() {
        let Some(seat) = seat.as_ref() else {
            continue;
        };
        let Some(base) = avatar_info.get(packed) else {
            continue;
        };
        let level = shifted(template(avatar_info, LEVEL_TEMPLATE), *base);
        let nickname = shifted(template(avatar_info, NICKNAME_TEXT_TEMPLATE), *base);
        let plate = shifted(template(avatar_info, NICKNAME_IMAGE_TEMPLATE), *base);
        let shadow = shifted(template(avatar_info, SHADOW_TEMPLATE), *base);

        let scaled_shadow = scale_rect_to_frame(&shadow, frame.w, frame.h);
        fill_rect(frame, &scaled_shadow, SHADOW_COLOR);
        if let (Some(slot), Some(figure)) = (map_avatar.get(packed), figures.get(wire_seat)) {
            if let Some(figure) = figure.as_ref() {
                figure.paint_visible_centered(
                    frame,
                    &scale_rect_to_frame(slot, frame.w, frame.h),
                    frame.w,
                    frame.h,
                    now_ms,
                );
            }
        }
        let scaled_plate = scale_rect_to_frame(&plate, frame.w, frame.h);
        fill_rect(frame, &scaled_plate, NICKNAME_PLATE_COLOR);
        let scaled_level = scale_rect_to_frame(&level, frame.w, frame.h);
        draw_text(
            frame,
            scaled_level.x,
            scaled_level.y,
            &format!("Lv.{}", seat.level),
            LEVEL_COLOR,
        );
        let scaled_nickname = scale_rect_to_frame(&nickname, frame.w, frame.h);
        draw_text(
            frame,
            scaled_nickname.x,
            scaled_nickname.y,
            &seat.nickname,
            NICKNAME_COLOR,
        );
        if seat.rank != 0 {
            let rank_rect = shifted(template(avatar_info, RANK_TEMPLATE), *base);
            let scaled_rank = scale_rect_to_frame(&rank_rect, frame.w, frame.h);
            draw_number(
                frame,
                scaled_rank.x + RANK_TEXT_DX,
                scaled_rank.y + RANK_TEXT_DY,
                u32::from(seat.rank),
                RANK_COLOR,
            );
        }
        let sign_x = SIGN_X_BASE.saturating_add(native_x(nickname.w));
        let sign_y = SIGN_Y_BASE + i32::try_from(wire_seat).unwrap_or(0) * SIGN_ROW_STEP;
        draw_text(
            frame,
            sign_x,
            sign_y,
            if seat.sign % 2 == 0 { "F" } else { "M" },
            SIGN_COLOR,
        );
        packed += 1;
    }
}

/// Paint the animated per-seat art the Playing avatar builder arms
/// (`FUN_004e0b00`/`FUN_004e0bf0`, files `0xe0b00`/`0xe0bf0`, ev
/// `ev_e4351fa9…`). Both families bind by the occupied-only ordinal:
/// the OHM mark loops at base y + `0xc`, the OHM effect plays once at
/// the base origin, and the EFFECTJAM body plays once centered on the
/// base rect. Missing bodies paint nothing; the seat gate is the same
/// presence-and-member test as the rest of the chrome.
pub fn paint_playing_avatar_animations(
    frame: &mut Frame<'_>,
    avatar_info: &[Rect],
    seats: &[Option<PlayingChromeSeat>; PEER_SLOT_COUNT],
    skin: &PlaySkin,
    now_ms: u64,
) {
    let mut packed = 0usize;
    for seat in seats {
        if seat.is_none() {
            continue;
        }
        let Some(base) = avatar_info.get(packed) else {
            continue;
        };
        let scaled = scale_rect_to_frame(base, frame.w, frame.h);
        let ohm_origin = scale_rect_to_frame(
            &Rect {
                x: base.x,
                y: base.y.saturating_add(OHM_Y_OFFSET_NATIVE),
                w: 1,
                h: 1,
            },
            frame.w,
            frame.h,
        );
        if let Some(ohm) = skin.avatar_ohm_frame(now_ms) {
            ohm.paint_at(frame, scaled.x, ohm_origin.y);
        }
        if let Some(effect) = skin.avatar_ohm_effect_frame(now_ms) {
            effect.paint_at(frame, scaled.x, scaled.y);
        }
        if let Some(jam) = skin.jam_flash_frame(now_ms) {
            let (w, h) = jam.extent();
            jam.paint_at(
                frame,
                scaled.x
                    + (i32::try_from(scaled.w).unwrap_or(0) - i32::try_from(w).unwrap_or(0)) / 2,
                scaled.y
                    + (i32::try_from(scaled.h).unwrap_or(0) - i32::try_from(h).unwrap_or(0)) / 2,
            );
        }
        packed += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Fixture rects are test-owned literals, not the production bind
    // file: a guard cannot pass by reading the values it pins.
    const INFO: [Rect; 10] = [
        rect(86, 37, 32, 15),
        rect(119, 37, 134, 15),
        rect(86, 55, 167, 40),
        rect(121, 194, 58, 22),
        rect(85, 55, 46, 8),
        rect(95, 3, 104, 58),
        rect(105, 38, 83, 11),
        rect(105, 25, 83, 24),
        rect(105, 11, 83, 37),
        rect(108, 109, 72, 66),
    ];
    const MAP: [Rect; 8] = [
        rect(307, 161, 300, 300),
        rect(450, 161, 300, 300),
        rect(307, 321, 300, 279),
        rect(450, 321, 300, 279),
        rect(180, 186, 300, 300),
        rect(574, 186, 226, 300),
        rect(180, 346, 300, 254),
        rect(574, 346, 226, 254),
    ];
    const OCCUPIED: usize = 2;

    const fn rect(x: i32, y: i32, w: u32, h: u32) -> Rect {
        Rect { x, y, w, h }
    }

    fn seats() -> [Option<PlayingChromeSeat>; PEER_SLOT_COUNT] {
        let mut seats: [Option<PlayingChromeSeat>; PEER_SLOT_COUNT] = std::array::from_fn(|_| None);
        seats[OCCUPIED] = Some(PlayingChromeSeat {
            nickname: "peer".to_owned(),
            level: 42,
            rank: 3,
            sign: 1,
        });
        seats
    }

    fn frames(seats: &[Option<PlayingChromeSeat>; PEER_SLOT_COUNT]) -> (Vec<u32>, Vec<u32>) {
        let no_seats: [Option<PlayingChromeSeat>; PEER_SLOT_COUNT] = std::array::from_fn(|_| None);
        let no_figures: [Option<AvatarFigure>; PEER_SLOT_COUNT] = std::array::from_fn(|_| None);
        let mut empty = vec![0u32; 800 * 600];
        let mut painted = vec![0u32; 800 * 600];
        paint_playing_slot_chrome(
            &mut Frame {
                buf: &mut empty,
                w: 800,
                h: 600,
            },
            &INFO,
            &MAP,
            &no_seats,
            &no_figures,
            0,
        );
        paint_playing_slot_chrome(
            &mut Frame {
                buf: &mut painted,
                w: 800,
                h: 600,
            },
            &INFO,
            &MAP,
            seats,
            &no_figures,
            0,
        );
        (empty, painted)
    }

    fn changed_in(empty: &[u32], painted: &[u32], box_: Rect) -> usize {
        let mut count = 0;
        for y in box_.y.max(0)..(box_.y + i32::try_from(box_.h).unwrap_or(0)).min(600) {
            for x in box_.x.max(0)..(box_.x + i32::try_from(box_.w).unwrap_or(0)).min(800) {
                let at = (y as usize) * 800 + (x as usize);
                if empty[at] != painted[at] {
                    count += 1;
                }
            }
        }
        count
    }

    fn assert_only_seat_changes(family: Rect, other_seat: Rect) {
        let (empty, painted) = frames(&seats());
        let changed = changed_in(&empty, &painted, family);
        let neighbour = changed_in(&empty, &painted, other_seat);
        assert!(changed > 0, "the occupied seat's {family:?} must ink");
        assert_eq!(neighbour, 0, "an empty seat must keep its chrome clear");
    }

    /// One occupied seat takes packed Avatar_Info rect 0; a second
    /// occupied seat would take rect 1. The other-seat probe is a
    /// distant, test-owned box so template rects cannot overlap it.
    fn other_box(family: Rect) -> Rect {
        Rect {
            x: family.x + 400,
            ..family
        }
    }

    fn seat_base() -> Rect {
        INFO[0]
    }

    // Evidence: `FUN_004e0350` file `0xe0350`, `ev_36c779bb…`.
    #[test]
    fn nickname_chrome_inks_only_the_occupied_seat() {
        let base = seat_base();
        let family = shifted(INFO[NICKNAME_TEXT_TEMPLATE], base);
        assert_only_seat_changes(family, other_box(family));
    }

    // Evidence: `FUN_004e01d0` file `0xe01d0`, `ev_36c779bb…`.
    #[test]
    fn level_chrome_inks_only_the_occupied_seat() {
        let base = seat_base();
        let family = shifted(INFO[LEVEL_TEMPLATE], base);
        assert_only_seat_changes(family, other_box(family));
    }

    // Evidence: `FUN_004e00d0` file `0xe00d0`, `ev_c1b3104f…`.
    #[test]
    fn shadow_chrome_inks_only_the_occupied_seat() {
        let base = seat_base();
        let family = shifted(INFO[SHADOW_TEMPLATE], base);
        assert_only_seat_changes(family, other_box(family));
    }

    // Evidence: `FUN_004e0490` file `0xe0490`, `ev_3967fe71…`.
    #[test]
    fn nickname_plate_chrome_inks_only_the_occupied_seat() {
        let base = seat_base();
        let family = shifted(INFO[NICKNAME_IMAGE_TEMPLATE], base);
        assert_only_seat_changes(family, other_box(family));
    }

    // Evidence: `FUN_004e0490` file `0xe0490`, `ev_3967fe71…`.
    #[test]
    fn sign_chrome_inks_only_the_occupied_seat() {
        let nickname = shifted(INFO[NICKNAME_TEXT_TEMPLATE], seat_base());
        let box_ = Rect {
            x: SIGN_X_BASE + native_x(nickname.w),
            y: SIGN_Y_BASE + i32::try_from(OCCUPIED).unwrap_or(0) * SIGN_ROW_STEP,
            w: 16,
            h: 12,
        };
        assert_only_seat_changes(box_, other_box(box_));
    }

    // Evidence: `FUN_004e1470` file `0xe1470`, `ev_42f018c6…`.
    #[test]
    fn rank_chrome_inks_only_the_occupied_seat() {
        let rank = shifted(INFO[RANK_TEMPLATE], seat_base());
        let box_ = Rect {
            x: rank.x + RANK_TEXT_DX,
            y: rank.y + RANK_TEXT_DY,
            w: 16,
            h: 12,
        };
        assert_only_seat_changes(box_, other_box(box_));
    }

    // Evidence: `FUN_004e08b0` file `0xe08b0`,
    // `ev_2803f7ea94c0983adc8650a1fd45f1ed78592db434aad329d05c5d8118d532c7`.
    // Its three emblem families read sheet records 10, 11 and 12, but the
    // shipped `Avatar_Info.bnd` carries ten. This painter has no exe caller,
    // so it is not ported; the guard only pins that an absent template
    // never aliases a rect the shell actually paints.
    #[test]
    fn unreferenced_emblem_templates_have_no_geometry_in_the_ten_record_sheet() {
        assert_eq!(INFO.len(), 10, "shipped Avatar_Info.bnd has ten records");
        for template_index in [10, 11, 12] {
            assert_eq!(
                template(&INFO, template_index),
                NO_RECT,
                "emblem template {template_index} is outside the sheet"
            );
        }
    }

    // Evidence: `FUN_004da630` first loop, file `0xda630`, `ev_c1b3104f…`.
    #[test]
    fn avatar_chrome_uses_the_occupied_seats_map_rect() {
        let (_empty, painted) = frames(&seats());
        let mut figure = AvatarFigure::default();
        figure.push_layer(crate::avatar::FigureLayer {
            image: o2jam_render::Rgb555Image::decode(&[0x00, 0x7C], 1, 1).unwrap(),
            dx: 0,
            dy: 0,
            colorkey: 0xFFFF,
        });
        let mut figures: [Option<AvatarFigure>; PEER_SLOT_COUNT] = std::array::from_fn(|_| None);
        figures[OCCUPIED] = Some(figure);
        let mut with_figure = vec![0u32; 800 * 600];
        paint_playing_slot_chrome(
            &mut Frame {
                buf: &mut with_figure,
                w: 800,
                h: 600,
            },
            &INFO,
            &MAP,
            &seats(),
            &figures,
            0,
        );
        assert!(changed_in(&painted, &with_figure, MAP[0]) > 0);
        assert_eq!(changed_in(&painted, &with_figure, MAP[7]), 0);
    }
}
