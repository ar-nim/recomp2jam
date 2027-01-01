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

use std::collections::HashMap;

use crate::avatar::{paint_placement_layer, AvatarFigure, PlacementRole, ScenePlacement};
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
/// Shadow template record (`Avatar_Info.bnd +0x30`): the builder's
/// shadow arm offsets this record by the seat's Map origin and
/// stores it as the shadow control's rect (`FUN_004e00d0`, assembly
/// `ev_f53e9fee0d0b3934c2a89b4e8b416b90dc49d7eabfeffbba52f100dc8cdeee9f`).
pub const SHADOW_TEMPLATE: usize = 3;
const RANK_TEMPLATE: usize = 9;

/// Sprite body of the eight shadow pad controls
/// (`IDC_IMAGE_SPLAY_SHADOW1..8`, `0x1B500009+seat`), staged in the
/// Playing scene figures under this archive name.
pub const AVATAR_SHADOW_SPRITE: &str = "Avatar_Shadow.oji";

/// Popup bubble templates in `Avatar_Info.bnd` (VA `0x4e11d0` copies
/// record 5, `0x4e12a0` copies records 6, 7 and 8; evidence
/// `ev_31fd6044677a8d145824f6c438b78814c762dd3ec35f7af423c1d5911907d8e1`).
const POPUP_FRAME_TEMPLATE: usize = 5;
const POPUP_LINE_TEMPLATES: [usize; 3] = [6, 7, 8];

/// The frame template is shifted `(-0x5a, 0)`; each text template is
/// shifted `(+10, +4)` by its seat's own base origin (same evidence).
const POPUP_FRAME_DX: i32 = -0x5a;
const POPUP_LINE_DX: i32 = 10;
const POPUP_LINE_DY: i32 = 4;

/// `PopUp.ojs` is the sprite the shipped control list binds to all
/// eight `IDC_IMAGE_SPLAY_POPUP*` entries; frames 0..=2 are the three
/// bubble sizes. Extracted from `Playing1.opi` slot 98.
pub const POPUP_SPRITE: &str = "PopUp.ojs";

/// Byte-length arms of the 3012/3013 caption writer
/// (`FUN_004ec700`, assembly `ev_a935fed7f0d6ca041278f511952ded08083c06066f0c2c6346ae8547dd3fbbc7`).
/// Up to 12 bytes takes line 1; 14..=24 takes line 2; 13 or 25+ takes
/// line 3. The decompiler's else-if reads inverted; the compares at
/// `0x4ed00a`/`0x4ed061`/`0x4ed06a` are authoritative.
const POPUP_LINE1_MAX_LEN: usize = 12;
const POPUP_LINE2_MIN_LEN: usize = 14;
const POPUP_LINE2_MAX_LEN: usize = 24;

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
const POPUP_FALLBACK_COLOR: u32 = pack_xrgb(0x18, 0x28, 0x48);
const POPUP_TEXT_COLOR: u32 = pack_xrgb(0xFF, 0xFF, 0xFF);

/// One per-seat chat bubble. The text is the content bytes of a
/// 3012/3013 line; the exe writes it into one of the three text-line
/// controls by byte length, then shows that line and its matching
/// `PopUp.ojs` frame.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlayingBubble {
    /// Chat content, as staged from the wire frame.
    pub text: String,
}

/// Choose the caption line the exe writes for one content length.
/// This is the writer's byte-length branch, not a presentation guess.
#[must_use]
pub fn bubble_line_for_text_len(len: usize) -> usize {
    if len <= POPUP_LINE1_MAX_LEN {
        0
    } else if (POPUP_LINE2_MIN_LEN..=POPUP_LINE2_MAX_LEN).contains(&len) {
        1
    } else {
        2
    }
}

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
/// The worn figure paints at the seat's stored Map origin
/// (`FUN_0052b9b0` blit, `+0x1e4+1`/`+0x1e8` plus anchor — no
/// centering), and the shadow pad paints the staged
/// `Avatar_Shadow.oji` art at the record-3 rect offset by that same
/// Map origin (`FUN_004e00d0`; the builder's backdrop-anchor
/// subtraction is the BACK1 `(0,0)` anchor) through the layer-3
/// half-average kernel (`FUN_00421690`: the painter sets sprite
/// layer 3, so covered span pixels average half-and-half with the
/// venue instead of copying). A missing shadow body
/// keeps the flat pad fill as the no-archive fallback.
pub fn paint_playing_slot_chrome(
    frame: &mut Frame<'_>,
    avatar_info: &[Rect],
    map_avatar: &[Rect],
    seats: &[Option<PlayingChromeSeat>; PEER_SLOT_COUNT],
    figures: &[Option<AvatarFigure>; PEER_SLOT_COUNT],
    shadow: Option<&AvatarFigure>,
    now_ms: u64,
) {
    let mut packed = 0usize;
    for (wire_seat, seat) in seats.iter().enumerate() {
        let Some(seat) = seat.as_ref() else {
            continue;
        };
        // Every painter takes its x,y from the occupied seat's
        // packed `Map_Avatar.bnd` record (`FUN_004da630` second
        // loop); the sprite's own rect is the matching
        // `Avatar_Info.bnd` record (`FUN_004e01d0`/`0350`/`0490`/
        // `00d0`/`1470`, ev_3d1499d8…, ev_27976940…).
        let Some(base) = map_avatar.get(packed).copied() else {
            continue;
        };
        let level = shifted(template(avatar_info, LEVEL_TEMPLATE), base);
        let nickname = shifted(template(avatar_info, NICKNAME_TEXT_TEMPLATE), base);
        let plate = shifted(template(avatar_info, NICKNAME_IMAGE_TEMPLATE), base);
        let shadow_rect = shifted(template(avatar_info, SHADOW_TEMPLATE), base);
        let scaled_shadow = scale_rect_to_frame(&shadow_rect, frame.w, frame.h);
        match shadow {
            Some(pad) => {
                pad.paint_shadow_average(frame, scaled_shadow.x, scaled_shadow.y, frame.w, frame.h);
            }
            None => fill_rect(frame, &scaled_shadow, SHADOW_COLOR),
        }
        if let Some(figure) = figures.get(wire_seat).and_then(Option::as_ref) {
            let scaled_slot = scale_rect_to_frame(&base, frame.w, frame.h);
            figure.paint_at_stored_origin(
                frame,
                (scaled_slot.x, scaled_slot.y),
                frame.w,
                frame.h,
                now_ms,
            );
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
            let rank_rect = shifted(template(avatar_info, RANK_TEMPLATE), base);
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

/// Paint one chat bubble per occupied seat that has a staged line.
/// The frame and caption templates are the `Avatar_Info.bnd` records
/// copied in `FUN_004e11d0`/`FUN_004e12a0`; the line choice is the
/// byte-length arm of the 3012 caption writer `FUN_004ec700`.
/// A missing sprite paints a flat frame, never an invented caption.
pub fn paint_playing_chat_bubbles(
    frame: &mut Frame<'_>,
    avatar_info: &[Rect],
    map_avatar: &[Rect],
    popup_figures: &HashMap<String, AvatarFigure>,
    seats: &[Option<PlayingChromeSeat>; PEER_SLOT_COUNT],
    bubbles: &[Option<PlayingBubble>; PEER_SLOT_COUNT],
) {
    let mut packed = 0usize;
    for (wire_seat, seat) in seats.iter().enumerate() {
        let Some(_seat) = seat.as_ref() else {
            continue;
        };
        let Some(base) = map_avatar.get(packed) else {
            continue;
        };
        let base = *base;
        packed += 1;
        let Some(bubble) = bubbles.get(wire_seat).and_then(Option::as_ref) else {
            continue;
        };
        let line = bubble_line_for_text_len(bubble.text.len());
        let mut frame_rect = shifted(template(avatar_info, POPUP_FRAME_TEMPLATE), base);
        frame_rect.x = frame_rect.x.saturating_add(POPUP_FRAME_DX);
        let scaled_frame = scale_rect_to_frame(&frame_rect, frame.w, frame.h);
        let placement = ScenePlacement {
            id: format!("IDC_IMAGE_SPLAY_POPUP{}", wire_seat + 1),
            code: 0,
            sprite: Some(POPUP_SPRITE.to_owned()),
            rect: frame_rect,
            role: PlacementRole::Clone,
        };
        if popup_figures.contains_key(POPUP_SPRITE) {
            paint_placement_layer(frame, &placement, popup_figures, line, false, None);
        } else {
            fill_rect(frame, &scaled_frame, POPUP_FALLBACK_COLOR);
        }
        let line_rect = shifted(template(avatar_info, POPUP_LINE_TEMPLATES[line]), base);
        let scaled_line = scale_rect_to_frame(
            &Rect {
                x: line_rect.x + POPUP_LINE_DX,
                y: line_rect.y + POPUP_LINE_DY,
                w: line_rect.w,
                h: line_rect.h,
            },
            frame.w,
            frame.h,
        );
        draw_text(
            frame,
            scaled_line.x,
            scaled_line.y,
            &bubble.text,
            POPUP_TEXT_COLOR,
        );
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
    map_avatar: &[Rect],
    seats: &[Option<PlayingChromeSeat>; PEER_SLOT_COUNT],
    skin: &PlaySkin,
    now_ms: u64,
) {
    let mut packed = 0usize;
    for seat in seats {
        if seat.is_none() {
            continue;
        }
        // `FUN_004e0b00`/`FUN_004e0bf0` receive the packed
        // `Map_Avatar.bnd` seat origin from `FUN_004da630`.
        let Some(base) = map_avatar.get(packed) else {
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
            None,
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
            None,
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

    /// One occupied seat takes packed Map_Avatar rect 0; a second
    /// occupied seat would take rect 1. The other-seat probe is a
    /// distant, test-owned box inside the frame and clear of every
    /// chrome rect this fixture paints.
    fn other_box(family: Rect) -> Rect {
        Rect {
            x: 10,
            y: 500,
            ..family
        }
    }

    /// The occupied seat's packed `Map_Avatar.bnd` record: the exe
    /// builder (`FUN_004da630`) passes this record's left/top to
    /// every per-seat painter, which offsets its `Avatar_Info.bnd`
    /// template by it.
    fn seat_base() -> Rect {
        MAP[0]
    }

    // Evidence: `FUN_004e0350` (file `0xe0350`) copies Avatar_Info
    // record 1 (+0x10) and offsets by the Map_Avatar origin passed
    // by `FUN_004da630`'s second loop;
    // ev_3d1499d8c4ceb95eeb89ecddf416551caf14590320d2e9cd0983ef9ece74d698,
    // ev_279769408486819b70f02ed4154f9a468c0c6e136a086f432b3b466f8ea01dc8.
    // Live chain: ScreenGame::paint_playing -> paint_playing_slot_chrome.
    #[test]
    fn nickname_chrome_inks_only_the_occupied_seat() {
        let base = seat_base();
        let family = shifted(INFO[NICKNAME_TEXT_TEMPLATE], base);
        assert_only_seat_changes(family, other_box(family));
    }

    // Evidence: `FUN_004e01d0` (file `0xe01d0`) copies Avatar_Info
    // record 0 and offsets by the Map_Avatar origin;
    // ev_3d1499d8c4ceb95eeb89ecddf416551caf14590320d2e9cd0983ef9ece74d698,
    // ev_279769408486819b70f02ed4154f9a468c0c6e136a086f432b3b466f8ea01dc8.
    // Live chain: ScreenGame::paint_playing -> paint_playing_slot_chrome.
    #[test]
    fn level_chrome_inks_only_the_occupied_seat() {
        let base = seat_base();
        let family = shifted(INFO[LEVEL_TEMPLATE], base);
        assert_only_seat_changes(family, other_box(family));
    }

    // Evidence: `FUN_004e00d0` (file `0xe00d0`) copies Avatar_Info
    // record 3 (+0x30), offsets it by the Map origin minus the
    // current sprite anchor, and sets mode 2 / layer 3 (the
    // half-average kernel `FUN_00421690`); the zeroed anchor lands
    // the fallback fill at `shifted(INFO[3], MAP[0])` = (428,355),
    // never at the old Info-base rect (207,231).
    // ev_3d1499d8c4ceb95eeb89ecddf416551caf14590320d2e9cd0983ef9ece74d698,
    // ev_279769408486819b70f02ed4154f9a468c0c6e136a086f432b3b466f8ea01dc8.
    // Live chain: ScreenGame::paint_playing -> paint_playing_slot_chrome.
    #[test]
    fn shadow_chrome_inks_only_the_occupied_seat() {
        let family = shifted(INFO[SHADOW_TEMPLATE], MAP[0]);
        assert_only_seat_changes(family, other_box(family));
    }

    // Evidence: `FUN_004e0490` (VA `0x4e0490`, file `0xe0490`) copies Avatar_Info
    // record 2 (+0x20) and offsets by the Map_Avatar origin;
    // ev_3d1499d8c4ceb95eeb89ecddf416551caf14590320d2e9cd0983ef9ece74d698,
    // ev_279769408486819b70f02ed4154f9a468c0c6e136a086f432b3b466f8ea01dc8.
    // Live chain: ScreenGame::paint_playing -> paint_playing_slot_chrome.
    #[test]
    fn nickname_plate_chrome_inks_only_the_occupied_seat() {
        let base = seat_base();
        let family = shifted(INFO[NICKNAME_IMAGE_TEMPLATE], base);
        assert_only_seat_changes(family, other_box(family));
    }

    // Evidence: `FUN_004e0490` (file `0xe0490`) places the sign
    // control at x = nickname-text control rect width + 500 and
    // y = seat * 0x28 + 0xbe (seat is the wire seat index passed by
    // `FUN_004da630`);
    // ev_3d1499d8c4ceb95eeb89ecddf416551caf14590320d2e9cd0983ef9ece74d698.
    // Live chain: ScreenGame::paint_playing -> paint_playing_slot_chrome.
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

    // Evidence: `FUN_004e1470` (file `0xe1470`) copies Avatar_Info
    // record 9 (+0x90), offsets it by the Map_Avatar origin, and
    // places the number at (left - 0x30, top + 0x1a);
    // ev_3d1499d8c4ceb95eeb89ecddf416551caf14590320d2e9cd0983ef9ece74d698,
    // ev_279769408486819b70f02ed4154f9a468c0c6e136a086f432b3b466f8ea01dc8.
    // Live chain: ScreenGame::paint_playing -> paint_playing_slot_chrome.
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

    // Evidence: `FUN_004e08b0` (file `0xe08b0`) reads Avatar_Info
    // records at +0xa0/+0xb0/+0xc0 (10, 11, 12); it has no resolved
    // caller (`FUN_004da630` never calls it), and the shipped
    // `Avatar_Info.bnd` carries ten records. OPEN: the emblem arm
    // stays unported; next evidence step is a caller trace of
    // `FUN_004e08b0` plus an Archive sheet listing past record 9.
    // ev_3d1499d8c4ceb95eeb89ecddf416551caf14590320d2e9cd0983ef9ece74d698.
    // Seam: table-bounds check over the test fixture only.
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

    /// The caption writer's three byte-length arms are constants the
    /// 3012 handler (`FUN_004ec700`, file `0xec700`) branches on:
    /// `0x4ed00a` len <= 12 → line record 6 (+0x29c), `0x4ed061`
    /// len <= 13 → line record 8 (+0x2dc), `0x4ed06a` len <= 24 →
    /// line record 7 (+0x2bc), else record 8. Evidence:
    /// ev_6ba2bbe1c90269c84d88ee7c979a1f5242539d9c311e98a1578cd70e7540ea7e,
    /// ev_3d1499d8c4ceb95eeb89ecddf416551caf14590320d2e9cd0983ef9ece74d698.
    /// Seam: pure branch table on a byte length.
    #[test]
    fn playing_chat_bubble_line_uses_the_exe_byte_length_arms() {
        assert_eq!(bubble_line_for_text_len(0), 0);
        assert_eq!(bubble_line_for_text_len(12), 0);
        assert_eq!(bubble_line_for_text_len(13), 2);
        assert_eq!(bubble_line_for_text_len(14), 1);
        assert_eq!(bubble_line_for_text_len(24), 1);
        assert_eq!(bubble_line_for_text_len(25), 2);
    }

    /// The bubble's frame and caption must move with the wire seat's
    /// own packed Map_Avatar origin (`FUN_004da630` passes it to
    /// `FUN_004e11d0`/`FUN_004e12a0`, which copy Avatar_Info records
    /// 5..8 at +0x50/+0x60/+0x70/+0x80 with the -0x5a and (+10,+4)
    /// shifts); a distant box keeps its pixels. The fallback frame is
    /// used here because the seam stages no sprite body. Evidence:
    /// ev_3d1499d8c4ceb95eeb89ecddf416551caf14590320d2e9cd0983ef9ece74d698,
    /// ev_279769408486819b70f02ed4154f9a468c0c6e136a086f432b3b466f8ea01dc8.
    /// Live chain: ScreenGame::paint_playing -> paint_playing_chat_bubbles.
    #[test]
    fn playing_chat_bubble_inks_only_the_speaking_seats_rects() {
        let no_bubbles: [Option<PlayingBubble>; PEER_SLOT_COUNT] = std::array::from_fn(|_| None);
        let mut bubbles = no_bubbles.clone();
        bubbles[OCCUPIED] = Some(PlayingBubble {
            text: "a".repeat(20),
        });
        let figures = HashMap::new();
        let mut empty = vec![0u32; 800 * 600];
        let mut painted = vec![0u32; 800 * 600];
        for (buf, rows) in [(&mut empty, &no_bubbles), (&mut painted, &bubbles)] {
            paint_playing_chat_bubbles(
                &mut Frame {
                    buf,
                    w: 800,
                    h: 600,
                },
                &INFO,
                &MAP,
                &figures,
                &seats(),
                rows,
            );
        }
        let base = MAP[0];
        let frame_box = shifted(template(&INFO, POPUP_FRAME_TEMPLATE), base);
        let line_box = shifted(template(&INFO, POPUP_LINE_TEMPLATES[1]), base);
        assert!(changed_in(&empty, &painted, frame_box) > 0);
        assert!(changed_in(&empty, &painted, line_box) > 0);
        assert_eq!(changed_in(&empty, &painted, rect(600, 500, 40, 40)), 0);
    }

    // Evidence: `FUN_004da630` first loop (file `0xda630`) stores the
    // packed Map_Avatar rect left/top at avatar object +0x1e4/+0x1e8;
    // ev_279769408486819b70f02ed4154f9a468c0c6e136a086f432b3b466f8ea01dc8.
    // Live chain: ScreenGame::paint_playing -> paint_playing_slot_chrome
    // -> AvatarFigure::paint_at_stored_origin.
    #[test]
    fn avatar_chrome_uses_the_occupied_seats_map_rect() {
        let (_empty, painted) = frames(&seats());
        let mut figure = AvatarFigure::default();
        figure.push_layer(crate::avatar::FigureLayer {
            image: o2jam_render::Rgb555Image::decode(&[0x00, 0x7C], 1, 1).unwrap(),
            dx: 0,
            dy: 0,
            colorkey: 0xFFFF,
            covered: Vec::new(),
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
            None,
            0,
        );
        assert!(changed_in(&painted, &with_figure, MAP[0]) > 0);
        assert_eq!(changed_in(&painted, &with_figure, MAP[7]), 0);
    }

    /// One-pixel figure at anchor `(10,20)`: the exe blits at the
    /// stored Map origin plus the paint's `+1` x plus the anchor
    /// (`FUN_0052b9b0` calls `FUN_0041df80(0, +0x1e4+1, +0x1e8, 0)`,
    /// which adds the frame anchor shorts), landing at `(318,181)` —
    /// never at the seat-centered pixel `(466,330)`. Evidence:
    /// ev_279769408486819b70f02ed4154f9a468c0c6e136a086f432b3b466f8ea01dc8.
    /// Live chain: ScreenGame::paint_playing -> paint_playing_slot_chrome
    /// -> AvatarFigure::paint_at_stored_origin.
    #[test]
    fn avatar_paints_at_stored_origin_plus_one_plus_anchor() {
        let (_empty, painted) = frames(&seats());
        let mut figure = AvatarFigure::default();
        figure.push_layer(crate::avatar::FigureLayer {
            image: o2jam_render::Rgb555Image::decode(&[0x00, 0x7C], 1, 1).unwrap(),
            dx: 10,
            dy: 20,
            colorkey: 0xFFFF,
            covered: Vec::new(),
        });
        let mut figures: [Option<AvatarFigure>; PEER_SLOT_COUNT] = std::array::from_fn(|_| None);
        figures[OCCUPIED] = Some(figure);
        let mut with_figure = painted.clone();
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
            None,
            0,
        );
        assert_eq!(with_figure[181 * 800 + 318], pack_xrgb(255, 0, 0));
        assert_ne!(with_figure[330 * 800 + 466], pack_xrgb(255, 0, 0));
        assert_eq!(with_figure[330 * 800 + 466], painted[330 * 800 + 466]);
    }

    /// The staged shadow art paints at record 3 plus the packed
    /// seat's Map origin (`FUN_004e00d0` arm), occupied seat only:
    /// packed seat 0 lands at `(428,355)`; the old Info-base rect
    /// `(207,231)` and the next packed rect `(571,355)` keep the
    /// no-shadow frame. The pad fixture mirrors the shipped body
    /// after staging (zero words aliased to `0x7d5f`, first pixel
    /// outside every span): the layer-3 kernel (`FUN_00421690`)
    /// halves the venue under covered pixels and leaves the
    /// uncovered pixel alone. Evidence: `FUN_004e00d0` sets mode 2 /
    /// layer 3 (`FUN_00430130(3)`) and offsets Avatar_Info record 3
    /// by the Map origin; `FUN_00421690` writes
    /// `((src & mask) >> 1) + ((dst & mask) >> 1)` per word, mask
    /// `0x7bde` when `FUN_00415cc0() == 0xf` else `0xf7de`
    /// (ev_3d1499d8c4ceb95eeb89ecddf416551caf14590320d2e9cd0983ef9ece74d698,
    /// ev_279769408486819b70f02ed4154f9a468c0c6e136a086f432b3b466f8ea01dc8).
    /// Mutation: an opaque colour-key blit leaves the venue whole at
    /// (429,355) and reds the halved assert; averaging the alias word
    /// would ink magenta there. Live chain: ScreenGame::paint_playing
    /// -> paint_playing_slot_chrome -> AvatarFigure::paint_shadow_average.
    #[test]
    fn shadow_art_paints_at_map_plus_template_for_the_occupied_seat() {
        let (_empty, painted) = frames(&seats());
        let mut pad = AvatarFigure::default();
        pad.push_layer(crate::avatar::FigureLayer {
            image: o2jam_render::Rgb555Image {
                w: 3,
                h: 1,
                words: vec![0x7D5F, 0x7D5F, 0x7D5F],
            },
            dx: 0,
            dy: 0,
            colorkey: 0x7D5F,
            covered: vec![false, true, true],
        });
        let no_figures: [Option<AvatarFigure>; PEER_SLOT_COUNT] = std::array::from_fn(|_| None);
        let mut with_pad = painted.clone();
        // Known venue under the pad probes (the scene frame's own
        // ink there is incidental; the kernel math is the pin).
        let venue = pack_xrgb(100, 150, 200);
        for probe_x in 428..=430 {
            with_pad[355 * 800 + probe_x] = venue;
        }
        paint_playing_slot_chrome(
            &mut Frame {
                buf: &mut with_pad,
                w: 800,
                h: 600,
            },
            &INFO,
            &MAP,
            &seats(),
            &no_figures,
            Some(&pad),
            0,
        );
        assert_eq!(with_pad[355 * 800 + 428], venue, "uncovered pad pixel");
        assert_eq!(
            with_pad[355 * 800 + 429],
            pack_xrgb(49, 73, 99),
            "covered pixel halves the venue"
        );
        assert_eq!(
            with_pad[355 * 800 + 430],
            pack_xrgb(49, 73, 99),
            "covered pixel halves the venue"
        );
        assert_eq!(with_pad[231 * 800 + 207], painted[231 * 800 + 207]);
        assert_eq!(with_pad[355 * 800 + 571], painted[355 * 800 + 571]);
    }
}
