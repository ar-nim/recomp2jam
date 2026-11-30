# #1186 — Playing JAM shell placement (2026-11-30)

Evidence: paired 800x600 frames on song id 757 (HX, X1), private Memoryer
`:15020` on Xvfb `:150`, null audio sink, pinned exe SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
The exe frame is from wall `2026-11-30T15:35:51.858+08:00` (about +2 s after
the first Playing paint, wire cue `C2S 4014`); our frame is paint 184 at
`wall_ms=33494`, first Playing paint `wall_ms=31593` (+1901 ms). Pixels stay in
the git-ignored pack `~/scratch/playing-layout-1186/pairs/playing-t2s/`.

## Root cause

`PlayingHudLayout::pinned_placements` rewrote the life band and JAM label
clone rects to cancel their absolute sprite anchors, but passed the JAM bar's
pinned rect verbatim. A clone adds the record anchor to its rect
(`avatar.rs::placement_view_origin`, `paint_placed_figure`), so
`Jamgauge_left_bar.ojs` (anchor `(23,536)`) blitted at `(39,1072)` — off-screen.
The procedural navy fill at `(16,536,220,16)` was all the player saw. The exe
frame carries the rounded grey shell at x=16..235, y=534..540; our frame had
none there (flat `(16,16,48)`).

Fix: one shared rule, `jam_bar_clone_view_rect`, cancels the staged anchor
with `NATIVE_JAM_BARS[0]` — geometry comes from the staged sprite, not a new
literal. No placement was nudged by eye.

## What was checked first

The alternative single cause — live Playing entry with no chart — was tested
and refuted: `load_chart onsets=505`, `Playing entry chart_notes=505`, no
`chart fetch failed` WARN, and `OJNList.dat` row 437 names song 757 with
`ojm_file="o2ma757.ojm"`. Playing `SceneArt` has 30 placements and 59 figures,
`backdrop_staged=true`; the only staging miss is the known `_Note_Click.ojt`
runtime-ref arm. Regional offsets are independent (life band +2 px down, JAM
word top aligned, MAX COMBO top aligned), not one global transform.

## Guard

`playing::live_play_tests::jam_bar_shell_inks_the_pinned_rect_when_staged_art_is_present`

Live chain: `main.rs::run_play` → `ScreenGame::paint` →
`ScreenGame::paint_playing` → `PlayingHudLayout::from_placements` →
`pinned_placements` → `paint_foreground_placements`. Data-gated: with
archives it asserts staged shell ink inside the pinned rect; with an absent
`install-root` it prints `SKIP` and returns. Red proof before the fix:
`the staged JAM shell must ink the pinned rect; found 0`. Green after:
`inked` above the 100-pixel floor.

## OPEN (not closed here)

Full-frame structural SSIM stayed ~0.495 before and after; the dominant
difference is the stage scene, not HUD geometry: the exe leg joined a
two-member room (studio P2P stage, `1st`/`2nd` badges) while our leg created a
solo room (rooftop stage). That 1:1 scenario gap is a wire-proven difference
and needs a paired two-member boot before any layout ticket can be closed.
The interior JAM fill colour and the glyph raster remain separate arms
(deferred font decision and gauge-state staging). This note closes only the
missing staged JAM shell.
