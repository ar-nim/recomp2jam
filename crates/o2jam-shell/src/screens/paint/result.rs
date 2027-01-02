//! Result-screen paint generation: verdict and grade frames,
//! pinned GDI readouts, rank rows, staged OPI pane, portrait chips,
//! and the staged scene painters behind `FUN_004c2390`.
//!
//! Kept behind re-exports in `super::paint`, so callers and the
//! existing scenario guards stay unchanged (#139 paint split).

use super::*;
/// Battle verdict art mounted by the result builder `FUN_004c2390`
/// (file `0xc2390`): `StateResult_Top.ojs` plus
/// `StateResult_Bottom.ojs` plus `Result_WinLose.ojs` (file `0x24a35c`).
/// The result scene paints the `Result_WinLose.ojs` banner only
/// (frame from [`winlose_frame`], `FUN_004c3120`); the play-scene
/// `Winner_image.ojs` banner is a separate art — never re-read in
/// the result region (no rank or role visibility toggle exists on
/// its controls) and its entry rides unloaded in `STATE_PLAYING`
/// (decl `0xE6`, see [`WINNER_IMAGE_SPRITE`]). Winner is rank 1 by
/// team score only (`RoomTeams::winner`); team totals stay
/// server-side (per-member 4014/4016). The grade plate runs on the
/// pinned threshold table ([`grade_frame`]).
pub const RESULT_TOP_SPRITE: &str = "StateResult_Top.ojs";
/// Bottom half mounted by `FUN_004c2390` (file `0xc2390`).
pub const RESULT_BOTTOM_SPRITE: &str = "StateResult_Bottom.ojs";
/// Win/lose verdict mounted by `FUN_004c2390` (file `0xc2390`).
pub const RESULT_WINLOSE_SPRITE: &str = "Result_WinLose.ojs";
/// Winner banner from `STATE_PLAYING` (file `0x24b014`): control
/// `IDC_IMAGE_SPLAY_WINNER` (entry 230, code `0x1B500012`). The
/// decl (`0xE6`) loads entries 0–229 only, so the entry rides
/// unloaded and the sprite never stages in the Playing scene; its
/// `State_Playing_network.bnd` rect 18 (`(265,472)-(389,482)`) is
/// the exit-path variant's placement. Frames anchor `(264,454)`
/// 80×13 (both images; `Challenger_image.ojs` mirrors at
/// `(455,454)`). Kept as the documented-unstaged name — the
/// shell paints it nowhere (a never-staged name is pinned so a
/// future network-variant staging cannot collide silently).
pub const WINNER_IMAGE_SPRITE: &str = "Winner_image.ojs";
/// Event-ticket URL string in the 7.55 exe: file `0x24a2d0`, VA
/// `0x64a2d0` (`ev_5c1c7b322fe96ea565a2d68cf06cee0e7fc23660be9e080fe3494856d2a8f4dc`).
/// The Result enter painter `FUN_004c1b90` gates the web arm
/// (`ev_3bd9ba0997e292073a218baa203e613f5977a6ea27abc5d06aadb094dc46db1a`).
/// This is a static string pin, not a claim that the GET fires in the
/// qualified solo boots: those requested only `hot_time.php`.
#[cfg(test)]
pub const RESULT_TICKET_URL_FILE_OFFSET: u32 = 0x24a2d0;
/// Load-image VA of [`RESULT_TICKET_URL_FILE_OFFSET`] (VA = file + image base).
#[cfg(test)]
pub const RESULT_TICKET_URL_VIRTUAL_ADDRESS: u32 = 0x64a2d0;
/// The retired pin at `0x24a338` names `PointNum.ojs` art, not the URL.
/// Kept only so guards can reject a regression to that string district.
#[cfg(test)]
pub const RESULT_POINT_NUM_ART_FILE_OFFSET: u32 = 0x24a338;

/// Grade plate bound by `STATE_RESULT` rect 7
/// (`IDC_IMAGE_SRESULT_RANKINGFIELD`, `Result_Imgs_Rank.ojs`): eight
/// frames, all anchored (395,531) — 35×41 ×2, 39×41 ×4, 38×41, 79×41
/// (dossier `ev_c61d99f8…`). Frame *n* paints image *n−1*, so grade
/// 1..=8 shows images 0..=7.
pub const RESULT_RANK_SPRITE: &str = "Result_Imgs_Rank.ojs";

/// Life-readout digit font mounted by `FUN_004c2390` at `this+0x10d10`
/// from the Playing archive (`Playing1.opi`): the life-readout
/// painter (VA `0x4c44c0`, file `0xc44c0`) loads this body for every
/// frame-select/draw pair (files `0xc45a6`/`0xc45ce`/`0xc45e7`/`0xc460c`,
/// dossier `ev_48c71a81…`). Ten layers in digit order 0–9, all 18 px
/// tall anchored (0,0) (`ev_a03451ed…`).
pub const RESULT_LIFE_FONT_SPRITE: &str = "PointNum.ojs";
/// Bottom-counter digit font mounted at `this+0x10d0c` from the
/// Interface archive (`Interface1.opi`): the bottom-counter painter
/// (VA `0x4c4630`, file `0xc4630`) loads this body at files
/// `0xc4716`/`0xc473e`/`0xc4757`/`0xc477c` (dossier `ev_63391623…`) —
/// its sole use site image-wide (`ev_8f5c69ce…`). Ten layers in digit
/// order 0–9, 13–14 px tall anchored (0,0).
pub const RESULT_BOTTOM_FONT_SPRITE: &str = "Result_NumFont_Blue.ojs";

/// Cell geometry of the two exe digit-sprite fields (both painters
/// build eight cells as `last − 0xa8 ..= last` in 0x18 (24 px) steps
/// and kern digit 1 by +5: `ev_d4362eae…`).
pub(crate) const RESULT_LIFE_Y: i32 = 77;
pub(crate) const RESULT_LIFE_LAST_X: i32 = 460;
pub(crate) const RESULT_BOTTOM_Y: i32 = 536;
pub(crate) const RESULT_BOTTOM_LAST_X: i32 = 176;
pub(crate) const RESULT_DIGIT_PITCH: i32 = 24;
pub(crate) const RESULT_DIGIT_CELLS: usize = 8;

/// Music-name box interior on the native canvas: the
/// `Result_EachResult.ojs` body (`STATE_RESULT` rect 4
/// `IDC_IMAGE_SRESULT_RESULTTAP`, 800×350 anchored (0,250)) bakes its
/// own pane into this inner box (body-local interior (70,54)–
/// (733,268) plus the (0,250) anchor; the baked frame borders at
/// x 68–69/734–735 and y 52–53/269–270 stay art). The exe's Result
/// fill selects staged body `0x17100001` at `0x4c3171` (`FUN_004c3120`,
/// ev_d77d080ca7714b76c8cc2dc09847e86f628048e5e81e3fcfbe3d25f74d637488);
/// `0x17500004` is referenced only by `FUN_004c2bc0` at `0x4c2c8a`
/// (ev_ef6fa29731fc16fdbef1a62bcfea66ca4a6489518550c687c585bda2de14c21e),
/// not by the fill. No chart cover enters this path (#294 T4). The rect
/// names baked art geometry only.
pub const RESULT_MUSIC_BOX: Rect = Rect {
    x: 70,
    y: 304,
    w: 664,
    h: 215,
};

/// Sprites whose frames the result painter selects one of (the
/// verdict banner plus the grade plate): kept out of the whole-stack
/// backdrop pass so unused frames never bleed through, then painted
/// at the exe-selected frame only.
pub(crate) const RESULT_FRAME_BODIES: [&str; 2] = [RESULT_WINLOSE_SPRITE, RESULT_RANK_SPRITE];

/// Sprites the result builder `FUN_004c2390` (file `0xc2390`) mounts,
/// in load order: top, bottom, then the win/lose verdict.
#[must_use]
pub fn result_loader_sprites() -> [&'static str; 3] {
    [
        RESULT_TOP_SPRITE,
        RESULT_BOTTOM_SPRITE,
        RESULT_WINLOSE_SPRITE,
    ]
}

/// Shell team-standing mirror by server-side total (`RoomTeams`
/// mirrors the 4014/4016 accumulation). This is NOT the Result
/// banner source: the exe verdict fill reads the local member's 4018
/// result byte (state `+0x21d2` = record `+0x2166`, written by
/// `FUN_005411a0` at `0x54126a`-`0x541279`,
/// `ev_10a268ee744be856f4b1dc3896dce1de2c6d259ddffc4b7984e6e3fd5bc8f9ce`)
/// and has no client-side score sort; grades play no part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleVerdict {
    /// Local team holds rank 1 (exe win-flag 1 → frame 1 → image 0).
    Win,
    /// Local team holds rank 2 (exe win-flag 2 → frame 2 → image 1,
    /// the LOSE! banner of the reference battle photo).
    Lose,
    /// Local team ranks third or worse (exe win-flag anything else
    /// → frame 3 → image 2).
    Other,
}

/// Distinct seated teams in seat order (each `TEAMx` button index once).
#[must_use]
pub(crate) fn seated_battle_teams(teams: &RoomTeams) -> Vec<u8> {
    let mut seen = Vec::new();
    for seat in 0..teams.seats() {
        if let Some(team) = teams.team_of(seat) {
            if !seen.contains(&team) {
                seen.push(team);
            }
        }
    }
    seen
}

/// Zero-based standing of `team` among the seated teams: highest
/// combined total first, ties toward the lower team id (the
/// `RoomTeams::winner` first-seat-wins order). `None` while `team`
/// holds no seat.
#[must_use]
pub(crate) fn battle_team_rank(teams: &RoomTeams, team: u8) -> Option<usize> {
    let mut standings: Vec<(u64, u8)> = seated_battle_teams(teams)
        .into_iter()
        .map(|candidate| (teams.team_total(candidate), candidate))
        .collect();
    standings.sort_by(|left, right| right.0.cmp(&left.0).then(left.1.cmp(&right.1)));
    standings.iter().position(|(_, seated)| *seated == team)
}

/// Standing verdict for the local team: rank 1 wins, rank 2 loses,
/// rank 3+ falls to the generic other arm. `None` while the local
/// team is unknown or unseated (empty room, solo with no seat claimed).
#[must_use]
pub fn battle_verdict(teams: &RoomTeams, self_team: Option<u8>) -> Option<BattleVerdict> {
    match battle_team_rank(teams, self_team?)? {
        0 => Some(BattleVerdict::Win),
        1 => Some(BattleVerdict::Lose),
        _ => Some(BattleVerdict::Other),
    }
}

/// Result verdict state the banner painter maps to a WinLose frame
/// (`FUN_004c3120`): solo plays take the solo banner, battles the
/// win-flag frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultVerdict {
    /// Solo play (the exe's player-count branch): frame 4, the solo
    /// banner image.
    Solo,
    /// Battle frame from the local member's 4018 result byte (`None`
    /// only when the exe mode/role table sets no frame at all).
    Battle(Option<BattleVerdict>),
    /// Live-mode spectator (role word `0x77ee86` reads 3): the exe
    /// verdict fill sets frame 0 and draws it (`FUN_004c3120`, Live
    /// arm; REA `ev_7cc11cab…`).
    Observer,
}

/// Battle frame for one win-flag byte (verdict fill `FUN_004c3120`,
/// file `0xc3120`, fresh batch
/// `ev_226fbcfd011c018bdd816da1bc7f33f97cbcd2876be66469920c933060cdea9e`;
/// four `+0x21d2` loads at `0x4c31c7`/`0x4c3209`/`0x4c32fd`/`0x4c3340`,
/// `ev_98165f9a6d91ad5df674fafbef9b8d85c8b45584c40a72bffb835189f6b0a00a`):
/// the local member byte at state `+0x21d2` (record `+0x2166`, written by
/// the 4018 row reader `FUN_005411a0` at `0x54126a`-`0x541279`,
/// `ev_10a268ee744be856f4b1dc3896dce1de2c6d259ddffc4b7984e6e3fd5bc8f9ce`)
/// reads 1 -> frame 1, 2 -> frame 2, anything else -> frame 3.
#[must_use]
pub(crate) fn battle_frame_for_winflag(flag: u8) -> u8 {
    match flag {
        1 => 1,
        2 => 2,
        _ => 3,
    }
}

/// The exe verdict-fill frame table (`FUN_004c3120`, VA `0x4c3120` /
/// file `0xc3120`, fresh batch
/// `ev_226fbcfd011c018bdd816da1bc7f33f97cbcd2876be66469920c933060cdea9e`;
/// exe sha256 `83a04541…72c823b`): mode byte `0x7789e6` zero takes
/// the solo frame 4 while the player count `0x778a50` reads below 2,
/// else the win-flag frames; mode byte 1 with role word `0x77ee86`
/// 1 or 2 takes the win-flag frames, role 3 takes frame 0, and any
/// other mode or role sets no frame. The win-flag byte at state
/// `+0x21d2` (= record `+0x2166`, written by `FUN_005411a0`) maps
/// 1 -> 1, 2 -> 2, anything else -> 3 ([`battle_frame_for_winflag`]).
#[must_use]
pub(crate) fn winlose_frame_for(mode: u8, role: u8, players: u32, winflag: u8) -> Option<u8> {
    match mode {
        0 if players < 2 => Some(4),
        0 => Some(battle_frame_for_winflag(winflag)),
        1 => match role {
            1 | 2 => Some(battle_frame_for_winflag(winflag)),
            3 => Some(0),
            _ => None,
        },
        _ => None,
    }
}

/// WinLose frame for one verdict (`FUN_004c3120`, fresh batch
/// `ev_226fbcfd011c018bdd816da1bc7f33f97cbcd2876be66469920c933060cdea9e`):
/// solo draws frame 4; a battle win-flag byte of 1 draws frame 1, 2
/// draws frame 2, anything else frame 3; the observer arm draws frame
/// 0. [`crate::screens::game::ScreenGame::result_verdict`] resolves
/// the verdict from the local member's 4018 result byte. Frame 4
/// clamps to the fourth image at draw time like the exe setter.
#[must_use]
pub fn winlose_frame(verdict: ResultVerdict) -> Option<u8> {
    match verdict {
        ResultVerdict::Solo => Some(4),
        ResultVerdict::Battle(Some(standing)) => Some(battle_frame_for_winflag(match standing {
            BattleVerdict::Win => 1,
            BattleVerdict::Lose => 2,
            BattleVerdict::Other => 3,
        })),
        ResultVerdict::Battle(None) => None,
        ResultVerdict::Observer => Some(0),
    }
}

/// Grade plate frame chooser (`FUN_004c4dd0`), re-exported from
/// `o2jam-game` where the pinned rule lives next to the ratio and
/// promotion arms it consumes.
pub use o2jam_game::grade_frame;

/// Grade LETTERS stay OPEN: the exe grade strings (`ALL COMBO`,
/// `COOL 95%`, …) carry zero `.text` references (full-image LE32
/// scan, `docs/dialog-strings.md`) — result grades are `.ojs`-driven
/// (the plate frames above), so no letter mapping is painted and
/// the select-music GRADE cell stays blank. Named next step: a
/// live rig capture of the grade plate at controlled score bands
/// (or a code consumer for the strings) before any letter is
/// invented.
///
/// Live grade plate for one finished play (`FUN_004c4dd0`, computed at
/// Result paint): the frame comes from the live [`o2jam_game::Score`]
/// over the pinned reference word ([`o2jam_game::Score::grade_frame`]).
/// `None` paints no plate — no chart word, or the ratio sits under
/// the lowest threshold. The staged frame paints at (395,531)
/// through [`paint_result_scene`].
#[must_use]
pub fn result_grade_frame(score: &o2jam_game::Score, note_count: u16) -> Option<u8> {
    score.grade_frame(note_count)
}

/// White ink of the pinned result fields (the exe text helper runs
/// at color `0xffffff`, Arial).
pub(crate) fn result_number_ink() -> u32 {
    pack_xrgb(0xFF, 0xFF, 0xFF)
}

/// True while `frame` is the exe's native canvas: the pinned result
/// anchors live on the 800×600 surface the exe ran on, and the
/// fixed-size glyph text must not scatter over smaller frames (the
/// window and shot pipeline compose at native and scale once at
/// present time).
#[must_use]
pub(crate) fn frame_is_native(frame: &Frame<'_>) -> bool {
    frame.w == usize::try_from(NATIVE_WIDTH).unwrap_or(0)
        && frame.h == usize::try_from(NATIVE_HEIGHT).unwrap_or(0)
}

/// Played points narrowed to the low 32-bit word of the exe's score
/// field (`%8d` reads the 32-bit `DAT_0077ee60` word; the exe's
/// 32-bit arithmetic wraps, `FUN_00540a50` VA `0x540a50` /
/// ev_a687d4d042ebb83a40fb23b1e1fb8f066f35881020b84af130e12b804db77f8f,
/// row add `0x4c3ca9` ev_8ec14800b6f2167f9ff99a25f6e89ebf77f1dbfb21784e85c8a56053ba502710).
#[must_use]
pub(crate) fn result_score_field(score: &o2jam_game::Score) -> u32 {
    u32::try_from(score.points & u64::from(u32::MAX)).unwrap_or(0)
}

/// Paint the pinned result numbers from the live `Score`
/// (docs/cresult-anchors.md, top-panel painter `FUN_004c38a0`, file
/// `0xc38a0`): COOL/GOOD/BAD/MISS at y=125, MAX/JAM COMBO at y=130,
/// total score at (605,533) — white GDI text under the baked
/// `StateResult_Top` headers, never digit sprites. Each field draws its
/// decimal from the anchor's left edge: every text call in the top
/// painter, the row painter (`FUN_004c3b40`, file `0xc3b40`), and the
/// width wrapper (`FUN_004c43d0`) passes identical trailing text-helper
/// args `(0, 3, 4)`, and the body of `FUN_0042c730` is not dumped, so
/// left-vs-right anchoring stays OPEN (dossier note 5) and the verified
/// passed x is kept as the left edge. JAM COMBO reads the jam level
/// chain (the wire's u16 `jam` field; mapping OPEN 3); non-native
/// frames paint nothing.
pub(crate) fn paint_result_numbers(frame: &mut Frame<'_>, score: &o2jam_game::Score) {
    if !frame_is_native(frame) {
        return;
    }
    let ink = result_number_ink();
    draw_number(frame, RESULT_COOL_X, RESULT_COUNT_Y, score.counts[0], ink);
    draw_number(frame, RESULT_GOOD_X, RESULT_COUNT_Y, score.counts[1], ink);
    draw_number(frame, RESULT_BAD_X, RESULT_COUNT_Y, score.counts[2], ink);
    draw_number(frame, RESULT_MISS_X, RESULT_COUNT_Y, score.counts[3], ink);
    draw_number(
        frame,
        RESULT_MAX_COMBO_X,
        RESULT_COMBO_Y,
        score.max_combo,
        ink,
    );
    draw_number(
        frame,
        RESULT_JAM_COMBO_X,
        RESULT_COMBO_Y,
        score.jam.level(),
        ink,
    );
    draw_number(
        frame,
        RESULT_SCORE_X,
        RESULT_SCORE_Y,
        result_score_field(score),
        ink,
    );
}

/// Pinned result number anchors (docs/cresult-anchors.md, top-panel
/// painter `FUN_004c38a0`): the judgement counts share row y=125,
/// the combo fields sit at y=130, and the total score reads `%8d`
/// at (605,533).
pub(crate) const RESULT_COOL_X: i32 = 151;
/// GOOD column x.
pub(crate) const RESULT_GOOD_X: i32 = 240;
/// BAD column x.
pub(crate) const RESULT_BAD_X: i32 = 337;
/// MISS column x.
pub(crate) const RESULT_MISS_X: i32 = 426;
/// Judgement-count row y.
pub(crate) const RESULT_COUNT_Y: i32 = 125;
/// MAX COMBO column x.
pub(crate) const RESULT_MAX_COMBO_X: i32 = 505;
/// JAM COMBO column x.
pub(crate) const RESULT_JAM_COMBO_X: i32 = 596;
/// Combo row y.
pub(crate) const RESULT_COMBO_Y: i32 = 130;
/// Total score column x.
pub(crate) const RESULT_SCORE_X: i32 = 605;
/// Total score row y.
pub(crate) const RESULT_SCORE_Y: i32 = 533;
/// `State_Result.bnd` (7 rects, parsed from 7.55 `Interface1.opi`;
/// rect # + corners, paired by code ordinal `(code & 0xFFF) - 1`):
///
/// | # | corners | control |
/// |---|---|---|
/// | 1 | (0,0)-(800,600) | `IDC_BACK_SRESULT_1` `State_Result.ojs` |
/// | 2 | (29,316)-(58,406) | `IDC_IMAGE_SRESULT_RANKTAPFIELD` |
/// | 3 | (29,406)-(58,496) | `IDC_IMAGE_SRESULT_RESULTTAPFIELD` |
/// | 4 | (0,0)-(800,600) | `IDC_IMAGE_SRESULT_RESULTTAP` `Result_EachResult.ojs` |
/// | 5 | (711,569)-(794,593) | `IDC_BUTTON_SRESULT_BACK` |
/// | 6 | (625,570)-(708,592) | `IDC_BUTTON_SRESULT_RETRY` |
/// | 7 | (395,531)-(474,572) | `IDC_IMAGE_SRESULT_RANKINGFIELD` `Result_Imgs_Rank.ojs` |
///
/// Negative evidence: no rect covers any numeric readout — the
/// counts/combos/score rows below are exe-written GDI text (top
/// painter `FUN_004c38a0`, file `0xc38a0`: GDI word fields through
/// the `%5d`/`%4d`/`%3d` width wrapper plus the `%8d` total, and
/// the two 8-cell sprite fields through the 24 px-pitch digit
/// painters with the digit-`1` +5 kern), all re-verified with the
/// `rea` static pass (digit-writer calls with the constants
/// above). So the `RESULT_*` anchors stay exe-pinned, never
/// bnd-sourced; only the buttons and the grade plate have rects.
/// Pinned RETRY button rect (`docs/cresult-anchors.md` rect 6,
/// `IDC_BUTTON_SRESULT_RETRY`, (625,570)-(708,592)): the click
/// fallback while staged art binds no such control.
pub(crate) const RESULT_RETRY_RECT: Rect = Rect {
    x: 625,
    y: 570,
    w: 83,
    h: 22,
};
/// Pinned BACK button rect (rect 5, `IDC_BUTTON_SRESULT_BACK`,
/// (711,569)-(794,593)): same fallback role.
pub(crate) const RESULT_BACK_RECT: Rect = Rect {
    x: 711,
    y: 569,
    w: 83,
    h: 24,
};
/// Staged control id behind [`RESULT_RETRY_RECT`].
pub(crate) const RESULT_RETRY_ID: &str = "IDC_BUTTON_SRESULT_RETRY";
/// Staged control id behind [`RESULT_BACK_RECT`].
pub(crate) const RESULT_BACK_ID: &str = "IDC_BUTTON_SRESULT_BACK";
/// Staged control code behind [`RESULT_RETRY_RECT`] (`0x17202006`:
/// low word `0x006` pairs with `State_Result.bnd` rect 6 by the
/// code-ordinal rule, like the room BACK pairing). Test-pinned:
/// stages the result sweep driver with the real staged codes.
#[cfg(test)]
pub(crate) const RESULT_RETRY_CODE: u32 = 0x1720_2006;
/// Staged control code behind [`RESULT_BACK_RECT`] (`0x17200005`:
/// low word `0x005` pairs with `State_Result.bnd` rect 5).
/// Test-pinned like [`RESULT_RETRY_CODE`].
#[cfg(test)]
pub(crate) const RESULT_BACK_CODE: u32 = 0x1720_0005;

/// Rank number column x (`%d` at x=91, drawn only with 2+ players).
pub(crate) const RESULT_RANK_X: i32 = 91;
/// Nickname column x (at 318+22·row, truncates over 100 chars).
pub(crate) const RESULT_ROW_NAME_X: i32 = 128;
/// Judgements column x (`%5d /%5d /%3d /%3d` at 317+22·row).
pub(crate) const RESULT_ROW_JUDGE_X: i32 = 230;
/// Combo-pair column x (`%4d /%4d`: MAX then JAM COMBO).
pub(crate) const RESULT_ROW_COMBO_X: i32 = 416;
/// Row score column x (`%8d`).
pub(crate) const RESULT_ROW_SCORE_X: i32 = 530;
/// Bonus column x (`+ %d`).
pub(crate) const RESULT_ROW_BONUS_X: i32 = 626;
/// Speed column x (`X 0.5`…`X R`).
pub(crate) const RESULT_ROW_SPEED_X: i32 = 685;
/// Row text y for every column but the nickname (317+22·row: only
/// the judgement and nickname heights are pinned, so the other
/// columns share the judgement line).
pub(crate) const RESULT_ROW_TEXT_Y: i32 = 317;
/// Nickname text y (318+22·row).
pub(crate) const RESULT_ROW_NAME_Y: i32 = 318;
/// Row pitch (row base y = 320+22·row).
pub(crate) const RESULT_ROW_PITCH: i32 = 22;
/// Seats on the member table: rows never exceed eight.
pub(crate) const RESULT_RANK_ROWS_MAX: usize = 8;
/// Nickname display threshold in pixels: `FUN_004c3b40` measures the
/// name with `FUN_0048c970` and trims while the width is greater than
/// `0x64` (`100`) pixels (CMP/JLE sites `0x4c3cc7` and `0x4c3e5c`;
/// `ev_b208ee25b5a92d1ed0342f64c1bf58c45a62776b243fb93875b4fb773046061f`,
/// `ev_8ec14800b6f2167f9ff99a25f6e89ebf77f1dbfb21784e85c8a56053ba502710`,
/// `ev_0cefec5dc88a42d956cdadd52635afceda1aab60e0ff8e26904432cc959c3942b`).
pub(crate) const RESULT_ROW_NAME_MAX_PX: usize = 100;

/// One result rank-table row from live data (row painter
/// `FUN_004c3b40`, file `0xc3b40`): every column is `Option` — rows
/// without data stay unpainted with documented reasons, never
/// invented values. Rank bytes come only from `FUN_004c49a0`'s
/// team-rank pass (`+0x10d2c`); names ride the joined room (`YOU` is
/// local-only, the wire sends no self nickname); judgements/combos/
/// score/reward/speed ride the admitted 4018 member record, falling
/// back to the local `Score`/`LongNoteBonus` only where no record
/// names that seat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultRankRow {
    /// Rank number (`%d` at x=91, 2+ players only) from the exe
    /// team-rank column `+0x10d2c`.
    pub rank: Option<u8>,
    /// Nickname at x=128 (trimmed while its 8x16 cell width exceeds 100 px).
    pub name: Option<String>,
    /// COOL/GOOD/BAD/MISS at x=230 (record `+0x2142/44/46/48`).
    pub judgements: Option<[u32; 4]>,
    /// MAX then JAM combo at x=416 (record `+0x215c`/`+0x214c`).
    pub combos: Option<(u32, u32)>,
    /// Score at x=530 (record `+0x2160`).
    pub score: Option<u32>,
    /// Reward at x=626 (record `+0x2164`; local hold bonus fallback).
    pub bonus: Option<u64>,
    /// Scroll speed at x=685 (record `+0x2168`, else room code).
    pub speed: Option<u8>,
    /// Member record `+0x31` — the first 4043 `MemberInfo` seat byte:
    /// a 1-based index into the eight constant portrait slots
    /// (`FUN_004c3b40`), doubling as the `FUN_004c49a0` battle-team
    /// bucket (`0` skips the row). `None` where no member record
    /// feeds the row (the local record's `+0x31` writer stays
    /// unpinned — OPEN).
    pub seat_byte: Option<u8>,
}

/// Nickname as shown: trimmed from the end while its rendered width
/// with the exe's 8x16 result cell exceeds 100 px, matching the
/// `FUN_004c3b40` loop over `FUN_0048c970` (`ev_b208ee25b5a92d1ed0342f64c1bf58c45a62776b243fb93875b4fb773046061f`,
/// `ev_8ec14800b6f2167f9ff99a25f6e89ebf77f1dbfb21784e85c8a56053ba502710`,
/// `ev_0cefec5dc88a42d956cdadd52635afceda1aab60e0ff8e26904432cc959c3942b`).
#[must_use]
pub(crate) fn truncate_result_name(name: &str) -> String {
    let mut chars: Vec<char> = name.chars().collect();
    let mut shown = name.to_owned();
    while !shown.is_empty() && o2jam_render::big_text_width(&shown) > RESULT_ROW_NAME_MAX_PX {
        chars.pop();
        shown = chars.iter().collect();
    }
    shown
}

/// Combined judgement text (`%5d /%5d /%3d /%3d`).
#[must_use]
pub(crate) fn result_judgements_text(counts: [u32; 4]) -> String {
    format!(
        "{:>5} /{:>5} /{:>3} /{:>3}",
        counts[0], counts[1], counts[2], counts[3]
    )
}

/// Combined combo text (`%4d /%4d`: MAX then JAM).
#[must_use]
pub(crate) fn result_combos_text(combos: (u32, u32)) -> String {
    format!("{:>4} /{:>4}", combos.0, combos.1)
}

/// Row score text (`%8d`).
#[must_use]
pub(crate) fn result_score_text(score: u32) -> String {
    format!("{score:>8}")
}

/// Row bonus text (`+ %d`).
#[must_use]
pub(crate) fn result_bonus_text(bonus: u64) -> String {
    format!("+ {bonus}")
}

/// Result row speed text from the exe's fixed table (`FUN_004c3b40`,
/// file `0xc3b40`): record byte `+0x2168` maps to `"X 0.5"`, `"X 1"`,
/// `"X 1.5"`, `"X 2"`, `"X 2.5"`, `"X 3"`, `"X 3.5"`, `"X 4"`,
/// `"X 4.5"`, `"X 5"`, `"X 6"`, `"X R"` — with a space after `X` —
/// and an unknown byte leaves the zeroed buffer empty.
/// Evidence: `ev_3c35f13ffeb81f7f872196d3fd81a146a05c861c12f98bae3d985f28bf5eb9c3`,
/// string `"X 0.5"` at `0x64a4a4` (`ev_53ebb26c26ad6daa5d31046ac86d9e922bb0f4314c5f8d4558c4c6845e9d423a`).
#[must_use]
pub(crate) fn result_speed_label(speed: u8) -> String {
    match speed {
        0 => "X 0.5",
        1 => "X 1",
        2 => "X 1.5",
        3 => "X 2",
        4 => "X 2.5",
        5 => "X 3",
        6 => "X 3.5",
        7 => "X 4",
        8 => "X 4.5",
        9 => "X 5",
        10 => "X 6",
        11 => "X R",
        _ => "",
    }
    .to_owned()
}

/// Text-line y of display row `row` (`None` on overflow).
#[must_use]
pub(crate) fn result_rank_text_y(row: usize) -> Option<i32> {
    let step = i32::try_from(row).ok()?;
    let offset = step.checked_mul(RESULT_ROW_PITCH)?;
    RESULT_ROW_TEXT_Y.checked_add(offset)
}

/// Nickname-line y of display row `row` (`None` on overflow).
#[must_use]
pub(crate) fn result_rank_name_y(row: usize) -> Option<i32> {
    let step = i32::try_from(row).ok()?;
    let offset = step.checked_mul(RESULT_ROW_PITCH)?;
    RESULT_ROW_NAME_Y.checked_add(offset)
}

/// Paint one rank row: each `Some` column draws white GDI text from
/// its pinned left edge, each `None` column stays untouched.
pub(crate) fn paint_result_rank_row(
    frame: &mut Frame<'_>,
    row: usize,
    entry: &ResultRankRow,
    ink: u32,
) {
    let Some(y) = result_rank_text_y(row) else {
        return;
    };
    if let Some(rank) = entry.rank {
        draw_text(frame, RESULT_RANK_X, y, &rank.to_string(), ink);
    }
    if let Some(name) = entry.name.as_ref() {
        if let Some(name_y) = result_rank_name_y(row) {
            let shown = truncate_result_name(name);
            if !shown.is_empty() {
                draw_text(frame, RESULT_ROW_NAME_X, name_y, &shown, ink);
            }
        }
    }
    if let Some(counts) = entry.judgements {
        draw_text(
            frame,
            RESULT_ROW_JUDGE_X,
            y,
            &result_judgements_text(counts),
            ink,
        );
    }
    if let Some(combos) = entry.combos {
        draw_text(
            frame,
            RESULT_ROW_COMBO_X,
            y,
            &result_combos_text(combos),
            ink,
        );
    }
    if let Some(score) = entry.score {
        draw_text(frame, RESULT_ROW_SCORE_X, y, &result_score_text(score), ink);
    }
    if let Some(bonus) = entry.bonus {
        draw_text(frame, RESULT_ROW_BONUS_X, y, &result_bonus_text(bonus), ink);
    }
    if let Some(speed) = entry.speed {
        draw_text(
            frame,
            RESULT_ROW_SPEED_X,
            y,
            &result_speed_label(speed),
            ink,
        );
    }
}

/// Paint the rank table (row painter `FUN_004c3b40`): up to eight
/// rows from live data, native canvas only. Empty models paint
/// nothing — the row band keeps its backdrop.
pub(crate) fn paint_result_rank_rows(frame: &mut Frame<'_>, rows: &[ResultRankRow]) {
    if !frame_is_native(frame) {
        return;
    }
    let ink = result_number_ink();
    for (row, entry) in rows.iter().enumerate().take(RESULT_RANK_ROWS_MAX) {
        paint_result_rank_row(frame, row, entry, ink);
    }
}

/// Paint one selected frame of a result body (the verdict banner or
/// the grade plate): frame *n* paints image *n−1* through
/// [`icon_frame_layer`] (frame 0 paints nothing), blitted 1:1 at the
/// layer's record anchor scaled into the frame — both pinned bodies
/// anchor every frame themselves (banner images at y=190 with their
/// own x; plate frames at (395,531)), so the anchor alone positions
/// them exactly where the exe draws (`docs/cresult-anchors.md`). A
/// missing body, frame, or layer paints nothing.
pub(crate) fn paint_result_body_frame(
    frame: &mut Frame<'_>,
    figures: &HashMap<String, AvatarFigure>,
    sprite: &str,
    body_frame: Option<u8>,
) {
    let Some(body_frame) = body_frame else {
        return;
    };
    let Some(figure) = figures.get(sprite) else {
        return;
    };
    let Some(layer_index) = icon_frame_layer(body_frame, figure.len()) else {
        return;
    };
    let Some(layer) = figure.layer(layer_index) else {
        return;
    };
    let (x, y) = anchor_in_frame(layer.dx, layer.dy, frame.w, frame.h);
    o2jam_render::blit_rgb555_clipped(
        frame,
        &layer.image.view(),
        x,
        y,
        Some(layer.colorkey),
        Some(&result_viewport_rect()),
    );
}

/// Stretch the album cover over one rect, opaque: JPEG pixels carry
/// no transparency, and any 5-bit colorkey would punch holes where
/// cover colors match the key (the render cover blit compares decoded
/// colors). Nearest-neighbor sampling matches `blit_image_in_rect`;
/// pixels clip to the frame. 5-bit channels widen to 8 by
/// bit-replication, matching the render RGB555 expansion.
pub(crate) fn paint_album_cover(frame: &mut Frame<'_>, cover: &Rgb555Image, dest: Rect) {
    if cover.w == 0 || cover.h == 0 || dest.w == 0 || dest.h == 0 {
        return;
    }
    let dest_w = dest.w as usize;
    let dest_h = dest.h as usize;
    let frame_w = i32::try_from(frame.w).unwrap_or(i32::MAX);
    let frame_h = i32::try_from(frame.h).unwrap_or(i32::MAX);
    for row in 0..dest_h {
        let Some(y) = i32::try_from(row)
            .ok()
            .and_then(|offset| dest.y.checked_add(offset))
        else {
            continue;
        };
        if y < 0 || y >= frame_h {
            continue;
        }
        let src_row = row * cover.h / dest_h;
        for col in 0..dest_w {
            let Some(x) = i32::try_from(col)
                .ok()
                .and_then(|offset| dest.x.checked_add(offset))
            else {
                continue;
            };
            if x < 0 || x >= frame_w {
                continue;
            }
            let word = cover.words[src_row * cover.w + col * cover.w / dest_w];
            // 5-bit channels widened by bit-replication (the render
            // RGB555 expansion).
            let (r, g, b) = (
                ((word >> 10) & 31) as u8,
                ((word >> 5) & 31) as u8,
                (word & 31) as u8,
            );
            frame.buf[y as usize * frame.w + x as usize] = pack_xrgb(
                (r << 3) | (r >> 2),
                (g << 3) | (g >> 2),
                (b << 3) | (b >> 2),
            );
        }
    }
}

/// One eight-cell digit-sprite field through the exe painters
/// (`FUN_004c44c0`/`FUN_004c4630`, files `0xc44c0`/`0xc4630`): the
/// decimal digits of `value` (at least one, so 0 paints a 0) fill the
/// rightmost cells at the 24 px pitch, least significant digit
/// rightmost, digit 1 kerned +5 (painter constant, both bodies);
/// leading cells the count does not reach stay unpainted. Each digit
/// selects the font body's layer of the same index (the frame pushed
/// to the frame-select is the raw digit value, not ASCII) and blits
/// at the cell origin under the body colour key. Native canvas only
/// (the exe fields are fixed native pixels); a missing font or digit
/// layer paints nothing.
pub(crate) fn paint_result_digit_field(
    frame: &mut Frame<'_>,
    font: Option<&AvatarFigure>,
    value: u32,
    last_x: i32,
    y: i32,
) {
    let Some(font) = font else {
        return;
    };
    if !frame_is_native(frame) {
        return;
    }
    let mut count = 1usize;
    while count < RESULT_DIGIT_CELLS && value >= 10_u32.pow(count as u32) {
        count += 1;
    }
    for place in 0..count {
        let back = i32::try_from(count - 1 - place).unwrap_or(0);
        let digit = (value / 10_u32.pow((count - 1 - place) as u32)) % 10;
        let kern = if digit == 1 { 5 } else { 0 };
        let x = last_x - back * RESULT_DIGIT_PITCH + kern;
        let Some(layer) = font.layer(digit as usize) else {
            continue;
        };
        let (dx, dy) = anchor_in_frame(x + layer.dx, y + layer.dy, frame.w, frame.h);
        blit_rgb555(frame, &layer.image.view(), dx, dy, Some(layer.colorkey));
    }
}

/// Paint the result backdrop: the staged scene minus the frame
/// bodies ([`RESULT_FRAME_BODIES`]) in file order, so their unused
/// frames never stack through the whole-layer pass. The Top/Bottom
/// panels (`StateResult_Top.ojs` at (0,0), `StateResult_Bottom.ojs`
/// at (0,250), overlapping y=250..316 with Bottom on top) ride this
/// pass: the fill (`FUN_004c3120`, file `0xc3120`) never issues draw
/// calls for the Top/Bottom row objects (`this+0x60[0..1]`), and the
/// per-frame draw-all (slot 9, `FUN_0048c570`) owns every control —
/// so staging their bodies here is the visible equivalent. How the
/// post-mount commit call registers them with that renderer stays
/// OPEN (dossier note 6). Empty art falls back to the flat
/// background; placements without a loaded figure are skipped.
pub(crate) fn paint_result_backdrop(frame: &mut Frame<'_>, art: &SceneArt) {
    if !art.has_figures() {
        fill_background(frame, Screen::Result);
        return;
    }
    let stacked: Vec<ScenePlacement> = art
        .placements
        .iter()
        .filter(|placed| result_placement_visible(placed.rect))
        .filter(|placed| {
            placed
                .sprite
                .as_deref()
                .is_none_or(|sprite| !RESULT_FRAME_BODIES.contains(&sprite))
        })
        .cloned()
        .collect();
    // The Result per-frame fill keeps its staged controls on one
    // record (frame arg 1 -> record 0); `FUN_004c3120` selects
    // `0x17100001`, and `0x17500004` appears only in
    // `FUN_004c2bc0` at `0x4c2c8a` (ev_ef6fa297…). The stacked list
    // already removes the frame bodies and dead rects; the kept
    // controls show record 0.
    // OPEN: the per-control setter for every kept body is not all
    // statically traced; matched Result captures pin the visible art.
    crate::avatar::paint_scene_figures_selected(
        frame,
        &stacked,
        &art.figures,
        |_| true,
        |_| Some(0),
    );
}

/// Paint the pinned result numbers, the rank rows, and the per-row
/// portrait chips (shared by the flat fallback and the staged scene;
/// the numbers and rows are GDI text the exe paints regardless of
/// art). The music-name pane is baked into the staged OPI body and
/// needs no per-song layer; the portrait chips resolve before the
/// rows draw, the exe attach order.
pub(crate) fn paint_result_content(
    frame: &mut Frame<'_>,
    score: &o2jam_game::Score,
    rows: &[ResultRankRow],
    portrait_slots: Option<&[ResultPortraitSlot; 8]>,
) {
    paint_result_numbers(frame, score);
    paint_result_rank_rows(frame, rows);
    paint_result_portrait_chips(frame, rows, portrait_slots);
}

/// Mode `0xf` portrait-slot table (`FUN_004c2390`, files
/// `0xc245d`–`0xc24b8`): the eight constants the builder pushes
/// through `0x421610(obj, entry, 22)` into `obj+0x15c` of each slot
/// (`docs/cresult-anchors.md`, "Peer-row portraits",
/// `ev_ccdb4679…`).
pub const RESULT_PORTRAIT_TABLE_MODE_F: [u16; 8] = [
    0x7c02, 0x7ee2, 0x7be0, 0x4f2a, 0x37bc, 0x001c, 0x4d5a, 0x5923,
];
/// Mode `0x10` portrait-slot table (files `0xc24bf`–`0xc251a`).
pub const RESULT_PORTRAIT_TABLE_MODE_10: [u16; 8] = [
    0xf802, 0xfde2, 0xf7e0, 0x9e6a, 0x6f5c, 0x001c, 0x9a9a, 0xb263,
];
/// Display-mode words selecting a table (field `+0x24` of the
/// display-mode object `0x415cc0([0x76816c+0x80])`, getter file
/// `0x15d2a`).
pub const RESULT_DISPLAY_MODE_TABLE_F: u32 = 0xf;
pub const RESULT_DISPLAY_MODE_TABLE_10: u32 = 0x10;
/// `obj+0x15e` of every slot: `trunc(22/100·256)` (f64 constants
/// 100.0 at `0x644548`, 256.0 at `0x644540`).
pub(crate) const RESULT_PORTRAIT_NUMERATOR: u8 = 56;
/// `obj+0x160` of every slot: `22/100` stored as a 32-bit float.
pub(crate) const RESULT_PORTRAIT_RATIO: f32 = 0.22;

/// One constant portrait slot object of the eight at result
/// `this+0x5c`: an image-less sprite subclass (vtable `0x6444d8`,
/// ctor `0x420b00`) built through the `0x40d100` null-name
/// early-exit path — no archive body is ever loaded. Each slot is
/// parameterized only by its mode-table u16; the two derived fields
/// are identical across the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResultPortraitSlot {
    /// Mode-table constant at `obj+0x15c`, consumed as a paint
    /// argument by the subclass draw path (`mov 0x15c(%ecx),%dx`,
    /// file `0x2260f`, onward to `0x421cf0`).
    pub word: u16,
}

impl ResultPortraitSlot {
    /// `obj+0x15e` of every slot: `trunc(22/100·256)` — the
    /// builder's second argument through `0x421610`.
    pub const NUMERATOR: u8 = RESULT_PORTRAIT_NUMERATOR;
    /// `obj+0x160` of every slot: `22/100` stored as a 32-bit float.
    pub const RATIO: f32 = RESULT_PORTRAIT_RATIO;
}

/// Build the eight constant portrait slots for a display-mode word.
/// Mode `0xf`/`0x10` write their tables; any other mode writes
/// neither (the exe table keeps its prior contents) — the shell
/// stages no prior table, so `None` resolves no chips.
#[must_use]
pub fn result_portrait_slots(display_mode_word: u32) -> Option<[ResultPortraitSlot; 8]> {
    let table = match display_mode_word {
        RESULT_DISPLAY_MODE_TABLE_F => RESULT_PORTRAIT_TABLE_MODE_F,
        RESULT_DISPLAY_MODE_TABLE_10 => RESULT_PORTRAIT_TABLE_MODE_10,
        _ => return None,
    };
    Some(table.map(|word| ResultPortraitSlot { word }))
}

/// Resolve a member seat byte (member record `+0x31`, the first 4043
/// `MemberInfo` seat byte) to its constant slot: the row painter
/// `FUN_004c3b40` uses the byte as a 1-based, unguarded index into
/// the eight `this+0x5c` objects (byte 1 → element 0, byte 8 →
/// element 7; files `0xc3be2`–`0xc3bfe`). Byte 0 is the
/// `FUN_004c49a0` battle-team skip (file `0xc4a87`), and the exe
/// reads out of bounds for byte 0 and bytes 9+ — the shell resolves
/// neither instead of inventing the out-of-range object.
#[must_use]
pub(crate) fn portrait_slot_for_seat_byte(
    seat_byte: u8,
    slots: &[ResultPortraitSlot; 8],
) -> Option<ResultPortraitSlot> {
    let index = usize::from(seat_byte).checked_sub(1)?;
    slots.get(index).copied()
}

/// Paint the per-row portrait chips (row painter `FUN_004c3b40`):
/// each row's seat byte resolves to its constant slot before the row
/// draws, exactly the exe attach order. The slot art source stays
/// OPEN — the eight objects are image-less and what the subclass
/// draw path renders from `+0x15c` is unsettled (next step per
/// `docs/cresult-anchors.md`: read the `0x6444d8` vtable draw path
/// or capture a populated battle row) — so the resolution runs and
/// nothing visible paints yet; no chip pixels are invented.
pub(crate) fn paint_result_portrait_chips(
    frame: &mut Frame<'_>,
    rows: &[ResultRankRow],
    slots: Option<&[ResultPortraitSlot; 8]>,
) {
    let Some(slots) = slots else {
        return;
    };
    for row in rows.iter().take(RESULT_RANK_ROWS_MAX) {
        let Some(_chip) = row
            .seat_byte
            .and_then(|byte| portrait_slot_for_seat_byte(byte, slots))
        else {
            continue;
        };
        // OPEN: `_chip.word` (`obj+0x15c`) is the paint argument of
        // the slot's draw path; its visual meaning (colour chip,
        // gauge, nothing) lands with the pinned art source.
    }
    let _ = frame;
}

/// Paint the flat results fallback: card, staged-pane ink, the pinned
/// result numbers, the rank rows, and the portrait-chip resolution.
/// The retired text verdict stays gone — the banner is a sprite frame
/// of the staged art.
pub(crate) fn paint_result(
    frame: &mut Frame<'_>,
    score: &o2jam_game::Score,
    rows: &[ResultRankRow],
    portrait_slots: Option<&[ResultPortraitSlot; 8]>,
) {
    paint_card(
        frame,
        pack_xrgb(0x10, 0x10, 0x08),
        pack_xrgb(0xC0, 0xA0, 0x20),
    );
    paint_result_content(frame, score, rows, portrait_slots);
}

/// One staged result paint: everything the scene layers over the
/// backdrop, grouped so the painter keeps a readable signature
/// (`docs/cresult-anchors.md`; the music-name pane is baked into the
/// staged OPI body).
#[derive(Debug, Clone, Copy)]
pub struct ResultPaint<'a> {
    /// Constant portrait slots for the current display mode
    /// (`result_portrait_slots`; `None` where no display-mode word
    /// is pinned — the exe writes no table for other modes).
    pub portrait_slots: Option<[ResultPortraitSlot; 8]>,
    /// Live score behind the pinned GDI numbers.
    pub score: &'a o2jam_game::Score,
    /// Rank-table rows from live data.
    pub rows: &'a [ResultRankRow],
    /// Staged `.bnd` art for the scene.
    pub art: &'a SceneArt,
    /// Verdict the banner frame maps from.
    pub verdict: ResultVerdict,
    /// Grade plate frame (1..=8; `None` paints no plate).
    pub grade: Option<u8>,
    /// Life-readout value for the eight `PointNum.ojs` cells
    /// (y=77, last cell x=460). The exe sums globals `0x77ee58 +
    /// 0x77ee60` (file `0xc394e`); both writers are register-held
    /// (only absolute reads exist — dossier `ev_a1662e22…`), so the
    /// shell maps no live value yet (`docs/cresult-anchors.md` OPEN
    /// 3). `None` paints nothing — no value is invented.
    pub life_readout: Option<u32>,
    /// Bottom-counter value for the eight `Result_NumFont_Blue.ojs`
    /// cells (y=536, last cell x=176). The exe reads the u16 global
    /// `0x76fc66` (file `0xc3a7f`), whose writer is likewise
    /// register-held and whose semantic stays OPEN. `None` paints
    /// nothing.
    pub bottom_counter: Option<u32>,
}

/// Paint the staged result scene (`docs/cresult-anchors.md`): the
/// `.bnd`-bound block art first (minus the frame bodies), then the
/// exe-selected verdict banner and grade plate frames, then the
/// avatar figure, the pinned GDI numbers, and the rank rows on top —
/// the fill order of `FUN_004c3120` (banner, then top-panel painter,
/// then rows). The music-name pane is the staged OPI body's ink.
pub fn paint_result_scene(frame: &mut Frame<'_>, paint: &ResultPaint<'_>) {
    paint_result_backdrop(frame, paint.art);
    paint_result_body_frame(
        frame,
        &paint.art.figures,
        RESULT_WINLOSE_SPRITE,
        winlose_frame(paint.verdict),
    );
    paint_result_body_frame(
        frame,
        &paint.art.figures,
        RESULT_RANK_SPRITE,
        paint.grade.filter(|g| *g >= 1),
    );
    paint_result_digit_field_if_staged(
        frame,
        &paint.art.figures,
        RESULT_LIFE_FONT_SPRITE,
        paint.life_readout,
        RESULT_LIFE_LAST_X,
        RESULT_LIFE_Y,
    );
    paint_result_digit_field_if_staged(
        frame,
        &paint.art.figures,
        RESULT_BOTTOM_FONT_SPRITE,
        paint.bottom_counter,
        RESULT_BOTTOM_LAST_X,
        RESULT_BOTTOM_Y,
    );
    paint_result_content(
        frame,
        paint.score,
        paint.rows,
        paint.portrait_slots.as_ref(),
    );
}

/// [`paint_result_digit_field`] gated on a staged value: the exe
/// fields paint from globals whose writers are register-held (OPEN),
/// so the shell paints a field only when the caller stages a resolved
/// value and never invents one.
pub(crate) fn paint_result_digit_field_if_staged(
    frame: &mut Frame<'_>,
    figures: &HashMap<String, AvatarFigure>,
    sprite: &str,
    value: Option<u32>,
    last_x: i32,
    y: i32,
) {
    if let Some(value) = value {
        paint_result_digit_field(frame, figures.get(sprite), value, last_x, y);
    }
}

/// Native viewport the Result page draws clip against (page-clamp
/// `FUN_0042afd0`, file `0x2afd0`, ev `5092.1018…`). Larger
/// framebuffers still clip art to the 800×600 page the exe painted.
#[must_use]
pub(crate) fn result_viewport_rect() -> Rect {
    Rect {
        x: 0,
        y: 0,
        w: NATIVE_WIDTH,
        h: NATIVE_HEIGHT,
    }
}

/// Whether one staged `.bnd` rect lies inside the native page. The
/// Result backdrop drops art authored wholly outside it instead of
/// letting it paint into a larger framebuffer.
#[must_use]
pub(crate) fn result_placement_visible(rect: Rect) -> bool {
    let viewport = result_viewport_rect();
    let right = rect
        .x
        .saturating_add(i32::try_from(rect.w).unwrap_or(i32::MAX));
    let bottom = rect
        .y
        .saturating_add(i32::try_from(rect.h).unwrap_or(i32::MAX));
    let viewport_right = viewport
        .x
        .saturating_add(i32::try_from(viewport.w).unwrap_or(0));
    let viewport_bottom = viewport
        .y
        .saturating_add(i32::try_from(viewport.h).unwrap_or(0));
    // A zero-size rect still carries an anchor-only placement: its
    // origin inside the page keeps that art eligible.
    rect.x <= viewport_right
        && right >= viewport.x
        && rect.y <= viewport_bottom
        && bottom >= viewport.y
}

/// Scroll step of the pinned list helper (`FUN_0050edb0`, file
/// `0x10edb0`, ev `c5fe.35c5…`): the requested position is clamped
/// into the visible window and at zero, and the signed change is the
/// difference from the previous position. The shell stages no Result
/// scroll list, so this is a pure seam mirror.
#[cfg(test)]
#[must_use]
pub(crate) fn result_scroll_step(requested: i32, previous: i32, max_top: i32) -> (i32, i32) {
    let clamped = requested.min(max_top).max(0);
    (clamped, clamped - previous)
}

#[cfg(test)]
mod result_banner_tests {
    use std::collections::HashMap;

    use o2jam_net::frame::decode_frame;
    use o2jam_net::play::MatchResult;
    use o2jam_net::{GameRankUpdate, JoinedRoom, RoomMember, RoomSlot, WireMessage};
    use o2jam_render::{expand_rgb555, pack_xrgb, Frame, Rgb555Image};

    use super::{
        paint_result_scene, winlose_frame, BattleVerdict, ResultPaint, ResultVerdict,
        RESULT_WINLOSE_SPRITE,
    };
    use crate::avatar::{AvatarFigure, FigureLayer};
    use crate::screens::game::{ResultMemberRecord, ScreenGame};
    use crate::screens::paint::SceneArt;

    /// Four synthetic banner layers at the pinned frame anchors,
    /// each carrying a distinct solid ink (black colorkey).
    fn banner_art() -> SceneArt {
        let mut figure = AvatarFigure::default();
        for (index, (dx, dy)) in [(100, 190), (100, 190), (151, 190), (126, 190)]
            .into_iter()
            .enumerate()
        {
            figure.push_layer(FigureLayer {
                image: Rgb555Image {
                    w: 2,
                    h: 2,
                    words: vec![0x0001u16 << (index + 1); 4],
                },
                dx,
                dy,
                colorkey: 0x0000,
                covered: Vec::new(),
            });
        }
        SceneArt {
            placements: Vec::new(),
            figures: HashMap::from([(RESULT_WINLOSE_SPRITE.to_owned(), figure)]),
        }
    }

    /// Painted banner ink for one verdict (`frame_ink` in the paint
    /// suite): frame *n* selects image *n−1*.
    fn banner_ink(index: usize) -> u32 {
        let (red, green, blue) = expand_rgb555(0x0001u16 << (index + 1));
        pack_xrgb(red, green, blue)
    }

    /// Paint one whole native result scene and return its pixels.
    fn paint_banner(verdict: ResultVerdict) -> Vec<u32> {
        let art = banner_art();
        let score = o2jam_game::Score::default();
        let mut buffer = vec![0u32; 800 * 600];
        paint_result_scene(
            &mut Frame {
                buf: &mut buffer,
                w: 800,
                h: 600,
            },
            &ResultPaint {
                portrait_slots: None,
                score: &score,
                rows: &[],
                art: &art,
                verdict,
                grade: None,
                life_readout: None,
                bottom_counter: None,
            },
        );
        buffer
    }

    /// Pixel at a banner anchor in an 800×600 result buffer.
    fn ink_at(buffer: &[u32], x: usize, y: usize) -> u32 {
        buffer[y * 800 + x]
    }

    /// Decode one full 4040 frame, the same codec the session's
    /// `apply_rank_update` uses before storing `last_rank_places`.
    fn decoded_places(first: u8, second: u8) -> GameRankUpdate {
        let ranks = GameRankUpdate {
            member_ranks: [first, second, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff],
        };
        let frame = decode_frame(&ranks.encode()).expect("4040 frame");
        GameRankUpdate::decode_frame(&frame).expect("4040 body")
    }

    /// Two-seat Normal room carrying one admitted local 4018 row with
    /// `result` as its wire result byte.
    fn result_verdict_game(result: MatchResult) -> ScreenGame {
        let room = JoinedRoom {
            member_id: 0,
            team: 0,
            title: "Jam".to_owned(),
            music_id: 0,
            arena: 0,
            key_mode: 2,
            game_mode: 0,
            difficulty: 0,
            speed: 1,
            has_super_manager: false,
            user_count: 2,
            slots: vec![RoomSlot {
                index: 1,
                state_code: 1,
                member: Some(RoomMember {
                    nickname: "peer".to_owned(),
                    level: 1,
                    gender: 0,
                    gem: 0,
                    master: false,
                    team: 1,
                    ready: true,
                    music_state: 0,
                    equipment: [0; 17],
                    music_ids: Vec::new(),
                    cash_point: 0,
                    free_pass: 0,
                    playing_state: 0,
                    administrator: false,
                    super_manager: false,
                }),
            }],
            skills: Vec::new(),
            premium: false,
            champion: None,
            champion_streak: None,
        };
        let mut game = ScreenGame::new();
        game.set_joined_room(room);
        game.stage_result_member_record(0, result_record(result));
        game
    }

    fn result_record(result: MatchResult) -> ResultMemberRecord {
        ResultMemberRecord {
            cool: 0,
            good: 0,
            bad: 0,
            miss: 0,
            max_combo: 0,
            jam_combo: 0,
            long_note_score: 0,
            score: 0,
            reward: 0,
            result,
            speed: 1,
            level: 0,
            experience: 0,
            gem: 0,
            cash_point: 0,
            room_master: false,
        }
    }

    /// Exe 4040 handler stores place bytes at `+0x217d` (`FUN_00559a60`,
    /// `ev_226fbcfd011c018bdd816da1bc7f33f97cbcd2876be66469920c933060cdea9e`);
    /// the verdict fill reads the local member result byte at state
    /// `+0x21d2` (= record `+0x2166`, four reads in `FUN_004c3120` at
    /// `0x4c31c7`/`0x4c3209`/`0x4c32fd`/`0x4c3340`,
    /// `ev_98165f9a6d91ad5df674fafbef9b8d85c8b45584c40a72bffb835189f6b0a00a`).
    /// The writer is the 4018 row reader `FUN_005411a0` byte store at
    /// record `+0x2166` (`0x54126f`/`0x541279`,
    /// `ev_10a268ee744be856f4b1dc3896dce1de2c6d259ddffc4b7984e6e3fd5bc8f9ce`),
    /// committed by `FUN_0055fbe0` (`0x55fddf` local copy / `0x55fe66`
    /// non-local) and copied into the state by `FUN_004c2390` (state
    /// `+0x6c` copy of the `0x77ee90` table). The rank column reads
    /// `+0x10d2c` (`ev_fa1e525bb8196bfe4ae2389af10d14b5d94afc94107cfc7803ebfa4062da42b5`).
    /// Live chain: main.rs::run_play -> OnlineSession::paint ->
    /// ScreenGame::result_verdict -> winlose_frame -> paint_result_scene.
    #[test]
    fn decoded_4040_places_never_change_the_result_banner_frame() {
        // Live caller chain: `main.rs::run_play` -> `setup_online` ->
        // `run_windowed_session` -> `OnlineSession::paint` ->
        // `ScreenGame::paint_result` -> `ScreenGame::result_verdict` ->
        // `winlose_frame` -> `paint_result_scene`. The 4040 arm ends
        // earlier: `OnlineSession::apply_rank_update` ->
        // `self.last_rank_places`; its write is record `+0x217d`, not the
        // verdict byte `+0x2166` (= state `+0x21d2`).
        let mut game = result_verdict_game(MatchResult::Win);
        let verdict = game.result_verdict();
        let banner = winlose_frame(verdict);
        assert_eq!(verdict, ResultVerdict::Battle(Some(BattleVerdict::Win)));
        assert_eq!(banner, Some(1));
        let expected_ink = banner_ink(0);
        let baseline_pixels = paint_banner(verdict);
        assert_eq!(ink_at(&baseline_pixels, 100, 190), expected_ink);

        let first = decoded_places(0, 1);
        let second = decoded_places(1, 0);
        assert_ne!(first.member_ranks, second.member_ranks);
        assert_eq!(game.result_verdict(), verdict);
        assert_eq!(winlose_frame(game.result_verdict()), banner);
        let first_pixels = paint_banner(game.result_verdict());
        let second_pixels = paint_banner(game.result_verdict());
        assert_eq!(first_pixels, baseline_pixels);
        assert_eq!(second_pixels, baseline_pixels);

        // Positive control: the 4018 result byte flips the banner frame.
        game.stage_result_member_record(0, result_record(MatchResult::Lose));
        let losing = game.result_verdict();
        assert_eq!(losing, ResultVerdict::Battle(Some(BattleVerdict::Lose)));
        assert_eq!(winlose_frame(losing), Some(2));
        let losing_pixels = paint_banner(losing);
        assert_eq!(ink_at(&losing_pixels, 100, 190), banner_ink(1));
        assert_ne!(ink_at(&losing_pixels, 100, 190), expected_ink);
    }
}

#[cfg(test)]
mod result_page_and_band_tests {
    use o2jam_render::{draw_text, expand_rgb555, near_xrgb, pack_xrgb, Frame, Rect, Rgb555Image};

    use super::{
        paint_album_cover, paint_information_message, paint_result_body_frame,
        paint_result_rank_row, paint_result_scene, result_number_ink, result_placement_visible,
        result_rank_text_y, result_scroll_step, result_speed_label, result_viewport_rect,
        BattleVerdict, ResultPaint, ResultRankRow, ResultVerdict, RESULT_RANK_SPRITE,
        RESULT_RANK_X, RESULT_ROW_SPEED_X,
    };
    use crate::avatar::{AvatarFigure, FigureLayer, PlacementRole, ScenePlacement};
    use crate::screens::paint::SceneArt;
    use std::collections::HashMap;

    /// One opaque 1×1 layer at an arbitrary native anchor.
    fn single_layer_figure(dx: i32, dy: i32, word: u16) -> AvatarFigure {
        let mut figure = AvatarFigure::default();
        figure.push_layer(FigureLayer {
            image: Rgb555Image {
                w: 1,
                h: 1,
                words: vec![word],
            },
            dx,
            dy,
            colorkey: 0x0000,
            covered: Vec::new(),
        });
        figure
    }

    /// Framebuffer colour of one RGB555 word.
    fn ink(word: u16) -> u32 {
        let (red, green, blue) = expand_rgb555(word);
        pack_xrgb(red, green, blue)
    }

    /// One score at a pinned band boundary; the live chooser is the
    /// independent source of truth for the plate, not this test.
    fn band_score(points: u64) -> o2jam_game::Score {
        o2jam_game::Score {
            points,
            ..o2jam_game::Score::default()
        }
    }

    /// Exe grade-table record storage (`FUN_004c4dd0` VA `0x4c4dd0`, assembly
    /// ev_48eb56fbf8ef10674388b13e0039a60272f84c2f8fb1317a7244a5b2d180e94c;
    /// insert helper `FUN_004c5940`,
    /// ev_7f1b8518f334a79d9d0b8e508bcbf101f2845eb7b151db30e8c136b67ebab1e5):
    /// each 6-byte vector record is a u16 song key at bytes 0..2 plus
    /// one grade byte per difficulty at offset `2 + difficulty`; an
    /// existing record updates only when its stored grade is lower
    /// (`CMP`/`JNC` before the byte store). The chooser runs only from
    /// the top painter `FUN_004c38a0`. Live chain: main.rs::run_play ->
    /// ScreenGame::paint_at -> paint_result -> paint_result_numbers ->
    /// result_grade_frame -> grade_frame. The test calls the production
    /// `SelectMusicSong::rank_record`/`set_rank` writer and
    /// `result_grade_frame` ladder.
    #[test]
    fn grade_table_stages_six_byte_band_records() {
        use crate::screens::side::{staged_song, RANK_TABLE_RECORD_BYTES};

        let mut song = staged_song(0x09d8);
        assert_eq!(RANK_TABLE_RECORD_BYTES, 6, "exe record stride is six bytes");
        let empty = song.rank_record();
        assert_eq!(empty.len(), 6);
        assert_eq!(u16::from_le_bytes([empty[0], empty[1]]), 0x09d8);
        assert_eq!([empty[2], empty[3], empty[4], empty[5]], [0, 0, 0, 0]);
        assert!(song.set_rank(2, 5), "an empty slot takes the grade");
        let stored = song.rank_record();
        assert_eq!(stored[4], 5, "difficulty 2 writes byte offset 2 + 2");
        assert_eq!([stored[2], stored[3], stored[5]], [0, 0, 0]);
        let before_lower = song.rank_record();
        assert!(!song.set_rank(2, 5), "an equal frame never rewrites");
        assert!(!song.set_rank(2, 3), "a lower frame never overwrites");
        assert_eq!(song.rank_record(), before_lower);
        assert!(song.set_rank(2, 7), "a higher frame overwrites the slot");
        assert_eq!(song.rank_record()[4], 7);
        assert!(!song.set_rank(3, 1), "the shell stages three chart slots");
        // The chooser still climbs the pinned ladder independently:
        // 3135 clears the truncated 0.30 edge (3134 at reference
        // 10_450) into frame 3; 9928 sits in the top band at frame 6.
        assert_eq!(super::result_grade_frame(&band_score(3_135), 51), Some(3));
        assert_eq!(super::result_grade_frame(&band_score(9_928), 51), Some(6));
    }

    /// Exe verdict byte table (`FUN_004c3120`, VA `0x4c3120` / file `0xc3120`,
    /// ev_82c48cce5d0796e163b20717b57110f26e2846701623d243d83fe295cd1ad780):
    /// member byte `+0x21d2` 1 -> frame 1, 2 -> frame 2, else frame 3;
    /// win-flag writer stays OPEN (next step: paired #378 capture).
    /// Live chain: main.rs::run_play -> OnlineSession::paint ->
    /// ScreenGame::result_verdict -> winlose_frame.
    // (7.55, word `0x21d2`)
    #[test]
    fn winflag_byte_selects_the_pinned_verdict_frame() {
        // Verdict fill `FUN_004c3120` (file `0xc3120`): win-flag byte
        // 1 → frame 1, 2 → frame 2, anything else → frame 3. The
        // shell verdicts route through the same byte table.
        for (flag, frame) in [(0u8, 3u8), (1, 1), (2, 2), (3, 3), (255, 3)] {
            assert_eq!(super::battle_frame_for_winflag(flag), frame, "flag {flag}");
        }
        assert_eq!(
            super::winlose_frame(ResultVerdict::Battle(Some(BattleVerdict::Win))),
            Some(1)
        );
        assert_eq!(
            super::winlose_frame(ResultVerdict::Battle(Some(BattleVerdict::Lose))),
            Some(2)
        );
        assert_eq!(
            super::winlose_frame(ResultVerdict::Battle(Some(BattleVerdict::Other))),
            Some(3)
        );
    }

    /// #1073 page clip. Exe clamps a draw rect against the active page
    /// rect (`FUN_0042afd0`, VA `0x42afd0`, ev_534eb4bc38eafc8523b8c16e7f8463f2d0ccccd02f3b95b0a4e9bac5bff1c351);
    /// 800x600 canvas geometry is the shipped screen surface.
    /// Live chain: `main.rs::run_play` → `ScreenGame::paint_result` →
    /// `paint_result_scene` → `paint_result_body_frame` → page clip.
    #[test]
    fn result_body_frame_clips_to_the_active_native_page() {
        let mut figure = single_layer_figure(0, 0, 0x03E0);
        figure.push_layer(FigureLayer {
            image: Rgb555Image {
                w: 1,
                h: 1,
                words: vec![0x7C00],
            },
            dx: 700,
            dy: 10,
            colorkey: 0x0000,
            covered: Vec::new(),
        });
        let mut figures = HashMap::new();
        figures.insert(RESULT_RANK_SPRITE.to_owned(), figure);
        let mut buf = vec![0u32; 1000 * 700];
        paint_result_body_frame(
            &mut Frame {
                buf: &mut buf,
                w: 1000,
                h: 700,
            },
            &figures,
            RESULT_RANK_SPRITE,
            Some(2),
        );
        // The anchor scales to x=875 in this larger framebuffer: it
        // is inside the buffer but outside the 800x600 exe page.
        assert_eq!(buf[11 * 1000 + 875], 0, "art outside the page is clipped");
        assert_eq!(result_viewport_rect().w, 800);
    }

    /// #1074 active-page art. Exe clamps the draw/page rect
    /// (`FUN_0042afd0`, ev_534eb4bc38eafc8523b8c16e7f8463f2d0ccccd02f3b95b0a4e9bac5bff1c351).
    /// Live chain: `main.rs::run_play` → `ScreenGame::paint_result` →
    /// `paint_result_scene` → `paint_result_backdrop` → placement clip.
    #[test]
    fn result_backdrop_drops_art_authored_outside_the_page() {
        let sprite = "OutsidePage.ojs";
        let mut figures = HashMap::new();
        figures.insert(sprite.to_owned(), single_layer_figure(-200, 0, 0x03E0));
        let art = SceneArt {
            placements: vec![ScenePlacement {
                id: "IDC_OUTSIDE".to_owned(),
                code: 0x1710_0099,
                sprite: Some(sprite.to_owned()),
                rect: Rect {
                    x: 900,
                    y: 0,
                    w: 10,
                    h: 10,
                },
                role: PlacementRole::Clone,
            }],
            figures,
        };
        assert!(
            !result_placement_visible(art.placements[0].rect),
            "a rect wholly outside the page is not staged"
        );
        // A clone keeps its parent rect's view origin even when its
        // layer anchor pulls it back inside a larger framebuffer.
        let mut buf = vec![0u32; 1000 * 700];
        super::paint_result_backdrop(
            &mut Frame {
                buf: &mut buf,
                w: 1000,
                h: 700,
            },
            &art,
        );
        assert_eq!(buf[875], 0, "the off-page clone cannot bleed in");
    }

    /// #1075 unclamped caller rect. OPEN DEVIATION: the caller-rect arm
    /// has no live Result caller (retired chart-cover path; story OPEN);
    /// exe draw clip `FUN_0042afd0` (ev_534eb4bc38eafc8523b8c16e7f8463f2d0ccccd02f3b95b0a4e9bac5bff1c351)
    /// is the page clamp. Next evidence step: one live Result caller or
    /// retire the arm. `seam: pure page-draw contract with no caller.`
    #[test]
    fn result_caller_supplied_rect_skips_the_page_clamp() {
        let cover = Rgb555Image {
            w: 1,
            h: 1,
            words: vec![0x7C00],
        };
        let mut buf = vec![0u32; 800 * 600];
        paint_album_cover(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &cover,
            Rect {
                x: 900,
                y: 0,
                w: 10,
                h: 10,
            },
        );
        assert!(
            buf.iter().all(|pixel| *pixel == 0),
            "an off-page caller rect paints nothing; it is never clamped in"
        );
    }

    /// #1077 fixed-rect notice gate. Exe `FUN_0050ce50` (VA `0x50ce50` /
    /// file `0x10ce50`, fresh batch
    /// `ev_226fbcfd011c018bdd816da1bc7f33f97cbcd2876be66469920c933060cdea9e`;
    /// sole caller `FUN_0055c0a0` 2016 handler, batch
    /// `ev_082b7e539624af553adf242b8c0281fadce40984a270576a7fdf9d69eee07284`):
    /// skips the draw when the text length is zero (`strlen == 0`) and
    /// otherwise paints the caption into the fixed rect
    /// `(0x15,0x37)-(0x9c,0x7b)` = `(21,55)-(156,123)` (135x68). The shell
    /// one-OK notice fallback uses that same fixed rect.
    /// Live chain: `0x55c0a0` 2016 handler -> `FUN_0050ce50` -> caption
    /// helper -> fixed rect; shell route is `paint_information_message` ->
    /// `paint_cp949_into_rect` -> `paint_text_into_rect`.
    #[test]
    fn result_notice_gate_keeps_empty_text_off_the_fixed_rect() {
        let frame_rect = |text: &[u8]| {
            let mut buf = vec![0u32; 800 * 600];
            paint_information_message(
                &mut Frame {
                    buf: &mut buf,
                    w: 800,
                    h: 600,
                },
                None,
                text,
            );
            buf
        };
        let empty = frame_rect(b"");
        let noticed = frame_rect(b"NOTICE");
        // Sample around the exe fixed rect (21,55)-(156,123); the OK
        // fallback box sits at (343,356), outside this window.
        let window = [11, 45, 166, 133];
        let noticed_ink = crate::screens::paint::text_ink::ink_block(&noticed, 800, window);
        assert!(
            !crate::screens::paint::text_ink::has_ink(&empty, 800, window),
            "an empty caption paints no ink"
        );
        assert_eq!(
            noticed_ink.bbox,
            [21, 55, 50, 61],
            "the exe fixed (21,55)-(156,123) rect inks the nonempty caption"
        );
        assert_eq!(noticed_ink.h, 7);
        assert_eq!(noticed_ink.w, 30);
        assert_eq!(noticed_ink.first_row(), 55);
    }

    /// #1032 Tier-0 speed paint seam. Exe row painter `FUN_004c3b40`
    /// (VA `0x4c3b40` / file `0xc3b40`,
    /// ev_56852ee4aadf4b3cd50db876ff34835cc457ca29190bd990fa96e7d9c1de6db0;
    /// assembly ev_8ec14800b6f2167f9ff99a25f6e89ebf77f1dbfb21784e85c8a56053ba502710)
    /// draws the speed label at x=0x2ad=685, y=320-3+22*row with the
    /// fixed `X 0.5`..`X R` table. Live chain: `main.rs::run_play`
    /// → `OnlineSession::paint` → `ScreenGame::paint_result` →
    /// `paint_result_rank_rows` → `paint_result_rank_row`; the Tier-3
    /// leg in `live_result_input_legs.rs` proves this arm from boot.
    #[test]
    fn result_rank_row_inks_the_member_speed_at_the_pinned_column() {
        let mut buf = vec![0u32; 800 * 600];
        let row = ResultRankRow {
            rank: None,
            name: None,
            judgements: None,
            combos: None,
            score: None,
            bonus: None,
            speed: Some(6),
            seat_byte: None,
        };
        let text_y = result_rank_text_y(2).expect("row 2 has a pinned text line");
        paint_result_rank_row(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            2,
            &row,
            result_number_ink(),
        );
        let inked = (RESULT_ROW_SPEED_X..RESULT_ROW_SPEED_X + 40)
            .flat_map(|x| (text_y..text_y + 14).map(move |y| (x, y)))
            .filter(|(x, y)| {
                near_xrgb(
                    buf[usize::try_from(*y).expect("y fits usize") * 800
                        + usize::try_from(*x).expect("x fits usize")],
                    ink(0x7FFF),
                )
            })
            .count();
        // Presence at the pinned column is the pin; near-white
        // count is small for thin antialiased strokes at 8 px.
        assert!(
            inked >= 3,
            "speed code 6 must paint the X 3.5 caption at x={RESULT_ROW_SPEED_X} ({inked} ink pixels)"
        );
        assert_eq!(
            result_speed_label(6),
            "X 3.5",
            "exe label has a space after X"
        );
        let mut expected = vec![0u32; 800 * 600];
        draw_text(
            &mut Frame {
                buf: &mut expected,
                w: 800,
                h: 600,
            },
            RESULT_ROW_SPEED_X,
            text_y,
            "X 3.5",
            result_number_ink(),
        );
        assert_eq!(
            buf, expected,
            "the speed cell must draw the exact exe string 'X 3.5'"
        );
    }

    /// The result speed table is the exe's fixed space-after-X ladder,
    /// not the room label table (`FUN_004c3b40`, file `0xc3b40`;
    /// ev_3c35f13ffeb81f7f872196d3fd81a146a05c861c12f98bae3d985f28bf5eb9c3,
    /// `"X 0.5"` at `0x64a4a4`, ev_53ebb26c26ad6daa5d31046ac86d9e922bb0f4314c5f8d4558c4c6845e9d423a).
    /// Live chain: main.rs::run_play -> paint_result -> paint_result_rank_rows -> paint_result_rank_row.
    #[test]
    fn result_speed_labels_match_the_exe_table() {
        let labels = [
            "X 0.5", "X 1", "X 1.5", "X 2", "X 2.5", "X 3", "X 3.5", "X 4", "X 4.5", "X 5", "X 6",
            "X R",
        ];
        for (code, label) in labels.into_iter().enumerate() {
            assert_eq!(
                result_speed_label(u8::try_from(code).expect("code fits u8")),
                label,
                "speed code {code}"
            );
        }
        assert_eq!(result_speed_label(12), "");
    }

    /// The rank byte the team pass computes is painted as `%d` at
    /// x=91, y=317+22·row (`FUN_004c3b40`, file `0xc3b40`, assembly
    /// ev_8ec14800b6f2167f9ff99a25f6e89ebf77f1dbfb21784e85c8a56053ba502710).
    /// `seam: pure paint mirror; the live caller chain from boot is
    /// named by the two gateway guards in `session.rs` and by
    /// `result_drain_stages_4018_rows_into_exe_record_fields` (ev_a687d4d042ebb83a40fb23b1e1fb8f066f35881020b84af130e12b804db77f8f).
    #[test]
    fn result_rank_row_inks_the_computed_digit_at_the_pinned_column() {
        let row_with_rank = ResultRankRow {
            rank: Some(2),
            name: None,
            judgements: None,
            combos: None,
            score: None,
            bonus: None,
            speed: None,
            seat_byte: None,
        };
        let text_y = result_rank_text_y(1).expect("row 1 has a pinned text line");
        let mut inked = 0;
        for (frame_rank, buf) in [
            (None, vec![0u32; 800 * 600]),
            (Some(2), vec![0u32; 800 * 600]),
        ] {
            let mut row = row_with_rank.clone();
            row.rank = frame_rank;
            let mut buf = buf;
            paint_result_rank_row(
                &mut Frame {
                    buf: &mut buf,
                    w: 800,
                    h: 600,
                },
                1,
                &row,
                result_number_ink(),
            );
            let count = (RESULT_RANK_X..RESULT_RANK_X + 20)
                .flat_map(|x| (text_y..text_y + 14).map(move |y| (x, y)))
                .filter(|(x, y)| {
                    near_xrgb(
                        buf[usize::try_from(*y).expect("y fits usize") * 800
                            + usize::try_from(*x).expect("x fits usize")],
                        ink(0x7FFF),
                    )
                })
                .count();
            if frame_rank.is_none() {
                assert_eq!(count, 0, "an unpainted rank inks no digit");
            } else {
                inked = count;
            }
        }
        assert!(
            inked >= 3,
            "computed rank 2 must ink digits at x={RESULT_RANK_X} ({inked} ink pixels)"
        );
    }

    /// #1078 scroll clamp. Exe helper `FUN_0050edb0` (VA `0x50edb0`,
    /// ev_534eb4bc38eafc8523b8c16e7f8463f2d0ccccd02f3b95b0a4e9bac5bff1c351)
    /// clamps the position to `[0, max - page]` and passes the signed
    /// difference. `seam: pure math mirror of the pinned scroll helper;
    /// the shell stages no Result scroll list.`
    #[test]
    fn result_scroll_clamps_at_the_window_and_zero() {
        assert_eq!(result_scroll_step(9, 1, 4), (4, 3), "window clamp");
        assert_eq!(result_scroll_step(-5, 2, 4), (0, -2), "zero clamp");
        assert_eq!(result_scroll_step(3, 1, 4), (3, 2), "signed change");
    }

    /// Tier-3 paint legs need a full ResultPaint; this keeps the seam
    /// tests independent of any staged archive. Exe plate selector
    /// `FUN_004c56a0` sets control `0x17500007` to a frame
    /// (ev_c606a2f10795a37242b76e76ee961bcbbcd43911c80e7fd785e2eb30332f7427);
    /// grade 0 paints no plate. `seam: pure paint generator with staged
    /// synthetic art and no archive claim; live caller main.rs::run_play
    /// -> ScreenGame::paint_result -> paint_result_scene.`
    #[test]
    fn result_seam_scene_paints_without_staged_art() {
        let mut figures = HashMap::new();
        figures.insert(
            RESULT_RANK_SPRITE.to_owned(),
            single_layer_figure(395, 531, 0x7C00),
        );
        let art = SceneArt {
            placements: Vec::new(),
            figures,
        };
        let score = o2jam_game::Score::default();
        let mut buf = vec![0u32; 800 * 600];
        paint_result_scene(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &ResultPaint {
                portrait_slots: None,
                score: &score,
                rows: &[],
                art: &art,
                verdict: ResultVerdict::Battle(Some(BattleVerdict::Other)),
                grade: None,
                life_readout: None,
                bottom_counter: None,
            },
        );
        assert_eq!(buf[531 * 800 + 395], 0, "no grade stages no plate");
    }
}
