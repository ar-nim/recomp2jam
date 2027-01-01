#!/usr/bin/env python3
"""Drive the Wine pair from the notice board to the loading screen (#240).

The Wine-side counterpart of `scripts/planet-to-waiting.sh`: it attaches to
a session `scripts/rig-run.sh` already booted, drives the 7.55 exe through
planet -> channel -> room -> waiting -> loading, captures one framebuffer
PNG per scene, and writes a scene log in the shape the kit's probes and
manifests already read (`frame N screen=<scene> ...`).

Two input paths, both documented (never a bare XTEST click on the canvas):
  * canvas buttons go through `scripts/rig-wine.sh send` — Win32 SendInput
    from inside Wine, the only path the DirectDraw canvas polls
    (`docs/wine-boot.md`, Attempts 7-9);
  * chrome that answers the message queue may also use XTEST, but this
    drive keeps one path per click and records which it used.

The `hover-press` join mode follows the #240 OPEN arm 1 evidence step:
warp the X pointer onto the painted room row, capture the exe's own
hover highlight, then ONE SendInput press with no SetCursorPos. That is
the mechanical difference from the proven `siclick3` shape
(`~/scratch/button-unblock/siclick3.c`) and from this drive's default
`dclick` path, which calls SetCursorPos inside Wine before sending.

Every aim point carries the pinned evidence that placed it. The drive
prints one `aim <name> at (x,y) evidence=<...>` line per target before the
first click, so a reviewer can check the target without reading pixels.

Stage transitions are logged with the cue that established them: the exe's
own wire frames observed in the Memoryer server log (`03EA` channel list
answer, `03EC` room-list request, `0BBA` join-waiting, `4008` ready,
`4012` confirm-music-loaded) plus a mean-luma sample of the captured frame.
The READY pill is retried after the Waiting capture: an early click is
silently swallowed by the exe, so only a C2S `4008` plus the guest's `0FA8`
server line arms the host's start command. A stage that times out is logged
as FAILED and the run keeps what it has: nothing is invented, and no capture
is written for a scene that did not appear.

Usage:
  scripts/wine-scene.py --attach OUT_DIR --display :N [options]

Options:
  --attach OUT_DIR      the run dir scripts/rig-run.sh booted
  --display :N          that run's X display
  --shots DIR           screenshot dir (default OUT_DIR/artifacts/screenshots)
  --target SCENE        last scene the drive must reach (default loading;
                        accepts planet|channel|room|waiting|loading|playing)
  --loading-tap KEY     tap KEY with SendInput on the first judged Loading
                        frame, then sample a fixed number of later frames
                        (x or escape; #611)
  --music-id ID         room music the host sets (default 757)
  --account NAME        guest account name in the server log (default tester)
  --server-log PATH     Memoryer log (default ~/memoryer-local/server.log)
  --host-user-index-id  host account (default 3); 0 disables the host bot
  --join-timeout S      seconds to wait for 0BBA after the row double-click
  --observe-waiting-seconds S
                        after a joined 0BBA, poll frames and wire for S
                        seconds without claiming a Waiting scene (cue leg)
  --cue-discover-seconds S
                        after a proven Waiting capture, inventory the room
                        affordances, probe the guest READY control, then queue
                        the host start command while polling frames and wire;
                        writes observation PNGs only, no Loading/Playing claim
  --host-start-delay S   host's automatic start delay after the guest joins
                        (default 20; the cue leg raises it so only the
                        explicit command can start the song)
  --no-host             drive without the host bot (room stage only)
"""

from __future__ import annotations

import argparse
import hashlib
import os
import re
import select
import struct
import subprocess
import sys
import tempfile
import threading
import time
import tty
from pathlib import Path
from typing import Callable, NamedTuple

import numpy as np
from PIL import Image

SCRIPT_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPT_DIR / "lib"))

from popup_state import (  # noqa: E402  (path set above for the in-repo query)
    NORMAL_MODE_NOTICE,
    ArrayFrameAdapter,
    aim as popup_aim,
    query_popup,
)

REPO_ROOT = SCRIPT_DIR.parent
CANVAS = (800, 600)

# Aim points, each with the evidence that placed it. Coordinates are native
# 800x600 canvas pixels (the Wine desktop is that size at the X screen's
# origin, so XTEST coordinates and canvas coordinates agree). Popup aims
# come from the definitions in lib/popup_state.py (#747); this drive owns
# no second copy of a popup face.
NORMAL_MODE_OK = popup_aim("normal-mode-ok")
AIMS = {
    "easy-emblem": (
        136,
        88,
        "docs/captures: planet-verify findings.md 'reopen: siclick (136,88)'; "
        "the H/EASY plate opens the Channel dialog",
    ),
    "fallback-ok": (
        NORMAL_MODE_OK.x,
        NORMAL_MODE_OK.y,
        NORMAL_MODE_OK.evidence,
    ),
    "channel-enter": (
        526,
        248,
        "docs/channel-fill.md: bnd-pinned enter face (502,236) 44x21 on row 0, "
        "centre (524,246); the live Wine aim (526,248) is the same face",
    ),
    "room-row-title": (
        100,
        100,
        "docs/wine-boot.md Attempt 13: the row TITLE bar is the hot zone "
        "(100,100 joins first try; the panel middle never emits 0BBA). "
        "The #240 leg saw no 0BBA from this aim, so hover-press verifies "
        "the hotspot from the exe's own highlight before pressing.",
    ),
    "normal-emblem": (
        255,
        88,
        "docs/captures: planet-verify findings.md 'NORMAL (255,88)' — the "
        "family switch forces a reconnect and a fresh channel list",
    ),
    "ready-pill": (
        680,
        143,
        "docs/wine-boot.md Attempt 11: the waiting-room READY pill sits at "
        "(680,143) and sends 4008",
    ),
    # #330 side scenes. Each aim was fired once in boot b1-explore on :260;
    # the cited frame is the resulting framebuffer capture (sha256 in the
    # aim string). Docs pin the control code and rect; the capture pins the
    # live coordinate. Existing AIMS strings above are unchanged.
    "option-gear": (
        729,
        580,
        "docs/planet.md OPTION gear rect (710,561)-(748,599); live "
        "~/scratch/side-scenes/b1-explore/explore/04-after-gear.png "
        "sha256=6d17a781e4d5e522da5ad72e62c26281ae0d7317b20bde9d7bad73421548043e",
    ),
    "exit-disc": (
        769,
        580,
        "docs/planet.md EXIT disc rect (750,561)-(788,599); live "
        "~/scratch/side-scenes/b1-explore/explore/08-after-exit-disc.png "
        "sha256=3dbcdf2f23c1069a9e7bc2e69cbc8aabc6cb4fa3f9ee343d98f1b4f2622e8553",
    ),
    "board-prime": (
        557,
        195,
        "live b1-explore/explore/02-after-x-557-195.png sha256="
        "5b38c0d05467e9280d6122f210899c97dd1946f158c86c41828aa0db439c3482; "
        "harmless board click that primes the canvas before the first control",
    ),
    "crash-cancel": (
        451,
        330,
        "live b1-explore/explore/no-board.png sha256="
        "24a76463e21dea812e230055a85ce0612816de6b048b9557ca5b17beef555d29; "
        "Cancel of the stale-dump crash report box",
    ),
    "crash-cancel-alt": (
        420,
        295,
        "docs/wine-boot.md Attempt 11: the same crash report Cancel sits at "
        "(420,295) when the box is centred higher",
    ),
    "room-musicshop": (
        350,
        16,
        "docs/hover.md IDC_BUTTON_SROOM_MUSICSHOP 0x13200037 rect "
        "317,2-384,31; live b1-explore/explore/h04-musicshop-long.png "
        "sha256=964be986ee1fa269306ad2115dfdb18efc1cc511e5dfa765e5845698bb8ee8aa",
    ),
    "room-myroom": (
        517,
        16,
        "docs/hover.md IDC_BUTTON_SROOM_MYROOM 0x13200009 rect 484,2-550,31; "
        "live b1-explore/explore/e01-myroom.png sha256="
        "0758c389ae49076f419a24e7d9e14a710808205c0b1a2dee84e661cbbc8d57eb",
    ),
    "room-firststep": (
        689,
        16,
        "docs/hover.md IDC_BUTTON_SROOM_FIRSTSTEP 0x13200032 rect 660,1-718,32; "
        "live b1-explore/explore/i03-firststep.png sha256="
        "2b1deb31a32de95df5b77520fd4f8a135f05c404820bf93e96852076b6c294ed",
    ),
    "room-messenger": (
        644,
        580,
        "docs/hover.md IDC_BUTTON_SROOM_MESSENGER 0x13200048 rect "
        "627,571-662,590; live b1-explore/explore/e04-messenger.png sha256="
        "946e503319b6fa18fcd28b2cf9230b9124b5177cc002567c07afac84631ad917",
    ),
    "options-exit": (
        472,
        532,
        "live b1-explore/explore/04-after-gear.png sha256="
        "6d17a781e4d5e522da5ad72e62c26281ae0d7317b20bde9d7bad73421548043e; "
        "Options dialog EXIT button (Escape is unreliable)",
    ),
    "side-dialog-ok": (
        400,
        368,
        "live b1-explore/explore/e04-messenger.png sha256="
        "946e503319b6fa18fcd28b2cf9230b9124b5177cc002567c07afac84631ad917; "
        "OK of the side-state MESSAGE popup",
    ),
    "side-back": (
        757,
        580,
        "live b1-explore/explore/h02-shop-back.png sha256="
        "118591bae1dc95b4a2c3dd3bbfeeb5fecea6a524c40eedb60168a1ba449ef170; "
        "BACK on MyRoom, Item Shop and Music Shop returns the room stage",
    ),
    "myroom-itemshop": (
        89,
        320,
        "live b1-explore/explore/f03-back-from-shop.png sha256="
        "9c898bfb357010d961eb3829fef738e5cb0e0f3ead83c285372b26ed8eb35b4b; "
        "MyRoom ITEM SHOP plate under the figure",
    ),
    "itemshop-cash-charge": (
        92,
        355,
        "live b1-explore/explore/g01-cash-charge.png sha256="
        "007e9ed7cb8d608f9bd877e65ebaf137d80c6be3593bdf0138e0ed09bc2265f2; "
        "Item Shop cash charge plate in the left panel",
    ),
}

# The exe swallows a READY click until the pill is live. e2-playing-qualified
# clicked ~1 s after 0BBA with no 4008; c1-start-cue/drive.log:52-63 pins the
# successful click and its C2S 4008 / S2C 4009 pair. Retry on a short cadence,
# but never queue the host start on an unconfirmed guest.
READY_RETRY_SECONDS = 3.0
READY_RETRY_WINDOW_SECONDS = 30.0
READY_CONFIRM_SECONDS = 20.0
JOIN_WIRE_OPCODE = 3002          # 0BBA, the wire clock's zero point
C2S_READY_OPCODE = 4008          # 0FA8, the guest's READY press
C2S_LOADING_OPCODE = 4012        # 0FAC, the guest's music-loaded confirm

# #620: outer wall brackets for the four static gate legs pinned in
# `docs/loading-wall-trace.md`. The drive sees wire frames and pixels, never
# the exe's function entries, so each bracket names the cue pair that bounds
# one leg. Brackets overlap by design; they are not summed into a gate span.
TIMING_FILE_NAME = "loading-gate-timing.tsv"
WIRE_CUE_POLL_SECONDS = 0.01
LOADING_GATE_BRACKETS: tuple[tuple[str, str, str], ...] = (
    ("validation", "gate_start", "wire:S2C:4011"),
    ("staging", "wire:S2C:4011", "wire:C2S:4012"),
    ("decrypt", "wire:S2C:4011", "frame:loading"),
    ("codec", "wire:C2S:4012", "frame:loading"),
)

# Probe boxes, measured from this leg's own live frames (the captures that
# fed them are cited in docs/captures/t240/findings.md).
MENU_BAND = (555, 595)          # dark navy MENU bar under the planet board
TAB_BAND = (50, 140)            # emblem/tab strip along the board's head
PLATE_BOX = (300, 160, 500, 185)  # channel dialog's grey title plate
# The blue message-box body and its floor live in lib/popup_state.py (#747).
ROW_BANNER_BOX = (40, 120, 330, 148)  # hosted row's green music banner
ROW_TITLE_BOX = (40, 85, 330, 120)    # title strip; hover highlight lands here

# Waiting-room signature, measured on build 9b4b0ea from the c1-waiting-observe
# pack: drive.log:36 and wire/room-stage.log:21-22 pin the frame to 0BBA/0BBB,
# and artifacts/screenshots/waiting-observe-001.png measures
# 0.615 / 0.298 / 0.681. The pack's room.png measures 0.000 / 0.032 / 0.273.
# All three boxes are needed: the room and waiting stages share the bright
# top strip that the older scene_label rule used as its room cue.
WAITING_GREEN_TOP_BOX = (570, 15, 780, 40)
WAITING_READY_PILL_BOX = (625, 125, 780, 165)
WAITING_SKILL_PANEL_BOX = (625, 190, 780, 420)
WAITING_GREEN_TOP_FRACTION = 0.35
WAITING_READY_PILL_FRACTION = 0.15
WAITING_SKILL_PANEL_FRACTION = 0.45

# Probe boxes for the #326 cue leg, read off c3-waiting-qualified's
# artifacts/screenshots/waiting.png (native 800x600 canvas). These name
# controls to inspect; they are NOT a scene classifier.
WAITING_AFFORDANCE_BOXES = {
    "settings_bar": (570, 15, 780, 40),
    "ready_pill": (625, 125, 780, 165),
    "team_grid": (635, 55, 775, 130),
    "skill_panel": (625, 190, 780, 355),
    "speed_panel": (625, 350, 780, 420),
    "song_slots": (610, 445, 790, 565),
    "back_button": (700, 570, 790, 598),
}
CASH_TITLE_BOX = (195, 5, 375, 45)   # Cash Charge dialog's blue title bar
CASH_TITLE_BLUE_FRACTION = 0.30

CUE_QUIET_SECONDS = 6.0     # watch the joined room before any stimulus
CUE_HOST_START_SECONDS = 14.0  # after the READY probe has been read

# Loading signature, measured on the c1-start-cue pack's own pixels:
# drive.log:63 pins the frame to the 4011/4012 start gate
# (wire/room-stage.log:28-31), and
# artifacts/screenshots/waiting-cue-012.png measures 0.284 / 0.278 / 54.0.
# The same boxes on planet measure 0.044 / 0.067 / 10.9; on channel
# 0.018 / 0.067 / 10.9. The old planet rule mislabelled this art.
LOADING_WARM_ART_BOX = (100, 100, 350, 500)   # song art's warm centre-left
LOADING_BADGE_BOX = (700, 410, 800, 490)      # white 3KEY VERSION badge
LOADING_LOGO_BOX = (700, 0, 800, 40)          # O2Jam logo at top right
LOADING_WARM_ART_FRACTION = 0.15
LOADING_BADGE_BRIGHT_FRACTION = 0.15
LOADING_LOGO_SATURATION = 30.0
LOADING_PROBE_TIMEOUT_SECONDS = 45.0
LOADING_PROBE_FPS = 10
# #611: count paints, not seconds, after the tapped Loading frame.
LOADING_INPUT_AFTER_FRAMES = 10
LOADING_INPUT_FRAME_TIMEOUT_SECONDS = 2.0
FRAME_BYTES = CANVAS[0] * CANVAS[1] * 3

# Provisional Playing boxes, taken from the lane/HUD geometry in
# docs/geometry-audit.md:31 and the native design reference
# ~/scratch/smoke-finish/05-playing-03.png (that frame is NOT exe evidence).
# The boot's own pack must name the measured pixels before this is cited.
PLAYING_LANE_BOX = (0, 0, 205, 520)
PLAYING_HUD_BOX = (200, 520, 800, 600)
# Measured on the restored solo Playing capture pack
# (~/scratch/rendered-oracle-restore/solo-stream2/, 200 exe frames at
# 20 fps): the highway lane box is 0.78-0.90 dark, while the HUD box
# has no blue panel -- its only blue is the small TIME fill, 0.0 early
# and 0.001-0.003 in play (0.085 at the GAME OVER overlay). The old
# 0.20 HUD threshold could never pass on this build. Other measured
# scenes sit below the lane cut (planet 0.61, channel 0.57, waiting
# 0.17, loading 0.13), so >0.70 keeps those out; >0.001 requires the
# TIME fill to have started.
PLAYING_LANE_DARK_FRACTION = 0.70
PLAYING_HUD_BLUE_FRACTION = 0.001
PLAYING_TIMEOUT_SECONDS = 90.0

SCENE_TARGETS = ["planet", "channel", "room", "waiting", "loading", "playing"]


class SideStep(NamedTuple):
    """One click, its settle time, and the scene its pixels must prove."""

    scene: str
    aim: str
    settle: float
    close_key: str = ""
    close_aim: str = ""


class SidePlan(NamedTuple):
    """A side-scene walk: whether it starts from the room stage and its steps."""

    needs_room: bool
    steps: tuple[SideStep, ...]
    prime_aim: str = ""


# #330 side scenes. Each coordinate is cited in AIMS; each guard threshold
# is measured on the boot-1 frame named there. A target's last step names
# the scene reported by scene-probe.sh and by the manifest.
SIDE_PLANS = {
    "options": SidePlan(False, (
        SideStep("options", "option-gear", 4.0, "escape"),
    ), "board-prime"),
    "quit-confirm": SidePlan(False, (
        SideStep("options", "option-gear", 4.0, "", "options-exit"),
        SideStep("quit-confirm", "exit-disc", 4.0),
    ), "board-prime"),
    "myroom": SidePlan(True, (
        SideStep("myroom", "room-myroom", 8.0),
    )),
    "itemshop": SidePlan(True, (
        SideStep("myroom", "room-myroom", 8.0),
        SideStep("itemshop", "myroom-itemshop", 12.0),
    )),
    "cash-charge": SidePlan(True, (
        SideStep("myroom", "room-myroom", 8.0),
        SideStep("messenger", "room-messenger", 8.0,
                 close_aim="side-dialog-ok"),
        SideStep("itemshop", "myroom-itemshop", 12.0),
        SideStep("cash-charge", "itemshop-cash-charge", 8.0),
    )),
    "musicshop": SidePlan(True, (
        SideStep("musicshop", "room-musicshop", 12.0),
    )),
    "tutorial": SidePlan(True, (
        SideStep("musicshop", "room-musicshop", 12.0, close_aim="side-back"),
        # Hold past the page-2 deadline (13 beats at BPM 100 scaled by
        # 192/(100*48/60)=2.4, plus 1.4 s lead: ~32.6 s, plus the tick's
        # 1000 ms latch) so the owned-sink tap records the post-page-2
        # segment; the entry-swap fingerprint reads that segment
        # (docs/audio-open-items-statics.md OPEN-3).
        SideStep("tutorial", "room-firststep", 48.0),
    )),
    "messenger": SidePlan(True, (
        SideStep("myroom", "room-myroom", 8.0),
        SideStep("messenger", "room-messenger", 8.0),
    )),
}
SIDE_TARGETS = tuple(SIDE_PLANS)

# (box, colour predicate, minimum share) measured on boot b1-explore.
# A click cue alone can mislabel a frozen frame; the guard refuses pixels
# that do not show the named screen. Classifiers are optional for #330, so
# these only gate the label, they do not claim a general scene classifier.
SIDE_SIGNATURES = {
    "options": ((240, 50, 480, 90), "orange", 0.40),
    "quit-confirm": ((250, 200, 400, 230), "green", 0.30),
    "myroom": ((100, 10, 200, 45), "green", 0.10),
    "itemshop": ((250, 70, 600, 350), "neutral_dark", 0.50),
    "cash-charge": ((220, 70, 600, 500), "uniform_panel", 0.80),
    "musicshop": ((250, 70, 600, 350), "blue", 0.40),
    "tutorial": ((320, 40, 720, 210), "white", 0.20),
    "messenger": ((260, 235, 530, 375), "blue", 0.70),
}

# Scene signatures, measured from this leg's own frames (captures cited in
# docs/captures/t240/findings.md). A capture is labelled only when its own
# pixels match; a stage that is not on screen is reported, never labelled.
BOARD_MENU_LUMA = 90.0      # board's navy MENU bar 53.9; room stage 101.4
BOARD_TAB_BRIGHT = 0.10     # board emblem strip 0.133
ROOM_TAB_BRIGHT = 0.55      # room stage 0.694-0.709
CHANNEL_PLATE_SAT = 6.0     # channel title plate 1.9; board promo area 30-61
CHANNEL_PLATE_LUMA = (100.0, 145.0)

# The signature selftest paints these plates on a neutral backdrop: a grey
# plate measures inside the channel gate, a coloured plate misses it.
SELFTEST_BACKDROP = (10, 10, 20)
SELFTEST_PLATE_COLORS = {
    "match": (120, 120, 120),
    "mismatch": (210, 30, 90),
}

# Wine component prompt, measured on the #1176 reference frame: a near-white
# panel at x=317..706, y=302..491 over a black virtual desktop. The panel box
# stays inside that area so text and buttons do not lower the white share.
WINE_PROMPT_PANEL_BOX = (330, 315, 695, 480)
WINE_PROMPT_BLACK_BOX = (50, 330, 250, 450)
WINE_PROMPT_PANEL_WHITE = 0.70
WINE_PROMPT_BLACK_BACKDROP = 0.90
PROBE_FAILURE_SHOT = "probe-failure.png"


def wine_component_prompt_is_up(frame: np.ndarray) -> bool:
    """True when this frame carries the Wine wine-mono install dialog."""
    left, top, right, bottom = WINE_PROMPT_PANEL_BOX
    panel = frame[top:bottom, left:right].mean(axis=2)
    black_left, black_top, black_right, black_bottom = WINE_PROMPT_BLACK_BOX
    backdrop = frame[black_top:black_bottom, black_left:black_right].mean(axis=2)
    return (float((panel > 220).mean()) > WINE_PROMPT_PANEL_WHITE and
            float((backdrop < 30).mean()) > WINE_PROMPT_BLACK_BACKDROP)


def stage_planet_failure_line(frame: np.ndarray, shot: str) -> str:
    """Name the blocker instead of blaming the scene for a covered client."""
    reason = ("wine component prompt present"
              if wine_component_prompt_is_up(frame) else "scene did not paint")
    return f"stage planet FAILED reason={reason} shot={shot}"


def green_top_fraction(frame: np.ndarray, box: tuple[int, int, int, int]) -> float:
    """Share of a box painted with the room-settings bar's green fill."""
    left, top, right, bottom = box
    red, green, blue = (frame[top:bottom, left:right, channel]
                        for channel in range(3))
    return float(((green > 130) & (green - red > 35) &
                  (green - blue > 15)).mean())


def orange_pill_fraction(frame: np.ndarray, box: tuple[int, int, int, int]) -> float:
    """Share of a box painted with the READY pill's orange fill."""
    left, top, right, bottom = box
    red, green, blue = (frame[top:bottom, left:right, channel]
                        for channel in range(3))
    return float(((red > 170) & (green > 80) & (green < 190) &
                  (blue < 120) & (red - blue > 80)).mean())


def box_color_observation(frame: np.ndarray,
                          box: tuple[int, int, int, int]) -> tuple[str, float]:
    """Mean RGB and bright-pixel share of one probed control box."""
    left, top, right, bottom = box
    pixels = frame[top:bottom, left:right]
    mean_rgb = tuple(float(value) for value in pixels.mean(axis=(0, 1)))
    bright = float((pixels.mean(axis=2) > 120).mean())
    text = "(" + ", ".join(f"{value:.0f}" for value in mean_rgb) + ")"
    return text, bright


def dark_fraction(frame: np.ndarray, box: tuple[int, int, int, int]) -> float:
    """Share of a box darker than the play highway's navy lane fill."""
    left, top, right, bottom = box
    pixels = frame[top:bottom, left:right]
    return float((pixels.mean(axis=2) < 60).mean())


def blue_fraction(frame: np.ndarray, box: tuple[int, int, int, int]) -> float:
    """Share of a box painted blue, as in the play HUD's gauge panel."""
    left, top, right, bottom = box
    red, green, blue = (frame[top:bottom, left:right, channel]
                        for channel in range(3))
    return float(((blue > red + 20) & (blue > green + 10)).mean())


def warm_art_fraction(frame: np.ndarray, box: tuple[int, int, int, int]) -> float:
    """Share of a box painted with the song art's warm ochre/skin tones."""
    left, top, right, bottom = box
    red, green, blue = (frame[top:bottom, left:right, channel]
                        for channel in range(3))
    warm = ((red > 120) & (red - blue > 25) &
            (green > 80) & (green - blue > 20))
    return float(warm.mean())


def mean_saturation(frame: np.ndarray, box: tuple[int, int, int, int]) -> float:
    """Mean per-pixel channel spread, high for the O2Jam logo's colours."""
    left, top, right, bottom = box
    pixels = frame[top:bottom, left:right]
    return float((pixels.max(axis=2) - pixels.min(axis=2)).mean())


def frame_loading_metrics(frame: np.ndarray) -> tuple[float, float, float]:
    """Warm art, bright badge and saturated logo shares of one frame."""
    badge = frame[LOADING_BADGE_BOX[1]:LOADING_BADGE_BOX[3],
                  LOADING_BADGE_BOX[0]:LOADING_BADGE_BOX[2]]
    return (
        warm_art_fraction(frame, LOADING_WARM_ART_BOX),
        float((badge.mean(axis=2) > 150).mean()),
        mean_saturation(frame, LOADING_LOGO_BOX),
    )


def loading_metrics_pass(metrics: tuple[float, float, float]) -> bool:
    """Whether one frame's measured pixels carry the Loading art."""
    warm, badge, logo = metrics
    return (warm > LOADING_WARM_ART_FRACTION
            and badge > LOADING_BADGE_BRIGHT_FRACTION
            and logo > LOADING_LOGO_SATURATION)


def region_fraction(frame: np.ndarray, box: tuple[int, int, int, int],
                    predicate: str) -> float:
    """Share of a box painted with one of the side-scene's signature colours."""
    left, top, right, bottom = box
    pixels = frame[top:bottom, left:right]
    red, green, blue = (pixels[:, :, index] for index in range(3))
    brightness = pixels.mean(axis=2)
    tests = {
        "orange": (red > 180) & (green > 100) & (green < 200) & (blue < 100),
        "green": (green > 150) & (green > red + 25) & (green > blue + 25),
        "blue": (blue > 110) & (blue > red + 50) & (blue > green + 20),
        "white": brightness > 220,
        "uniform_panel": (brightness > 220) | (brightness < 45),
        "dark": (brightness > 10) & (brightness < 45),
        "neutral_dark": (brightness > 20) & (brightness < 130) &
                        (abs(red - blue) < 25),
    }
    return float(tests[predicate].mean())


def waiting_affordance_lines(frames: Frames, log: SceneLog) -> None:
    """Inventory the controls visible in the joined room, without a claim."""
    frame = frames.last if frames.last is not None else frames.grab()
    for name, box in WAITING_AFFORDANCE_BOXES.items():
        mean_rgb, bright = box_color_observation(frame, box)
        coordinates = ",".join(str(value) for value in box)
        log.event(f"cue affordance {name} box={coordinates} "
                  f"mean_rgb={mean_rgb} bright={bright:.3f}")


def bright_panel_fraction(frame: np.ndarray, box: tuple[int, int, int, int]) -> float:
    """Share of a box brighter than the room stage's dark blue side panel."""
    left, top, right, bottom = box
    panel = frame[top:bottom, left:right].mean(axis=2)
    return float((panel > 120).mean())


class SceneLog:
    """Writes `frame N ... screen=<scene>` lines plus plain event lines."""

    def __init__(self, path: Path) -> None:
        self.handle = open(path, "w", buffering=1, encoding="utf-8")
        self.index = 0

    def event(self, message: str) -> None:
        line = f"{time.strftime('%H:%M:%S')} {message}"
        print(line, flush=True)
        self.handle.write(line + "\n")

    def scene(self, name: str, mean_luma: float, cue: str, shot: str) -> None:
        # The scene parsers (`run-manifest.sh write`, `scene-probe.sh`) key on
        # a line that STARTS with "frame ", so the clock goes last.
        self.index += 1
        line = (
            f"frame {self.index} screen={name} mean_luma={mean_luma:.1f} "
            f"cue={cue} shot={shot} t={time.strftime('%H:%M:%S')}"
        )
        print(line, flush=True)
        self.handle.write(line + "\n")


class Frames:
    """Framebuffer captures and the pixel probes built on them."""

    def __init__(self, display: str, work_dir: Path) -> None:
        self.display = display
        self.work_dir = work_dir
        self.work_dir.mkdir(parents=True, exist_ok=True)
        self.last: np.ndarray | None = None

    def grab(self) -> np.ndarray:
        target = self.work_dir / "probe.png"
        command = [
            "ffmpeg", "-hide_banner", "-loglevel", "error", "-y",
            "-f", "x11grab", "-video_size", f"{CANVAS[0]}x{CANVAS[1]}",
            "-i", f"{self.display}+0,0", "-frames:v", "1", str(target),
        ]
        subprocess.run(command, check=True, capture_output=True)
        self.last = np.asarray(Image.open(target).convert("RGB")).astype(np.int16)
        return self.last

    def capture(self, path: Path) -> float:
        frame = self.grab()
        Image.fromarray(frame.astype(np.uint8)).save(path, format="PNG")
        return float(frame.mean())

    def mean_luma(self) -> float:
        frame = self.last if self.last is not None else self.grab()
        luma = frame @ np.array([0.299, 0.587, 0.114])
        return float(luma.mean())

    def board_is_up(self) -> bool:
        frame = self.last if self.last is not None else self.grab()
        luma = frame @ np.array([0.299, 0.587, 0.114])
        menu = luma[MENU_BAND[0]:MENU_BAND[1], :]
        tabs = luma[TAB_BAND[0]:TAB_BAND[1], :]
        return bool(menu.mean() < 90 and (tabs > 100).mean() > 0.10)

    def popup_fraction(self) -> float:
        """Gated blue share (0..1), zero when the OK face is absent (#497)."""
        frame = self.last if self.last is not None else self.grab()
        return query_popup(
            NORMAL_MODE_NOTICE, ArrayFrameAdapter(frame)
        ).score

    def popup_is_up(self) -> bool:
        frame = self.last if self.last is not None else self.grab()
        return query_popup(NORMAL_MODE_NOTICE, ArrayFrameAdapter(frame)).is_up

    def playing_metrics(self) -> tuple[float, float]:
        """Dark-lane and blue-HUD shares for this frame."""
        frame = self.last if self.last is not None else self.grab()
        return (
            dark_fraction(frame, PLAYING_LANE_BOX),
            blue_fraction(frame, PLAYING_HUD_BOX),
        )

    def playing_is_up(self) -> bool:
        lane, hud = self.playing_metrics()
        return (lane > PLAYING_LANE_DARK_FRACTION
                and hud > PLAYING_HUD_BLUE_FRACTION)

    def loading_metrics(self) -> tuple[float, float, float]:
        """Warm art, bright badge and saturated logo fractions for this frame."""
        frame = self.last if self.last is not None else self.grab()
        return frame_loading_metrics(frame)

    def loading_is_up(self) -> bool:
        return loading_metrics_pass(self.loading_metrics())

    def waiting_metrics(self) -> tuple[float, float, float]:
        """Green bar, READY pill and side panel fractions for this frame."""
        frame = self.last if self.last is not None else self.grab()
        return (
            green_top_fraction(frame, WAITING_GREEN_TOP_BOX),
            orange_pill_fraction(frame, WAITING_READY_PILL_BOX),
            bright_panel_fraction(frame, WAITING_SKILL_PANEL_BOX),
        )

    def waiting_is_up(self) -> bool:
        green, orange, bright = self.waiting_metrics()
        return (green > WAITING_GREEN_TOP_FRACTION
                and orange > WAITING_READY_PILL_FRACTION
                and bright > WAITING_SKILL_PANEL_FRACTION)

    def scene_label(self) -> str:
        """Which scene these pixels are, by this leg's own signatures."""
        frame = self.last if self.last is not None else self.grab()
        luma = frame @ np.array([0.299, 0.587, 0.114])
        menu = float(luma[MENU_BAND[0]:MENU_BAND[1], :].mean())
        tabs = float((luma[TAB_BAND[0]:TAB_BAND[1], :] > 100).mean())
        left, top, right, bottom = PLATE_BOX
        plate = frame[top:bottom, left:right]
        plate_luma = float(plate.mean())
        plate_sat = float((plate.max(axis=2) - plate.min(axis=2)).mean())
        if self.playing_is_up():
            return "playing"
        if self.loading_is_up():
            return "loading"
        if self.waiting_is_up():
            return "waiting"
        if menu > BOARD_MENU_LUMA and tabs > ROOM_TAB_BRIGHT:
            return "room"
        if menu <= BOARD_MENU_LUMA:
            if plate_sat < CHANNEL_PLATE_SAT and (
                CHANNEL_PLATE_LUMA[0] <= plate_luma <= CHANNEL_PLATE_LUMA[1]
            ):
                return "channel"
            if tabs > BOARD_TAB_BRIGHT:
                return "planet"
        return "unknown"

    def row_painted(self) -> bool:
        frame = self.last if self.last is not None else self.grab()
        left, top, right, bottom = ROW_BANNER_BOX
        box = frame[top:bottom, left:right]
        red, green, blue = box[:, :, 0], box[:, :, 1], box[:, :, 2]
        banner = (green > 110) & (green - blue > 25) & (green - red > 15)
        return bool(banner.mean() > 0.04)

    def row_highlight_delta(self, rest: np.ndarray) -> float:
        """Mean absolute pixel change in the title strip after the X warp."""
        frame = self.last if self.last is not None else self.grab()
        left, top, right, bottom = ROW_TITLE_BOX
        changed = np.abs(frame[top:bottom, left:right] -
                         rest[top:bottom, left:right])
        return float(changed.mean())

    def side_guard_fraction(self, name: str) -> float:
        """Measured signature share for one #330 side scene."""
        box, predicate, _ = SIDE_SIGNATURES[name]
        frame = self.last if self.last is not None else self.grab()
        return region_fraction(frame, box, predicate)

    def cash_title_is_up(self) -> bool:
        """The billing web view is blank in both states; its title is not."""
        frame = self.last if self.last is not None else self.grab()
        return region_fraction(frame, CASH_TITLE_BOX, "blue") > \
            CASH_TITLE_BLUE_FRACTION

    def side_scene_is_up(self, name: str) -> bool:
        _, _, minimum = SIDE_SIGNATURES[name]
        if self.side_guard_fraction(name) <= minimum:
            return False
        if name == "cash-charge":
            return self.cash_title_is_up()
        return True

    def crash_report_is_up(self) -> bool:
        """Stale-dump report box: blue title bar over a light grey body."""
        frame = self.last if self.last is not None else self.grab()
        title = frame[250, 400]
        body = frame[290, 400]
        return bool(title[2] > 200 and title[1] > 100 and title[0] < 100
                    and body.mean() > 230)


class WireTapLog:
    """Read-only view of the run's pass-through wire tap.

    The writer lives in `wine-room-host.py --wire-tap`. A downstream 2005
    line is the room-created event whose arrival opens the row-paint window;
    counting it here ties each pixel probe to a wire event in drive.log.
    """

    ROOM_CREATED = 2005
    BOUNDARY_OPCODES = (
        (1004, "03EC"), (2005, "2005"), (2010, "07DA"),
        (2024, "07E8"), (3002, "0BBA"), (65520, "FFF0"),
    )

    def __init__(self, path: Path) -> None:
        self.path = path
        self.offset = 0
        self.room_created_count = 0
        self.events: list[tuple[float, str, int]] = []

    def take(self) -> list[str]:
        if not self.path.is_file():
            return []
        with open(self.path, "rb") as handle:
            handle.seek(self.offset)
            text = handle.read().decode("utf-8", "replace")
            self.offset = handle.tell()
        fresh = []
        for line in text.splitlines():
            seconds = wire_seconds(line)
            match = WIRE_OPCODE.search(line)
            if seconds is not None and match is not None:
                self.events.append((seconds, match.group(1), int(match.group(2))))
            if "S2C" in line and f"opcode={self.ROOM_CREATED} " in line:
                self.room_created_count += 1
                fresh.append(line)
        return fresh

    def note(self, log: SceneLog, label: str) -> None:
        events = self.take()
        first = f" first={events[0]}" if events else ""
        log.event(f"wire {label} S2C 2005 count={self.room_created_count}{first}")

    def opcodes_since(self, opcode: int) -> list[str]:
        """Name every frame from the first matching opcode, in wire order."""
        self.take()
        start = next(
            (seconds for seconds, direction, value in self.events
             if direction == "C2S" and value == opcode),
            None,
        )
        if start is None:
            return []
        return [
            f"{direction}:{value}@+{seconds - start:.1f}s"
            for seconds, direction, value in self.events
            if seconds >= start
        ]

    def saw(self, opcode: int) -> bool:
        """Whether the tap has logged this opcode in either direction."""
        self.take()
        return any(value == opcode for _, _, value in self.events)

    def saw_direction(self, direction: str, opcode: int) -> bool:
        """Whether the tap has logged this opcode from one side of the pair."""
        self.take()
        return any(direction == side and opcode == value
                   for _, side, value in self.events)

    def note_boundaries(self, log: SceneLog, label: str) -> None:
        """Log the frame timeline since 03EC at one exe-visible boundary."""
        self.take()
        if not self.events:
            log.event(f"wire boundary {label} no frames")
            return
        channel_enter = next(
            (seconds for seconds, direction, opcode in self.events
             if direction == "C2S" and opcode == 1004),
            self.events[0][0],
        )
        markers = []
        for opcode, name in self.BOUNDARY_OPCODES:
            seen = next(
                (seconds for seconds, _, value in self.events if value == opcode),
                None,
            )
            if seen is not None:
                markers.append(f"{name}@+{seen - channel_enter:.1f}s")
        last = self.events[-1]
        c2s = sum(1 for _, direction, _ in self.events if direction == "C2S")
        s2c = len(self.events) - c2s
        log.event(
            f"wire boundary {label} {' '.join(markers)} "
            f"last={last[1]}:{last[2]}@+{last[0] - channel_enter:.1f}s "
            f"frames=C2S:{c2s}/S2C:{s2c}"
        )


class WireCueWatch:
    """Stamp wire cue arrivals on the monotonic clock, read-only.

    This observer owns its own file offset, so the drive's `WireTapLog` keeps
    its own cursor. It never writes to the tap or changes a stimulus.
    """

    def __init__(self, path: Path, opcodes: tuple[int, ...],
                 mark: Callable[[str, int], None]) -> None:
        self.path = path
        self.opcodes = set(opcodes)
        self.mark = mark
        self.offset = 0
        self.finished = threading.Event()
        self.started = False
        self.thread = threading.Thread(
            target=self._poll, daemon=True, name="loading-wire-cue-watch")

    def start(self) -> None:
        if not self.started:
            try:
                self.offset = self.path.stat().st_size
            except OSError:
                self.offset = 0
            self.thread.start()
            self.started = True

    def stop(self) -> None:
        if not self.started:
            return
        self.finished.set()
        self.thread.join(timeout=2.0)
        self._read_new_lines()

    def _poll(self) -> None:
        while not self.finished.is_set():
            self._read_new_lines()
            self.finished.wait(WIRE_CUE_POLL_SECONDS)

    def _read_new_lines(self) -> None:
        try:
            with self.path.open("rb") as handle:
                handle.seek(self.offset)
                chunk = handle.read()
                self.offset = handle.tell()
        except OSError:
            return
        for line in chunk.splitlines():
            match = WIRE_OPCODE.search(line.decode("utf-8", "replace"))
            if match is None:
                continue
            direction, opcode_text = match.groups()
            if int(opcode_text) in self.opcodes:
                self.mark(f"wire:{direction}:{opcode_text}",
                          time.monotonic_ns())


WIRE_MASH_HOLD_MS = 40
WIRE_MASH_CUE_WIRE = b"C2S opcode=4014 "
WIRE_MASH_CUE_DEFAULT_TIMEOUT_SECONDS = 120.0


# Lane name -> DIK code, the pinned runtime key table (claims B37;
# poster FUN_00544b50 file 0x144b50, batch ev_3b04ec0e...).
LANE_DIKS = {"s": 0x1F, "d": 0x20, "f": 0x21, "space": 0x39,
             "j": 0x24, "k": 0x25, "l": 0x26}
# First 4014 tick -> song-start latch lead-in. Pinned statically
# 2026-12-12 (docs/di-interposer.md, latch-timing lane): the song
# starter stamps the song-start word with timeGetTime() in the same
# Playing tick whose phase arm sends the first 4014, and the
# dispatcher re-latches that word at the first frame at least
# 2000 ms later. Chart zero is the latch, so the feed epoch is
# that latch time plus this 2000 ms.
DI_FEED_LEAD_IN_MS = 2000
# Starter-anchored epoch (2026-12-12): the cue receipt lags the
# in-tick starter stamp by a boot-varying relay/detection gap
# (403-488 ms across the clock/relay/receipt boots), which puts
# cue-anchored taps outside the 6/18/25 ms judge tiers. The
# spawner therefore reads the starter stamp (+0x834, CLOCK chain)
# at the cue and converts it to unix ms with the same-boot DLL
# clock offset, so the epoch is starter_implied + lead-in. The
# cue + lead-in form survives only as the fallback when that
# read is unavailable.
DI_FIRST_STAMP_RE = re.compile(
    r"feed first stamp_ms=(\d+) target_ms=(\d+) now_ms=(\d+)")
DI_CLOCK_ANCHOR_RE = re.compile(
    r"feed clock anchor stamp_ms=(\d+) now_ms=(\d+)")
DI_CLOCK_SINK = 0x56E170  # dispatcher sink word at G+0xa14


def parse_di_clock_offset_ms(load_log_text: str) -> int | None:
    """Unix-ms minus multimedia-ms offset from one DLL clock pair.

    The first-stamp line stamps an enqueued entry at target_ms
    (unix) with timeGetTime() + target - now, so the offset is
    target_ms - stamp_ms in integer ms. That line exists only
    after the first entry enqueues, by when the feed epoch must
    already be written, so the DLL also logs a boot-time anchor
    pair read back to back at DirectInputCreateA (offset =
    now_ms - stamp_ms). The exact first-stamp form is preferred
    when present. None when the log carries neither pair.
    """
    match = DI_FIRST_STAMP_RE.search(load_log_text)
    if match is not None:
        return int(match.group(2)) - int(match.group(1))
    match = DI_CLOCK_ANCHOR_RE.search(load_log_text)
    if match is not None:
        return int(match.group(2)) - int(match.group(1))
    return None


def di_feed_epoch_ms(cue_unix_ms: int, starter_stamp_ms: int | None,
                     clock_offset_ms: int | None) -> tuple[int, str]:
    """Feed epoch (chart zero in unix ms) and the path taken.

    Starter path: starter_implied_unix = starter_stamp_ms +
    clock_offset_ms, epoch = starter_implied + lead-in (the
    dispatcher re-latches the song-start word 2000 ms after the
    starter stamp). Fallback: cue receipt + lead-in, used only
    when the starter stamp or its clock offset is unavailable.
    """
    if starter_stamp_ms is not None and clock_offset_ms is not None:
        return starter_stamp_ms + clock_offset_ms + DI_FEED_LEAD_IN_MS, "starter"
    return cue_unix_ms + DI_FEED_LEAD_IN_MS, "cue-fallback"


_WDB_DATA_LINE = re.compile(r"^\s*(?:0x)?([0-9a-fA-F]{4,16})\b[^:]*:\s+(.*)$")
_WDB_WORD = re.compile(r"(?<![0-9a-fA-F])([0-9a-fA-F]{8})(?![0-9a-fA-F])")
_WDB_ANSI = re.compile(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b\][^\x07]*\x07")


def _wdb_words_at(text: str, addr: int, count: int) -> list[int] | None:
    """x-read words at addr from winedbg output (last line wins,
    so a cumulative attach buffer is safe to re-parse)."""
    found: dict[int, list[int]] = {}
    for line in _WDB_ANSI.sub("", text).splitlines():
        if "Invalid address" in line:
            continue
        match = _WDB_DATA_LINE.match(line)
        if match is None:
            continue
        try:
            printed = int(match.group(1), 16)
        except ValueError:
            continue
        vals = [int(tok, 16) for tok in _WDB_WORD.findall(match.group(2))]
        if vals:
            found[printed] = vals
    out: list[int] = []
    cursor = addr
    while len(out) < count:
        vals = found.get(cursor)
        if not vals:
            return None
        out.extend(vals)
        cursor += 4 * len(vals)
    return out[:count]


class _StarterAttach:
    """Fast winedbg attach for the starter stamp (5 ms prompt poll).

    One stop holding only the CLOCK chain reads (see
    _read_starter_stamp_ms), then quit-detach (never cont). The
    stop must finish inside the starter-to-latch window or the
    latch shifts to the detach frame, so prompts are polled at
    5 ms instead of rig-stopped-cycles' 250 ms wait.
    """

    def __init__(self, wpid: int, env: dict) -> None:
        self.wpid = wpid
        self.env = env
        self._chunks: list[bytes] = []
        self._proc = None
        self._fd: int | None = None
        self.ok = False

    def text(self) -> str:
        return b"".join(self._chunks).decode("utf-8", "replace")

    def _wait_prompt(self, base: int, timeout: float = 5.0) -> bool:
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            if self.text().count("Wine-dbg>") > base:
                return True
            time.sleep(0.005)
        return False

    def __enter__(self) -> "_StarterAttach":
        master_fd, slave_fd = os.openpty()
        tty.setraw(slave_fd)
        self._fd = master_fd
        self._proc = subprocess.Popen(
            ["winedbg", str(self.wpid)], stdin=slave_fd,
            stdout=slave_fd, stderr=subprocess.STDOUT, env=self.env)
        os.close(slave_fd)

        def pump() -> None:
            while True:
                try:
                    chunk = os.read(master_fd, 4096)
                except OSError:
                    break
                if not chunk:
                    break
                self._chunks.append(chunk)

        threading.Thread(target=pump, daemon=True).start()
        self.ok = self._wait_prompt(0, timeout=10.0) \
            and "Can't attach" not in self.text()
        return self

    def __exit__(self, *exc: object) -> bool:
        if self._fd is not None and self.ok:
            try:
                os.write(self._fd, b"quit\r")
            except OSError:
                pass
        if self._proc is not None:
            try:
                self._proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                self._proc.terminate()
                try:
                    self._proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    pass
        return False

    def read(self, addr: int, count_words: int = 4) -> list[int] | None:
        assert self._fd is not None
        base = self.text().count("Wine-dbg>")
        os.write(self._fd, f"x/{count_words}x 0x{addr:x}\r".encode())
        if not self._wait_prompt(base):
            return None
        return _wdb_words_at(self.text(), addr, count_words)


def _find_wine_pid(env: dict, attempts: int = 15) -> int | None:
    """Wine PID (never the unix pid) from `wine tasklist`, as in
    rig-stopped-cycles.find_wpid."""
    for _ in range(attempts):
        try:
            out = subprocess.run(["wine", "tasklist"], env=env,
                                 capture_output=True, text=True,
                                 timeout=10).stdout
        except Exception:
            out = ""
        for line in out.splitlines():
            parts = line.split()
            if len(parts) >= 2 and parts[0] == "OTwo.exe" \
                    and parts[1].isdigit():
                return int(parts[1])
        time.sleep(0.2)
    return None


def _read_starter_stamp_ms(env: dict) -> int | None:
    """Starter stamp [G+0x834] at the first-4014 stop, CLOCK-validated.

    Chain and validators are the arms2/clock1 pattern: P =
    [0x762b44], S = [P+0xf6c], O = [S+0x620], G = O+0x134;
    back-pointer [G+0x824] == O, sink [G+0xa14] == 0x56e170,
    play [G+0x828] == 2 and lead [G+0x840] != 0 (pre-latch, so
    [G+0x834] still holds the starter stamp, not the latched
    reading). Any failure returns None so the spawner falls
    back to cue + lead-in.
    """
    wpid = _find_wine_pid(env)
    if not wpid:
        return None
    with _StarterAttach(wpid, env) as session:
        if not session.ok:
            return None
        p_vals = session.read(0x762B44)
        P = p_vals[0] if p_vals else None
        if not P:
            return None
        s_vals = session.read(P + 0xF6C)
        S = s_vals[0] if s_vals else None
        if not S:
            return None
        o_vals = session.read(S + 0x620)
        O = o_vals[0] if o_vals else None
        if not O:
            return None
        G = O + 0x134
        cluster = session.read(G + 0x820, count_words=12)
        sink_vals = session.read(G + 0xA14)
    if not cluster or len(cluster) < 12 or not sink_vals:
        return None
    backptr, play, start, lead = (cluster[1], cluster[2],
                                  cluster[5], cluster[8])
    if backptr != O or sink_vals[0] != DI_CLOCK_SINK or play != 2 \
            or lead == 0 or not start:
        return None
    return start


def encode_di_feed(entries) -> bytes:
    """Binary feed for tools/di-interposer, byte-compatible with the
    Rust encoder in crates/di-interposer (16-byte header `O2DI1701`,
    version 1, count; 16-byte records: u64 Unix-ms target, u32
    DIK|pressed<<8, u32 reserved). Seam-pinned against the Rust
    fixture's first record in test_wine_scene_wire_mash.py."""
    out = bytearray(b"O2DI1701")
    out += struct.pack("<II", 1, len(entries))
    for target_ms, dik, pressed in entries:
        out += struct.pack("<QI", target_ms,
                           dik | (int(pressed) << 8))
        out += struct.pack("<I", 0)
    return bytes(out)


def di_rotation_entries(names: str, interval_ms: int, count: int,
                        hold_ms: int, epoch_ms: int):
    """Press/release pairs for the rotation on the chart clock.

    Chart time zero maps to epoch_ms (the starter-implied latch
    unix, or the first-4014 cue fallback, plus DI_FEED_LEAD_IN_MS);
    tap k presses rotation[k] at
    k*(interval+hold) and releases hold_ms later, mirroring the
    WireMashArm period the XTEST/SendInput arms use.
    """
    rotation = [LANE_DIKS[name.strip()] for name in names.split(",")]
    period_ms = interval_ms + hold_ms
    entries = []
    for tap in range(count):
        dik = rotation[tap % len(rotation)]
        press_ms = epoch_ms + tap * period_ms
        entries.append((press_ms, dik, True))
        entries.append((press_ms + hold_ms, dik, False))
    entries.sort(key=lambda entry: (entry[0], not entry[2]))
    return entries


def parse_di_chart_schedule(text: str):
    """Parse `<song_ms>:<dik>[@<hold_ms>][,...]` groups (the Rust
    di-chart-schedule output) into (ms, [(dik, hold_ms | None),
    ...]) rows; a stroke without `@<hold_ms>` is a tap.

    Blank lines and `#` comments are skipped. A DIK repeated in one
    group collapses to one press (first stroke wins), mirroring the
    generator; invalid lines raise ValueError naming the line, so a
    malformed schedule fails the cue write instead of feeding
    silently wrong onsets.
    """
    groups = []
    for line_number, raw in enumerate(text.splitlines(), start=1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        ms_text, separator, dik_text = line.partition(":")
        if not separator:
            raise ValueError(f"schedule line {line_number}: expected '<ms>:<dik>'")
        try:
            ms = int(ms_text)
            strokes = []
            for code in dik_text.split(","):
                dik_text_part, at, hold_text = code.partition("@")
                dik = int(dik_text_part, 16)
                hold_ms = int(hold_text) if at else None
                strokes.append((dik, hold_ms))
        except ValueError as error:
            raise ValueError(
                f"schedule line {line_number}: invalid onset '{line}'") from error
        if ms < 0 or not strokes or any(
                dik == 0 or dik & 0x80 or (hold is not None and hold < 0)
                for dik, hold in strokes):
            raise ValueError(f"schedule line {line_number}: invalid onset '{line}'")
        deduped = []
        for stroke in strokes:
            if stroke[0] not in [dik for dik, _hold in deduped]:
                deduped.append(stroke)
        groups.append((ms, deduped))
    if not groups:
        raise ValueError("schedule has no onset groups")
    return groups


def di_chart_entries(schedule_text: str, epoch_ms: int, hold_ms: int):
    """Press/release pairs at exact chart onsets on the chart clock.

    Chart time zero maps to epoch_ms (starter-implied latch unix
    or the first-4014 cue fallback, plus DI_FEED_LEAD_IN_MS, as
    for the rotation feed). A stroke with an explicit `@<hold_ms>`
    span releases that many milliseconds after its press (a
    long-note head held to its tail onset); a bare stroke releases
    after the fallback hold_ms. Entries sort by
    target with a release before a press at the same millisecond:
    the exe's edge-triggered poster drops a press that arrives
    while the lane still reads pressed, so a same-lane head exactly
    one hold after the previous head must see the release first.
    """
    entries = []
    for ms, strokes in parse_di_chart_schedule(schedule_text):
        for dik, stroke_hold_ms in strokes:
            # A long-note head releases at its tail onset (its
            # explicit span); a bare tap uses the fallback hold.
            release_ms = epoch_ms + ms + (
                hold_ms if stroke_hold_ms is None else stroke_hold_ms)
            entries.append((epoch_ms + ms, dik, True))
            entries.append((release_ms, dik, False))
    entries.sort(key=lambda entry: (entry[0], entry[2]))
    return entries


def _di_feed_spawner(injector: Input, attach: Path,
                     chart_schedule: Path | None = None,
                     starter_reader=None):
    """WireMashArm spawner writing the interposer feed on the cue.

    The staged dinput.dll (rig-wine-run.sh --di-interposer) polls
    DI_INTERPOSER_SCHEDULE for this file after boot; the atomic
    replace keeps a half-written feed out of its retrying loader.
    Epoch is the starter-implied latch time (starter stamp from a
    CLOCK-validated winedbg read at the cue, converted with the
    same-boot DLL clock offset, plus the lead-in); the cue +
    lead-in form is used only when that read is unavailable, and
    the wrote line logs which path was taken. So dwTimeStamp
    (target - first entry) tracks chart time for the buffered
    branch in FUN_00544ca0 that forwards record timestamps.
    starter_reader is injectable for the seam tests; the default
    reads the live exe and is reached only when the load log
    carries a clock pair.

    With chart_schedule set, the feed is built from that pinned
    note-head schedule (di-chart-schedule output) and the rotation
    arguments are ignored except hold_ms; the lane-key argument
    then only arms the cue wait. The DLL side is unchanged: the
    poll-driven load and the timeGetTime() stamp form stay as
    pinned in docs/di-interposer.md.
    """
    feed_path = attach / "di-feed" / "feed.bin"

    def spawn(names: str, interval_ms: int, count: int, hold_ms: int,
              scancode: bool = False, focus: bool = False) -> bool:
        cue_unix_ms = int(time.time() * 1000)
        source = "rotation"
        groups = 0
        schedule_text = None
        try:
            if chart_schedule is not None:
                schedule_text = chart_schedule.read_text(encoding="utf-8")
                groups = len(parse_di_chart_schedule(schedule_text))
                source = f"chart:{chart_schedule}"
        except (OSError, ValueError) as error:
            injector.log.event(f"inject di-feed FAILED source={source} "
                               f"chart={chart_schedule} error={error}")
            return False
        # Starter epoch: parse the same-boot clock offset first
        # (fail fast to the fallback without freezing the exe),
        # then the CLOCK-validated [+0x834] read at the cue.
        clock_offset_ms = None
        try:
            clock_offset_ms = parse_di_clock_offset_ms(
                (attach / "di-interposer" / "load.log").read_text(
                    encoding="utf-8", errors="replace"))
        except OSError:
            clock_offset_ms = None
        starter_stamp_ms = None
        if clock_offset_ms is not None:
            reader = starter_reader
            if reader is None:
                attach_env = dict(injector.env)
                attach_env.setdefault("DISPLAY", injector.display)
                reader = lambda: _read_starter_stamp_ms(attach_env)
            try:
                starter_stamp_ms = reader()
            except Exception as error:
                # The feed write must not die with the read.
                injector.log.event(
                    f"inject di-feed starter read FAILED "
                    f"error={error!r} epoch_source=cue-fallback")
                starter_stamp_ms = None
            if starter_stamp_ms is None:
                injector.log.event(
                    "inject di-feed starter read FAILED "
                    "reason=attach/chain read unavailable "
                    "epoch_source=cue-fallback")
        epoch_ms, epoch_source = di_feed_epoch_ms(
            cue_unix_ms, starter_stamp_ms, clock_offset_ms)
        starter_implied = None
        if starter_stamp_ms is not None and clock_offset_ms is not None:
            starter_implied = starter_stamp_ms + clock_offset_ms
        try:
            if chart_schedule is not None:
                entries = di_chart_entries(schedule_text, epoch_ms,
                                           hold_ms)
            else:
                entries = di_rotation_entries(names, interval_ms, count,
                                              hold_ms, epoch_ms)
        except (OSError, ValueError) as error:
            injector.log.event(f"inject di-feed FAILED source={source} "
                               f"chart={chart_schedule} error={error}")
            return False
        feed_path.parent.mkdir(parents=True, exist_ok=True)
        tmp_path = feed_path.with_suffix(".tmp")
        tmp_path.write_bytes(encode_di_feed(entries))
        os.replace(tmp_path, feed_path)
        injector.log.event(
            f"inject di-feed wrote {feed_path} epoch_ms={epoch_ms} "
            f"epoch_source={epoch_source} "
            f"starter_stamp_ms={starter_stamp_ms} "
            f"clock_offset_ms={clock_offset_ms} "
            f"starter_implied_unix_ms={starter_implied} "
            f"lead_in_ms={DI_FEED_LEAD_IN_MS} entries={len(entries)} "
            f"names={names} hold_ms={hold_ms} scancode={int(scancode)} "
            f"focus={int(focus)} source={source} groups={groups}")
        return True

    return spawn


class WireMashArm(threading.Thread):
    """Tap lane keys from the first 4014 wire tick, not a pixel label.

    The pixel-labelled Playing capture sits behind the Loading pixel
    gate, which a song whose Loading badge box misses never passes
    (docs/captures/783596-rig-legs.md Leg 2): the old mash arm behind
    that capture therefore never ran for o2ma147. This arm owns its
    own offsets on the wire tap (and, as a fallback cue, the server
    log's 0FAE line for this account), fires ONE helper process that
    taps the rotation itself, and logs the cue's monotonic stamp so
    the pack's audio can be aligned to chart time afterwards.

    Live caller chain: drive (after the Waiting capture, before
    arm_start_gate) -> WireMashArm.start -> _poll_cue -> spawn;
    drive's finally -> finish (join while the client is still up).
    The spawner is injected so the seam test can fire it without Wine.
    """

    def __init__(self, wire_path: Path, server_log_path: Path,
                 account: str, names: str, delay_seconds: float,
                 interval_ms: int, seconds: float, log: SceneLog,
                 spawn: Callable[[str, int, int, int, bool, bool], bool],
                 cue_timeout_seconds: float =
                 WIRE_MASH_CUE_DEFAULT_TIMEOUT_SECONDS,
                 hold_ms: int = WIRE_MASH_HOLD_MS,
                 scancode: bool = False,
                 focus: bool = False) -> None:
        super().__init__(daemon=True, name="wire-mash-arm")
        self.wire_path = wire_path
        self.server_log_path = server_log_path
        self.account = account.encode()
        self.names = names
        self.delay_seconds = delay_seconds
        self.interval_ms = interval_ms
        self.seconds = seconds
        self.log = log
        self.spawn = spawn
        self.cue_timeout_seconds = cue_timeout_seconds
        self.hold_ms = hold_ms
        self.scancode = scancode
        self.focus = focus
        self.stop_event = threading.Event()
        self.lock = threading.Lock()
        self.fired = False
        self.cue: str | None = None
        # Unix-ms stamp taken when the poll first sees the 4014 cue,
        # beside the feed trigger: the pack compares it against the
        # starter-implied unix and the feed origin_ms of the same boot.
        self.cue_unix_ms: int | None = None
        self.result: bool | None = None
        self.offsets: dict[Path, int] = {}

    @property
    def tap_count(self) -> int:
        """Taps that fit the requested span at hold+interval period."""
        period_ms = self.interval_ms + self.hold_ms
        return max(1, int(self.seconds * 1000 / period_ms))

    def _seek_to_end(self) -> None:
        for path in (self.wire_path, self.server_log_path):
            try:
                self.offsets[path] = path.stat().st_size
            except OSError:
                self.offsets[path] = 0

    def _scan_new(self, path: Path, needle: bytes) -> bool:
        try:
            with path.open("rb") as handle:
                handle.seek(self.offsets.get(path, 0))
                chunk = handle.read()
                self.offsets[path] = handle.tell()
        except OSError:
            return False
        return needle in chunk

    def _scan_server_log(self) -> bool:
        """0FAE (4014) on a line naming this account, ANSI-safe."""
        try:
            with self.server_log_path.open("rb") as handle:
                handle.seek(self.offsets.get(self.server_log_path, 0))
                chunk = handle.read()
                self.offsets[self.server_log_path] = handle.tell()
        except OSError:
            return False
        for line in chunk.splitlines():
            if b"0FAE" in line and self.account in line:
                return True
        return False

    def _poll_cue(self) -> str | None:
        deadline = time.monotonic() + self.cue_timeout_seconds
        while time.monotonic() < deadline:
            if self.stop_event.is_set():
                return None
            if self._scan_new(self.wire_path, WIRE_MASH_CUE_WIRE):
                return "wire:C2S:4014"
            if self._scan_server_log():
                return "server:0FAE"
            self.stop_event.wait(WIRE_CUE_POLL_SECONDS)
        return None

    def run(self) -> None:
        self._seek_to_end()
        cue = self._poll_cue()
        if cue is None:
            return
        mono_ns = time.monotonic_ns()
        cue_unix_ms = int(time.time() * 1000)
        with self.lock:
            self.cue = cue
            self.cue_unix_ms = cue_unix_ms
            self.fired = True
        self.log.event(
            f"wire mash first 4014 cue={cue} "
            f"receipt_unix_ms={cue_unix_ms} "
            f"mono_ns={mono_ns} "
            f"names={self.names} delay_s={self.delay_seconds:.1f} "
            f"interval_ms={self.interval_ms} hold_ms={self.hold_ms} "
            f"scancode={1 if self.scancode else 0} "
            f"focus={1 if self.focus else 0} taps={self.tap_count}")
        if self.delay_seconds > 0 and self.stop_event.wait(
                self.delay_seconds):
            return
        self.result = self.spawn(self.names, self.interval_ms,
                                 self.tap_count, self.hold_ms,
                                 self.scancode, self.focus)

    def finish(self) -> None:
        """Join with the drive still running; never leave taps behind.

        Unfired (no cue before the drive ended): stop the poll and say
        so. Fired: wait out the tap train plus helper startup slack so
        every tap lands while the client is still booted."""
        with self.lock:
            fired = self.fired
        if not fired:
            self.stop_event.set()
            self.join(timeout=5.0)
            self.log.event(
                "wire mash FAILED reason=no first 4014 cue before "
                "drive end")
            return
        budget = self.delay_seconds + self.seconds + 120.0
        self.join(timeout=budget)
        state = "done" if self.result else "failed"
        self.log.event(f"wire mash {state} cue={self.cue}")


class LoadingGateTiming:
    """Record monotonic wall brackets for the four static gate legs (#620).

    Live caller chain: rig-wine-run.sh phase_drive -> wine-scene.py drive ->
    arm_start_gate -> host.command; WireCueWatch -> mark;
    LoadingFrameWatch.accept -> mark; drive -> write.
    Missing or inverted cues stay blank: no duration is invented.
    """

    def __init__(self, path: Path, wire_path: Path) -> None:
        self.path = path
        self.cues: dict[str, int] = {}
        self.lock = threading.Lock()
        self.wire = WireCueWatch(wire_path, (4011, 4012), self.mark)

    def mark(self, cue: str, at_ns: int | None = None) -> None:
        stamp = time.monotonic_ns() if at_ns is None else at_ns
        with self.lock:
            self.cues.setdefault(cue, stamp)

    @property
    def is_recording(self) -> bool:
        return self.wire.started

    def start_wire(self) -> None:
        self.wire.start()

    def stop_wire(self) -> None:
        self.wire.stop()

    def write(self) -> list[str]:
        """Write one TSV row per leg; name legs whose cues were not seen."""
        self.path.parent.mkdir(parents=True, exist_ok=True)
        lines = ["leg\tstart_cue\tend_cue\tstart_ns\tend_ns\tduration_ms"]
        incomplete: list[str] = []
        for leg, begin, end in LOADING_GATE_BRACKETS:
            start_ns = self.cues.get(begin)
            end_ns = self.cues.get(end)
            if start_ns is None or end_ns is None or end_ns < start_ns:
                incomplete.append(leg)
                values = ("", "", "")
            else:
                values = (str(start_ns), str(end_ns),
                          f"{(end_ns - start_ns) / 1_000_000:.3f}")
            lines.append("\t".join((leg, begin, end, *values)))
        self.path.write_text("\n".join(lines) + "\n", encoding="utf-8")
        return incomplete


class RoomPaintWait:
    """Watches for the hosted row while keeping the session alive.

    `row_dismiss=none` is the fuse hypothesis arm: the no-response modal
    is left up because its OK button sends FFF0 and ends the session before
    the row can paint. `repaint` is called once at the scheduled time so a
    late host rebuild can be tested inside the same window.
    """

    def __init__(self, frames: Frames, injector: Input, wire: WireTapLog,
                 log: SceneLog, row_dismiss: str, server: ServerLog | None = None) -> None:
        self.frames = frames
        self.injector = injector
        self.wire = wire
        self.log = log
        self.row_dismiss = row_dismiss
        self.server = server
        self.popup_was_up = False

    def log_boundaries(self, label: str) -> None:
        self.wire.note_boundaries(self.log, label)
        if self.server is not None:
            self.server.note_boundaries(self.log, label)

    def observe_popup(self) -> None:
        is_up = self.frames.popup_is_up()
        if is_up and self.row_dismiss == "auto":
            self.injector.send_click("fallback-ok")
            time.sleep(1.0)
        elif is_up != self.popup_was_up:
            self.log.event(f"paint wait popup_up={is_up} row_dismiss={self.row_dismiss}")
            if is_up:
                self.log_boundaries("popup-up")
        self.popup_was_up = is_up

    def run(self, timeout: float, repaint=None, repaint_after: float = 0.0) -> bool:
        started = time.time()
        deadline = started + timeout
        repaint_sent = False
        while time.time() < deadline:
            if (repaint is not None and not repaint_sent
                    and time.time() - started >= repaint_after):
                repaint()
                repaint_sent = True
            self.frames.grab()
            self.observe_popup()
            if self.frames.row_painted():
                self.wire.note(self.log, "row painted")
                self.log_boundaries("row-painted")
                return True
            time.sleep(0.5)
        self.wire.note(self.log, "row window closed")
        self.log_boundaries("row-window-closed")
        return False


ANSI_ESCAPE = re.compile(r"\x1b\[[0-9;]*m")
WIRE_CLOCK = re.compile(r"^(\d\d):(\d\d):(\d\d) ")
WIRE_OPCODE = re.compile(r"(C2S|S2C) opcode=(\d+) ")
SERVER_OPCODES = {
    "03EC", "0FBE", "07D0", "07D2", "13A4", "07DA", "07E8",
    "07D4", "0BBA", "FFF0",
}


def wire_seconds(line: str) -> float | None:
    """Clock seconds for a wire line, or None for a non-frame line."""
    match = WIRE_CLOCK.match(line)
    if match is None:
        return None
    hours, minutes, seconds = (int(part) for part in match.groups())
    return float(hours * 3600 + minutes * 60 + seconds)


class ServerLog:
    """Follows the Memoryer log for one account's opcodes."""

    def __init__(self, path: Path, account: str) -> None:
        self.path = path
        self.account = account
        self.offset = path.stat().st_size if path.is_file() else 0
        self.trace: list[str] = []

    def take(self) -> list[str]:
        if not self.path.is_file():
            return []
        # Byte offsets: the log carries multi-byte UTF-8 (Korean) and ANSI
        # colouring, so a text-mode seek can land mid-character.
        with open(self.path, "rb") as handle:
            handle.seek(self.offset)
            text = handle.read().decode("utf-8", "replace")
            self.offset = handle.tell()
        opcodes = []
        for raw_line in text.splitlines():
            # The console log carries ANSI colouring around every field.
            line = ANSI_ESCAPE.sub("", raw_line)
            # Log field layout: time level OPCODE --- [ controller ] [ account ]
            if " --- [" not in line:
                continue
            if f"[ {self.account} " not in line and f"[ {self.account}" not in line:
                continue
            for token in line.split():
                if len(token) == 4 and all(c in "0123456789ABCDEF" for c in token):
                    opcodes.append(token)
                    if token in SERVER_OPCODES:
                        self.trace.append(line)
                    break
        return opcodes

    def note_boundaries(self, log: SceneLog, label: str) -> None:
        """Write the server's opcode trace into drive.log for this run."""
        self.take()
        for line in self.trace[-24:]:
            log.event(f"server boundary {label} {line}")

    def saw(self, opcode: str) -> bool:
        """Whether the server log has already named this opcode."""
        return opcode in self.take()

    def wait_for(self, opcode: str, timeout: float) -> bool:
        deadline = time.time() + timeout
        while time.time() < deadline:
            if self.saw(opcode):
                return True
            time.sleep(0.5)
        return False

def _xtest_libs():
    """libX11/libXtst handles with the signatures the spawner sets.

    python-xlib is not installed on the rig host (the xt1 pack died on
    its import before firing a tap), so the XTEST arm drives the same
    six libX11/libXtst calls through ctypes instead.
    """
    import ctypes

    x11 = ctypes.CDLL("libX11.so.6")
    xtst = ctypes.CDLL("libXtst.so.6")
    x11.XOpenDisplay.restype = ctypes.c_void_p
    x11.XOpenDisplay.argtypes = [ctypes.c_char_p]
    x11.XKeysymToKeycode.restype = ctypes.c_ubyte
    x11.XKeysymToKeycode.argtypes = [ctypes.c_void_p, ctypes.c_ulong]
    x11.XStringToKeysym.restype = ctypes.c_ulong
    x11.XStringToKeysym.argtypes = [ctypes.c_char_p]
    x11.XDefaultRootWindow.restype = ctypes.c_ulong
    x11.XDefaultRootWindow.argtypes = [ctypes.c_void_p]
    x11.XWarpPointer.restype = ctypes.c_int
    x11.XWarpPointer.argtypes = [ctypes.c_void_p, ctypes.c_ulong,
                                 ctypes.c_ulong, ctypes.c_int, ctypes.c_int,
                                 ctypes.c_uint, ctypes.c_uint,
                                 ctypes.c_int, ctypes.c_int]
    x11.XFlush.restype = ctypes.c_int
    x11.XFlush.argtypes = [ctypes.c_void_p]
    x11.XCloseDisplay.restype = ctypes.c_int
    x11.XCloseDisplay.argtypes = [ctypes.c_void_p]
    xtst.XTestFakeKeyEvent.restype = ctypes.c_int
    xtst.XTestFakeKeyEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint,
                                       ctypes.c_int, ctypes.c_ulong]
    x11.XQueryTree.restype = ctypes.c_int
    x11.XQueryTree.argtypes = [
        ctypes.c_void_p, ctypes.c_ulong, ctypes.POINTER(ctypes.c_ulong),
        ctypes.POINTER(ctypes.c_ulong),
        ctypes.POINTER(ctypes.POINTER(ctypes.c_ulong)),
        ctypes.POINTER(ctypes.c_uint)]
    x11.XFetchName.restype = ctypes.c_int
    x11.XFetchName.argtypes = [ctypes.c_void_p, ctypes.c_ulong,
                               ctypes.POINTER(ctypes.c_char_p)]
    x11.XGetGeometry.restype = ctypes.c_int
    x11.XGetGeometry.argtypes = [
        ctypes.c_void_p, ctypes.c_ulong, ctypes.POINTER(ctypes.c_ulong),
        ctypes.POINTER(ctypes.c_int), ctypes.POINTER(ctypes.c_int),
        ctypes.POINTER(ctypes.c_uint), ctypes.POINTER(ctypes.c_uint),
        ctypes.POINTER(ctypes.c_uint), ctypes.POINTER(ctypes.c_uint)]
    x11.XSetInputFocus.restype = ctypes.c_int
    x11.XSetInputFocus.argtypes = [ctypes.c_void_p, ctypes.c_ulong,
                                   ctypes.c_int, ctypes.c_ulong]
    x11.XGetInputFocus.restype = ctypes.c_int
    x11.XGetInputFocus.argtypes = [ctypes.c_void_p,
                                   ctypes.POINTER(ctypes.c_ulong),
                                   ctypes.POINTER(ctypes.c_int)]
    x11.XFree.restype = ctypes.c_int
    x11.XFree.argtypes = [ctypes.c_void_p]
    return x11, xtst


def _pick_focus_window(candidates) -> int | None:
    """Choose the exe window from (window, name, width, height, depth).

    The Wine desktop shell is an 800x600 top-level named
    'o2jam - Wine Desktop'; the exe window is its child (also 800x600
    in Playing). A probe boot (cmd.exe under explorer /desktop=o2jam,
    2026-12-12) showed root -> desktop shell -> program window, so
    depth and an .exe/OTwo name outrank the shell, which stays only
    as the fallback when no child qualifies. 1x1 IME/helper windows
    never qualify. Pure scoring: the live walk is proven by the pack
    that carries it.
    """
    def score(candidate) -> int:
        _window, name, width, height, depth = candidate
        lower = name.lower()
        points = 0
        if "otwo" in lower:
            points += 100
        if lower.endswith(".exe"):
            points += 40
        if (width, height) == (800, 600):
            points += 50
        if width >= 400 and height >= 300:
            points += 10
        if depth >= 2:
            points += 20
        elif "wine desktop" in lower:
            points -= 30
        if width <= 1 or height <= 1:
            points -= 100
        return points

    if not candidates:
        return None
    best = max(candidates, key=score)
    if score(best) <= 0:
        return None
    return best[0]


def _xtest_focus_window(x11, disp):
    """XSetInputFocus the exe window; return (window|None, detail).

    Falsification arm for the registration OPEN (783596 Leg 2): the
    xt2 XTEST pack warped the pointer and relied on PointerRoot
    routing; explicit focus to the exe child window is the one
    untested variable. RevertToParent (2) and CurrentTime (0) match
    scripts/rig-inject.py's native focus step. The detail line names
    the initial focus, every candidate count, and the verified
    XGetInputFocus readback, so a miss stays diagnosable.
    """
    import ctypes

    root = x11.XDefaultRootWindow(disp)
    pointed = ctypes.c_ulong(0)
    revert = ctypes.c_int(0)
    x11.XGetInputFocus(disp, ctypes.byref(pointed), ctypes.byref(revert))
    initial = pointed.value
    candidates = []
    stack = [(root, 0)]
    while stack:
        window, depth = stack.pop()
        name_ptr = ctypes.c_char_p(0)
        name = ""
        if x11.XFetchName(disp, window, ctypes.byref(name_ptr)) \
                and name_ptr.value:
            name = name_ptr.value.decode("utf-8", "replace")
            x11.XFree(name_ptr)
        root_ret = ctypes.c_ulong(0)
        x_pos = ctypes.c_int(0)
        y_pos = ctypes.c_int(0)
        width = ctypes.c_uint(0)
        height = ctypes.c_uint(0)
        border = ctypes.c_uint(0)
        geom_depth = ctypes.c_uint(0)
        if x11.XGetGeometry(disp, window, ctypes.byref(root_ret),
                            ctypes.byref(x_pos), ctypes.byref(y_pos),
                            ctypes.byref(width), ctypes.byref(height),
                            ctypes.byref(border),
                            ctypes.byref(geom_depth)):
            if window != root:
                candidates.append((window, name, width.value,
                                   height.value, depth))
        tree_root = ctypes.c_ulong(0)
        parent = ctypes.c_ulong(0)
        children = ctypes.POINTER(ctypes.c_ulong)()
        count = ctypes.c_uint(0)
        if x11.XQueryTree(disp, window, ctypes.byref(tree_root),
                          ctypes.byref(parent), ctypes.byref(children),
                          ctypes.byref(count)) and count.value:
            kids = [children[index] for index in range(count.value)]
            x11.XFree(children)
            for child in reversed(kids):
                stack.append((child, depth + 1))
    chosen = _pick_focus_window(candidates)
    summary = ",".join(
        f"{window:#x}:{name or '-'}:{width}x{height}@d{depth}"
        for window, name, width, height, depth in candidates[:8])
    if chosen is None:
        return None, f"initial={initial:#x} no-window candidates=[{summary}]"
    chosen_name = next(name for window, name, *_rest in candidates
                       if window == chosen)
    x11.XSetInputFocus(disp, chosen, 2, 0)
    x11.XFlush(disp)
    verified = ctypes.c_ulong(0)
    verified_revert = ctypes.c_int(0)
    x11.XGetInputFocus(disp, ctypes.byref(verified),
                       ctypes.byref(verified_revert))
    return chosen, (f"initial={initial:#x} window={chosen:#x} "
                    f"name={chosen_name!r} verified={verified.value:#x} "
                    f"revert={verified_revert.value} "
                    f"candidates=[{summary}]")


class Input:
    """One home per input path: SendInput for canvas, XTEST for the record."""

    def __init__(self, display: str, env: dict, log: SceneLog) -> None:
        self.display = display
        self.env = env
        self.log = log
        self.cited: set[str] = set()

    def cite(self, aim: str) -> tuple[int, int]:
        x, y, evidence = AIMS[aim]
        if aim not in self.cited:
            self.log.event(f"aim {aim} at ({x},{y}) evidence={evidence}")
            self.cited.add(aim)
        return x, y

    def send_click(self, aim: str) -> None:
        x, y = self.cite(aim)
        result = subprocess.run(
            [str(SCRIPT_DIR / "rig-wine.sh"), "send", "click", str(x), str(y)],
            env=self.env, capture_output=True, text=True, timeout=120,
        )
        detail = " ".join(
            line for line in result.stdout.splitlines()
            if line.startswith(("opendesktop", "setthreaddesktop", "click"))
        )
        self.log.event(f"inject send-click {aim} ({x},{y}) {detail}")
        if result.returncode != 0:
            self.log.event(f"inject send-click {aim} FAILED rc={result.returncode}")

    def send_double_click(self, aim: str) -> None:
        # One helper process for both pairs: two `send click` invocations are
        # ~1 s apart (Wine startup each), far outside the client's
        # double-click time, so the pair must come from one process.
        x, y = self.cite(aim)
        result = subprocess.run(
            [str(SCRIPT_DIR / "rig-wine.sh"), "send", "dclick", str(x), str(y)],
            env=self.env, capture_output=True, text=True, timeout=120,
        )
        detail = " ".join(
            line for line in result.stdout.splitlines()
            if line.startswith(("opendesktop", "setthreaddesktop", "dclick"))
        )
        self.log.event(f"inject send-double-click {aim} ({x},{y}) {detail}")
        if result.returncode != 0:
            self.log.event(f"inject send-double-click {aim} FAILED rc={result.returncode}")

    def warp_pointer(self, x: int, y: int) -> None:
        """Move the X pointer with XTEST motion; the canvas polls motion."""
        result = subprocess.run(
            ["python3", str(SCRIPT_DIR / "rig-xtest.py"),
             "--display", self.display, "move", str(x), str(y)],
            env=self.env, capture_output=True, text=True, timeout=60,
        )
        detail = result.stdout.strip().splitlines()
        self.log.event(f"inject x-warp ({x},{y}) rc={result.returncode} "
                       f"{detail[-1] if detail else ''}")
        if result.returncode != 0:
            self.log.event(f"inject x-warp ({x},{y}) FAILED")

    def send_press(self) -> None:
        """One SendInput press at the current pointer, with no SetCursorPos."""
        result = subprocess.run(
            [str(SCRIPT_DIR / "rig-wine.sh"), "send", "press"],
            env=self.env, capture_output=True, text=True, timeout=120,
        )
        detail = " ".join(
            line for line in result.stdout.splitlines()
            if line.startswith(("opendesktop", "setthreaddesktop", "press"))
        )
        self.log.event(f"inject send-press {detail}")
        if result.returncode != 0:
            self.log.event(f"inject send-press FAILED rc={result.returncode}")

    def send_click_xy(self, x: int, y: int) -> None:
        result = subprocess.run(
            [str(SCRIPT_DIR / "rig-wine.sh"), "send", "click", str(x), str(y)],
            env=self.env, capture_output=True, text=True, timeout=120,
        )
        self.log.event(f"inject send-click ({x},{y}) rc={result.returncode}")

    def send_dclick_xy(self, x: int, y: int) -> None:
        result = subprocess.run(
            [str(SCRIPT_DIR / "rig-wine.sh"), "send", "dclick", str(x), str(y)],
            env=self.env, capture_output=True, text=True, timeout=120,
        )
        self.log.event(f"inject send-dclick ({x},{y}) rc={result.returncode}")

    def send_key(self, name: str, direction: str) -> None:
        result = subprocess.run(
            [str(SCRIPT_DIR / "rig-wine.sh"), "send", "key", name, direction],
            env=self.env, capture_output=True, text=True, timeout=120,
        )
        detail = " ".join(
            line for line in result.stdout.splitlines()
            if line.startswith(("opendesktop", "setthreaddesktop", "key"))
        )
        self.log.event(f"inject send-key {name} {direction} {detail}")
        if result.returncode != 0:
            self.log.event(
                f"inject send-key {name} {direction} FAILED "
                f"rc={result.returncode}")

    def send_key_tap(self, name: str, hold_ms: int = 80) -> None:
        """One helper process for down+up (see send_double_click)."""
        result = subprocess.run(
            [str(SCRIPT_DIR / "rig-wine.sh"), "send", "keytap", name,
             str(hold_ms)],
            env=self.env, capture_output=True, text=True, timeout=120,
        )
        detail = " ".join(
            line for line in result.stdout.splitlines()
            if line.startswith(("opendesktop", "setthreaddesktop", "keytap"))
        )
        self.log.event(f"inject send-keytap {name} {hold_ms} {detail}")
        if result.returncode != 0:
            self.log.event(
                f"inject send-keytap {name} FAILED rc={result.returncode}")

    def send_key_mash_xtest(self, names: str, interval_ms: int,
                            count: int, hold_ms: int = 40,
                            scancode: bool = False,
                            focus: bool = False) -> bool:
        """Tap the rotation as XTEST fake keys on this run's display.

        Wine SendInput (virtual-key and scancode alike) feeds the Win32
        message queue, but the exe judges lanes from its buffered
        DirectInput keyboard (docs/gameplay.md), whose Wine driver
        reads X11 key events. An XTEST KeyPress is the X-level event
        that driver sees. The pointer is warped to the canvas centre
        (400,300) so PointerRoot-routed fake keys land on the exe
        window even if X focus sits elsewhere. `scancode` is accepted
        for spawner-signature parity and ignored (the X keycode
        carries the scan position). With `focus`, XSetInputFocus
        first routes keyboard focus to the exe window itself (the
        xt2 arm relied on PointerRoot routing only); a finder miss
        fails loud instead of tapping into the void. Blocking: the
        wire-mash thread.
        """
        try:
            x11, xtst = _xtest_libs()
        except Exception as exc:  # pragma: no cover - live env only
            self.log.event(f"inject send-keymash-xtest FAILED load={exc}")
            return False
        disp = x11.XOpenDisplay(self.display.encode())
        if not disp:
            self.log.event("inject send-keymash-xtest FAILED open_display")
            return False
        try:
            root = x11.XDefaultRootWindow(disp)
            x11.XWarpPointer(disp, 0, root, 0, 0, 0, 0, 400, 300)
            x11.XFlush(disp)
            if focus:
                window, detail = _xtest_focus_window(x11, disp)
                self.log.event(f"inject xtest focus {detail}")
                if window is None:
                    self.log.event(
                        "inject send-keymash-xtest FAILED "
                        "reason=no focus window")
                    return False
            keycodes: dict[str, int] = {}
            for name in names.split(","):
                keysym = x11.XStringToKeysym(name.encode())
                keycodes[name] = x11.XKeysymToKeycode(disp, keysym)
            rotation = names.split(",")
            self.log.event(
                f"inject send-keymash-xtest {names} "
                f"interval_ms={interval_ms} count={count} "
                f"hold_ms={hold_ms} warp=400,300 "
                f"focus={1 if focus else 0}")
            for tap in range(count):
                name = rotation[tap % len(rotation)]
                code = keycodes[name]
                xtst.XTestFakeKeyEvent(disp, code, 1, 0)
                x11.XFlush(disp)
                time.sleep(hold_ms / 1000.0)
                xtst.XTestFakeKeyEvent(disp, code, 0, 0)
                x11.XFlush(disp)
                if tap % 20 == 0 or tap == count - 1:
                    self.log.event(
                        f"inject xtest tap {tap}/{count} {name} "
                        f"keycode={code}")
                if tap + 1 < count:
                    time.sleep(interval_ms / 1000.0)
            return True
        finally:
            x11.XCloseDisplay(disp)

    def send_key_mash(self, names: str, interval_ms: int, count: int,
                      hold_ms: int = 40, scancode: bool = False,
                      focus: bool = False) -> bool:
        """One helper process taps a comma-separated key rotation.

        Spawning the helper per tap costs ~1 s of Wine startup, far
        coarser than a chart window; the helper loops SendInput itself
        (see the `keymash` arm in scripts/sendinput-helper.c). The tap
        period is hold_ms + interval_ms. Blocking: the caller is the
        wire-mash thread, so the drive's own polls keep running.
        With scancode=True the helper's `keymashsc` arm sends
        KEYEVENTF_SCANCODE taps, because the exe judges lanes from its
        buffered DirectInput keyboard, not virtual keys."""
        if focus:
            self.log.event(
                "inject send-keymash focus=1 ignored on the "
                "SendInput path (focus is an XTEST arm)")
        arm = "keymashsc" if scancode else "keymash"
        timeout = int(count * (interval_ms + hold_ms) / 1000) + 90
        result = subprocess.run(
            [str(SCRIPT_DIR / "rig-wine.sh"), "send", arm, names,
             str(interval_ms), str(count), str(hold_ms)],
            env=self.env, capture_output=True, text=True, timeout=timeout,
        )
        detail = " ".join(
            line for line in result.stdout.splitlines()
            if line.startswith(
                ("opendesktop", "setthreaddesktop", "keymash"))
        )
        self.log.event(
            f"inject send-{arm} {names} interval_ms={interval_ms} "
            f"count={count} hold_ms={hold_ms} rc={result.returncode} "
            f"{detail}")
        if result.returncode != 0:
            self.log.event(
                f"inject send-{arm} {names} FAILED "
                f"rc={result.returncode}")
            return False
        return True

    def xtest_click(self, aim: str) -> None:
        x, y = self.cite(aim)
        result = subprocess.run(
            [sys.executable, str(SCRIPT_DIR / "rig-xtest.py"),
             "--display", self.display, "click", str(x), str(y)],
            capture_output=True, text=True, timeout=60,
        )
        self.log.event(f"inject xtest-click {aim} ({x},{y}) rc={result.returncode}")


def dismiss_popup(frames: Frames, injector: Input, log: SceneLog,
                  tries: int = 4, shots: Path | None = None) -> bool:
    """Click the message box's OK while its blue body is up.

    Two samples per look: the box's blue body animates (a pulsing ring), so a
    single frame can read low while the box is on screen and swallow the
    next click. A caller that keeps evidence captures the first up frame so
    the dialog's text and single OK can be cited (#244).
    """
    for attempt in range(1, tries + 1):
        frames.grab()
        first = frames.popup_fraction()
        time.sleep(0.4)
        frames.grab()
        highest = max(first, frames.popup_fraction())
        log.event(f"popup probe attempt={attempt} max_blue={highest:.3f}")
        if highest <= 0.9:
            return True
        if shots is not None:
            popup_shot = shots / "message-box.png"
            if not popup_shot.exists():
                mean = frames.capture(popup_shot)
                log.event(f"popup captured mean={mean:.1f} shot=message-box.png")
        injector.send_click("fallback-ok")
        time.sleep(1.5)
    frames.grab()
    still_up = frames.popup_is_up()
    log.event(f"popup dismiss {'FAILED' if still_up else 'ok'}")
    return not still_up


def capture_scene(frames: Frames, log: SceneLog, shots: Path, name: str,
                  cue: str) -> bool:
    """Write <name>.png only when the frame's own pixels show that scene."""
    frames.grab()
    label = frames.scene_label()
    if label != name:
        log.event(f"stage {name} NOT captured: screen shows '{label}' cue={cue}")
        return False
    mean = frames.capture(shots / f"{name}.png")
    log.scene(name, mean, cue, f"{name}.png")
    return True


class FrameStreamTimeout(Exception):
    """No frame arrived inside the probe's remaining time budget."""


class StaticFrameSource:
    """Replay a recorded frame sequence through the live watcher's seam."""

    def __init__(self, frames: list[np.ndarray]) -> None:
        self.frames = frames
        self.index = 0

    def next_frame(self, _timeout: float) -> np.ndarray:
        if self.index >= len(self.frames):
            raise FrameStreamTimeout("recorded frames exhausted")
        frame = self.frames[self.index]
        self.index += 1
        return frame

    def stop(self) -> None:
        return


class X11FrameStream:
    """Read x11grab frames at a fixed rate, without per-frame process startup.

    The loader art can come and go between one ffmpeg invocation and the
    next. One stream keeps the sampling interval at LOADING_PROBE_FPS and
    hands each decoded frame to LoadingFrameWatch (#1178).
    """

    def __init__(self, display: str) -> None:
        self.process = subprocess.Popen(
            ["ffmpeg", "-hide_banner", "-loglevel", "error", "-nostdin",
             "-y", "-f", "x11grab", "-framerate", str(LOADING_PROBE_FPS),
             "-video_size", f"{CANVAS[0]}x{CANVAS[1]}",
             "-i", f"{display}+0,0", "-f", "rawvideo", "-pix_fmt", "rgb24",
             "pipe:1"],
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
        )

    def next_frame(self, timeout: float) -> np.ndarray:
        stream = self.process.stdout
        if stream is None:
            raise FrameStreamTimeout("frame stream has no stdout")
        if not select.select([stream], [], [], timeout)[0]:
            raise FrameStreamTimeout("no frame before the probe deadline")
        raw = stream.read(FRAME_BYTES)
        if len(raw) != FRAME_BYTES:
            raise FrameStreamTimeout(f"short frame ({len(raw)} bytes)")
        return np.frombuffer(raw, dtype=np.uint8).reshape(
            (CANVAS[1], CANVAS[0], 3)).astype(np.int16)

    def stop(self) -> None:
        if self.process.poll() is None:
            self.process.terminate()
            try:
                self.process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait()
        if self.process.stdout is not None:
            self.process.stdout.close()


def save_frame_fingerprint(frame: np.ndarray, path: Path) -> str:
    """Save the judged frame and name it with size, PNG hash and pixel hash."""
    Image.fromarray(frame.astype(np.uint8)).save(path, format="PNG")
    height, width = frame.shape[:2]
    return (
        f"frame={path} size={width}x{height} "
        f"sha256={hashlib.sha256(path.read_bytes()).hexdigest()} "
        f"pixel_sha256={hashlib.sha256(frame.tobytes()).hexdigest()}"
    )


def capture_observed_frame(frames: Frames, log: SceneLog, shots: Path,
                           name: str, cue: str, frame: np.ndarray) -> bool:
    """Save an already sampled frame, with no second x11grab round trip."""
    frames.last = frame
    label = frames.scene_label()
    if label != name:
        log.event(f"stage {name} NOT captured: screen shows '{label}' cue={cue}")
        return False
    save_frame_fingerprint(frame, shots / f"{name}.png")
    log.scene(name, float(frame.mean()), cue, f"{name}.png")
    return True


def loading_failure_line(fingerprint: str,
                         metrics: tuple[float, float, float],
                         cue_seen: bool) -> str:
    """Name the frame the gate judged, not just the scene it expected."""
    warm, badge, logo = metrics
    reason = ("4012 answered but pixels did not match the measured signature"
              if cue_seen else "no 4012 with Loading pixels")
    return (
        f"stage loading FAILED reason={reason} {fingerprint} "
        f"warm={warm:.3f} badge={badge:.3f} logo_sat={logo:.1f}"
    )


class LoadingFrameWatch:
    """Judge the first Loading frame after 4012, before the song can end.

    Live caller chain: rig-wine-run.sh phase_drive -> wine-scene.py drive ->
    LoadingFrameWatch.run -> capture_observed_frame -> Frames.scene_label.
    The watcher starts before the 4012 cue, so it samples the loader instead
    of a later Playing or Result frame (#1178).
    """

    def __init__(self, source: X11FrameStream | StaticFrameSource,
                 frames: Frames, log: SceneLog, shots: Path,
                 ready: Callable[[], bool], timeout: float,
                 timing: LoadingGateTiming | None = None) -> None:
        self.source = source
        self.frames = frames
        self.log = log
        self.shots = shots
        self.ready = ready
        self.timeout = timeout
        self.timing = timing
        self.cue_seen = False

    def run(self) -> bool:
        deadline = time.time() + self.timeout
        last: np.ndarray | None = None
        while True:
            remaining = deadline - time.time()
            if remaining <= 0:
                break
            try:
                frame = self.source.next_frame(remaining)
            except FrameStreamTimeout:
                break
            last = frame
            if self.ready():
                self.cue_seen = True
            if self.cue_seen and loading_metrics_pass(
                    frame_loading_metrics(frame)):
                return self.accept(frame)
        return self.refuse(last)

    def accept(self, frame: np.ndarray) -> bool:
        if self.timing is not None:
            self.timing.mark("frame:loading")
        metrics = frame_loading_metrics(frame)
        self.log.event(loading_evidence_line(metrics))
        captured = capture_observed_frame(
            self.frames, self.log, self.shots, "loading",
            "wire:C2S 4012", frame)
        if captured:
            return True
        self.refuse(frame)
        return False

    def refuse(self, frame: np.ndarray | None) -> bool:
        if frame is None:
            self.log.event(
                f"stage loading FAILED reason=no frame in "
                f"{self.timeout:.0f}s")
            return False
        fingerprint = save_frame_fingerprint(
            frame, self.shots / PROBE_FAILURE_SHOT)
        self.log.event(loading_failure_line(
            fingerprint, frame_loading_metrics(frame), self.cue_seen))
        return False


class LoadingInputProbe:
    """Tap one SendInput key on a judged Loading frame and keep both frames.

    Live caller chain: rig-wine-run.sh phase_drive -> wine-scene.py drive ->
    LoadingInputProbe.run -> Input.send_key. The before frame must pass the
    #1178 Loading signature; a late song-ended frame is never labelled as a
    Loading tap. The wire view stays read-only and is logged on both sides.
    """

    def __init__(self, source: X11FrameStream | StaticFrameSource,
                 frames: Frames, log: SceneLog, shots: Path,
                 injector: Input, wire: WireTapLog, key: str,
                 timeout: float,
                 after_frames: int = LOADING_INPUT_AFTER_FRAMES) -> None:
        self.source = source
        self.frames = frames
        self.log = log
        self.shots = shots
        self.injector = injector
        self.wire = wire
        self.key = key
        self.timeout = timeout
        self.after_frames = after_frames

    def first_loading_frame(self) -> np.ndarray | None:
        deadline = time.time() + self.timeout
        while True:
            remaining = deadline - time.time()
            if remaining <= 0:
                return None
            try:
                frame = self.source.next_frame(remaining)
            except FrameStreamTimeout:
                return None
            if loading_metrics_pass(frame_loading_metrics(frame)):
                return frame

    def log_wire(self, label: str) -> None:
        opcodes = ",".join(self.wire.opcodes_since(JOIN_WIRE_OPCODE)) or "none"
        self.log.event(f"loading input wire {label} {opcodes}")

    def run(self) -> bool:
        before = self.first_loading_frame()
        if before is None:
            self.log.event(
                f"loading input FAILED reason=no Loading frame in "
                f"{self.timeout:.0f}s")
            return False
        self.frames.last = before
        fingerprint = save_frame_fingerprint(
            before, self.shots / "loading-input-before.png")
        self.log.event(f"loading input BEFORE {fingerprint}")
        self.log.scene("loading", float(before.mean()), "probe:loading-pixels",
                       "loading-input-before.png")
        self.log_wire("before")
        self.log.event(f"loading input key={self.key} down=SendInput "
                       f"up=SendInput")
        started = time.monotonic()
        self.injector.send_key(self.key, "down")
        self.injector.send_key(self.key, "up")
        after = before
        for _ in range(self.after_frames):
            try:
                after = self.source.next_frame(
                    LOADING_INPUT_FRAME_TIMEOUT_SECONDS)
            except FrameStreamTimeout:
                break
        elapsed_ms = (time.monotonic() - started) * 1000.0
        changed = float((np.abs(after - before).max(axis=2) > 12).mean())
        after_path = self.shots / "loading-input-after.png"
        fingerprint = save_frame_fingerprint(after, after_path)
        if np.array_equal(after, before):
            after_path.unlink(missing_ok=True)
            self.log.event("loading input AFTER pixel_identical=yes "
                           "(not copied into the pack)")
        self.frames.last = after
        label = self.frames.scene_label()
        self.log.event(
            f"loading input AFTER frames={self.after_frames} "
            f"elapsed_ms={elapsed_ms:.0f} label={label} "
            f"changed_fraction={changed:.3f} {fingerprint}")
        self.log_wire("after")
        self.log.event(
            f"loading input wire C2S:2021="
            f"{self.wire.saw_direction('C2S', 2021)} "
            f"S2C:2022={self.wire.saw_direction('S2C', 2022)} "
            f"C2S:3005={self.wire.saw_direction('C2S', 3005)} "
            f"C2S:4012={self.wire.saw_direction('C2S', 4012)}")
        return True


class StaticFrames(Frames):
    """A single replayed frame, for the signature selftest (no display)."""

    def __init__(self, frame: np.ndarray, work_dir: Path) -> None:
        super().__init__(":selftest", work_dir)
        self.frame = frame

    def grab(self) -> np.ndarray:
        self.last = self.frame
        return self.frame


def selftest_frame(case: str) -> np.ndarray:
    """Paint a frame that either meets or misses the channel signature."""
    frame = np.full((CANVAS[1], CANVAS[0], 3),
                    SELFTEST_BACKDROP, dtype=np.int16)
    left, top, right, bottom = PLATE_BOX
    frame[top:bottom, left:right] = SELFTEST_PLATE_COLORS[case]
    return frame


def signature_selftest(case: str, out_dir: Path) -> bool:
    """Feed a synthetic frame through the same gate as a live capture."""
    shots = out_dir / "selftest-shots"
    shots.mkdir(parents=True, exist_ok=True)
    log = SceneLog(out_dir / "selftest-signature.log")
    log.event(f"signature selftest case={case}")
    frames = StaticFrames(selftest_frame(case), out_dir)
    return capture_scene(frames, log, shots, "channel", f"selftest:{case}")


def loading_probe_frame(case: str) -> np.ndarray:
    """Paint one synthetic frame for a Loading probe case."""
    frame = np.full((CANVAS[1], CANVAS[0], 3),
                    SELFTEST_BACKDROP, dtype=np.int16)
    if case == "loading":
        left, top, right, bottom = LOADING_WARM_ART_BOX
        frame[top:bottom, left:right] = (200, 150, 100)
        left, top, right, bottom = LOADING_BADGE_BOX
        frame[top:bottom, left:right] = (245, 245, 245)
        left, top, right, bottom = LOADING_LOGO_BOX
        frame[top:bottom, left:right] = (220, 30, 30)
    return frame


def loading_probe_selftest(case: str, out_dir: Path) -> bool:
    """Feed short frame sequences through the live Loading watcher."""
    sequences = {
        "early-loader": ("song-ended", "loading", "song-ended"),
        "song-ended": ("song-ended", "song-ended"),
    }
    shots = out_dir / "loading-probe-shots"
    shots.mkdir(parents=True, exist_ok=True)
    log = SceneLog(out_dir / "loading-probe.log")
    log.event(f"loading probe selftest case={case}")
    frames = StaticFrames(loading_probe_frame("song-ended"), out_dir)
    source = StaticFrameSource(
        [loading_probe_frame(name) for name in sequences[case]])
    return LoadingFrameWatch(
        source, frames, log, shots, lambda: True, 10.0).run()


class RecordingInjector:
    """Count key stimuli without starting Wine (hermetic probe seam)."""

    def __init__(self) -> None:
        self.keys: list[tuple[str, str]] = []

    def send_key(self, name: str, direction: str) -> None:
        self.keys.append((name, direction))


def loading_input_probe_selftest(case: str, out_dir: Path) -> bool:
    """Feed synthetic frames and wire through the live Loading input probe."""
    shots = out_dir / "loading-input-probe-shots"
    shots.mkdir(parents=True, exist_ok=True)
    log = SceneLog(out_dir / "loading-input-probe.log")
    log.event(f"loading input probe selftest case={case}")
    wire_path = out_dir / "wire" / "room-stage.log"
    wire_path.parent.mkdir(parents=True, exist_ok=True)
    wire_path.write_text(
        "12:00:00 C2S opcode=3002 (0BBA) len=0\n"
        "12:00:01 C2S opcode=4012 (0FAC) len=5\n"
        "12:00:01 C2S opcode=2021 (07E5) len=0\n"
        "12:00:01 S2C opcode=2022 (07E6) len=4\n",
        encoding="utf-8")
    loader = loading_probe_frame("loading")
    ended = loading_probe_frame("song-ended")
    changed = loader.copy()
    changed[100:120, 100:120] = (255, 0, 0)
    sequences = {
        "loader-x": [ended, loader, changed, changed],
        "song-ended": [ended, ended, ended, ended],
    }
    frames = StaticFrames(ended, out_dir)
    injector = RecordingInjector()
    probe = LoadingInputProbe(
        StaticFrameSource(sequences[case]), frames, log, shots,
        injector, WireTapLog(wire_path), "x", 5.0, after_frames=3)
    reached = probe.run()
    expected_keys = [("x", "down"), ("x", "up")]
    if reached and injector.keys != expected_keys:
        log.event(f"loading input FAILED reason=key-sequence "
                  f"got={injector.keys}")
        return False
    return reached


def loading_timing_selftest(out_dir: Path) -> bool:
    """Write one synthetic timing file through the live TSV writer."""
    path = out_dir / "artifacts" / TIMING_FILE_NAME
    timing = LoadingGateTiming(path, out_dir / "wire" / "room-stage.log")
    base = time.monotonic_ns()
    timing.mark("gate_start", base)
    timing.mark("wire:S2C:4011", base + 11_000_000)
    timing.mark("wire:C2S:4012", base + 409_000_000)
    timing.mark("frame:loading", base + 1_201_000_000)
    incomplete = timing.write()
    print(f"loading timing selftest file={path} "
          f"incomplete={','.join(incomplete) or 'none'}")
    return not incomplete


def side_evidence_line(name: str, fraction: float, cue: str) -> str:
    """Name the guard, its threshold, and the boot-1 frame that measured it."""
    box, predicate, minimum = SIDE_SIGNATURES[name]
    coordinates = ",".join(str(value) for value in box)
    return (
        f"{name} signature {predicate}={fraction:.3f} "
        f"box={coordinates} min={minimum:.2f} "
        f"evidence=~/scratch/side-scenes/b1-explore/explore "
        f"aim={cue} (boot-1 frame sha256 in that aim's AIMS entry)"
    )


def capture_side_scene(frames: Frames, log: SceneLog, shots: Path, name: str,
                       cue: str) -> bool:
    """Write a side-scene PNG only when its measured guard passes.

    The click names the stimulus; the pixel guard stops a frozen or wrong
    scene from being relabelled. This is a label guard, not a general
    classifier (#330 makes signatures optional).
    """
    frames.grab()
    if not frames.side_scene_is_up(name):
        fraction = frames.side_guard_fraction(name)
        log.event(f"stage {name} NOT captured: guard={fraction:.3f} cue={cue}")
        return False
    mean = frames.capture(shots / f"{name}.png")
    log.event(side_evidence_line(name, frames.side_guard_fraction(name), cue))
    log.scene(name, mean, cue, f"{name}.png")
    return True


def activate_aim(injector: Input, aim: str) -> None:
    """Fire the same aim twice: the first click after a scene change is swallowed.

    Pinned by boot b5: MyRoom's ITEM SHOP hovered under a single click while
    the frame stayed MyRoom for 12 s. The repeat lands after focus settles.
    """
    injector.send_click(aim)
    time.sleep(1.2)
    injector.send_click(aim)


def execute_side_plan(plan: SidePlan, frames: Frames, injector: Input,
                      log: SceneLog, shots: Path) -> list[str]:
    """Click each planned aim and capture only the scenes that appear."""
    reached: list[str] = []
    for step in plan.steps:
        activate_aim(injector, step.aim)
        time.sleep(step.settle)
        if not capture_side_scene(frames, log, shots, step.scene,
                                  f"click:{step.aim}"):
            break
        reached.append(step.scene)
        if step.close_key:
            injector.send_key(step.close_key, "down")
            injector.send_key(step.close_key, "up")
            time.sleep(1.0)
        if step.close_aim:
            injector.send_click(step.close_aim)
            time.sleep(3.0)
    return reached


def dismiss_stale_crash_report(frames: Frames, injector: Input,
                               log: SceneLog) -> bool:
    """Clear the stale-dump report box that can cover the boot board."""
    frames.grab()
    if not frames.crash_report_is_up():
        return False
    log.event("stale crash report box up; dismiss before the board")
    injector.send_click("crash-cancel")
    time.sleep(2)
    frames.grab()
    if frames.crash_report_is_up():
        log.event("crash report still up; retry the higher Cancel aim")
        injector.send_click("crash-cancel-alt")
        time.sleep(2)
    return True


def board_ready(frames: Frames) -> bool:
    frames.grab()
    return frames.board_is_up()


class ObservationRecorder:
    """Save one PNG per distinct pixel digest during one observation leg.

    Live caller chain: rig-wine-run.sh phase_drive -> wine-scene.py drive ->
    observe_waiting_transition / StartCueObserver.poll. A visual state can
    return after another one, so the comparison set holds every saved frame,
    not just the most recent one.
    """

    def __init__(self, frames: Frames, shots: Path, prefix: str) -> None:
        self.frames = frames
        self.shots = shots
        self.prefix = prefix
        self.saved_digests: set[str] = set()
        self.count = 0

    def save_if_new(self) -> str:
        """Name the saved PNG, or empty when these pixels were already saved."""
        digest = hashlib.sha256(self.frames.grab().tobytes()).hexdigest()
        if digest in self.saved_digests:
            return ""
        self.count += 1
        name = f"{self.prefix}-{self.count:03}.png"
        self.frames.capture(self.shots / name)
        # capture() re-grabs: hash the pixels actually saved, so a
        # byte-identical PNG is never written twice into the pack.
        self.saved_digests.add(
            hashlib.sha256(self.frames.last.tobytes()).hexdigest())
        return name


def observe_waiting_transition(frames: Frames, wire: WireTapLog,
                               log: SceneLog, shots: Path, timeout: float,
                               interval: float = 1.0) -> None:
    """Poll frames and wire after 0BBA, without claiming a scene.

    Each distinct frame is saved as a hash-pinned observation capture; a
    repeated frame is not saved twice. The wire view names every frame since
    the join so a later transition can be timed against the exe's own traffic.
    """
    recorder = ObservationRecorder(frames, shots, "waiting-observe")
    started = time.time()
    while time.time() - started < timeout:
        elapsed = time.time() - started
        name = recorder.save_if_new()
        shot = f" shot={name}" if name else ""
        opcodes = ",".join(wire.opcodes_since(3002))
        log.event(
            f"waiting observe t=+{elapsed:.1f}s label={frames.scene_label()} "
            f"mean={frames.mean_luma():.1f} wire={opcodes}{shot}"
        )
        time.sleep(interval)


def playing_evidence_line(metrics: tuple[float, float]) -> str:
    """Name the measured play pixels and the live wire cue for this frame."""
    lane, hud = metrics
    return (
        f"playing signature lane_dark={lane:.3f} hud_blue={hud:.3f} "
        f"cue=server:4014 evidence=this pack's wire/room-stage.log "
        f"and artifacts/screenshots/playing.png"
    )


def capture_probe_failure(frames: Frames, shots: Path) -> None:
    """Keep the failing frame unless the pack already holds its bytes.

    A wedged client freezes on the last painted scene (f1's probe-failure
    was byte-identical to loading.png), and the manifest requires distinct
    screenshots — a duplicate turns a citable negative pack into a
    packaging FAIL. The scene shot already proves the frozen frame, so
    the duplicate is dropped, not kept.
    """
    target = shots / "probe-failure.png"
    frames.capture(target)
    frozen = target.read_bytes()
    for sibling in shots.glob("*.png"):
        if sibling != target and sibling.read_bytes() == frozen:
            target.unlink()
            return


def loading_evidence_line(metrics: tuple[float, float, float]) -> str:
    """Name the measured Loading pixels and the pack lines that pinned them."""
    warm, badge, logo = metrics
    return (
        f"loading signature warm={warm:.3f} badge={badge:.3f} "
        f"logo_sat={logo:.1f} "
        f"evidence=c1-start-cue/drive.log:63 "
        f"c1-start-cue/wire/room-stage.log:28-31 "
        f"c1-start-cue/artifacts/screenshots/waiting-cue-012.png"
    )


def waiting_evidence_line(metrics: tuple[float, float, float]) -> str:
    """Name the measured pixels and the pack lines that pinned them."""
    green, orange, bright = metrics
    return (
        f"waiting signature green={green:.3f} orange={orange:.3f} "
        f"bright={bright:.3f} evidence=c1-waiting-observe/drive.log:36 "
        f"c1-waiting-observe/wire/room-stage.log:21-22"
    )


def wait_until(probe, timeout: float, interval: float = 1.0) -> bool:
    deadline = time.time() + timeout
    while time.time() < deadline:
        if probe():
            return True
        time.sleep(interval)
    return False


class ReadyPillGate:
    """Press the waiting-room pill until the guest's 4008 reaches the wire.

    Live caller chain: rig-wine-run.sh phase_drive -> wine-scene.py drive ->
    arm_start_gate -> ReadyPillGate.run. Each miss is logged with the wire
    state so an early-click failure can be cited without guessing.
    """

    def __init__(self, wire: WireTapLog, injector: Input, log: SceneLog) -> None:
        self.wire = wire
        self.injector = injector
        self.log = log

    def wire_state(self) -> str:
        return ",".join(self.wire.opcodes_since(JOIN_WIRE_OPCODE)) or "none"

    def run(self) -> bool:
        started = time.time()
        deadline = started + READY_RETRY_WINDOW_SECONDS
        attempt = 0
        while time.time() < deadline:
            attempt += 1
            self.injector.send_click("ready-pill")
            if self.wire.saw_direction("C2S", C2S_READY_OPCODE):
                self.log.event(
                    f"ready attempt={attempt} C2S 4008 confirmed "
                    f"t=+{time.time() - started:.1f}s wire={self.wire_state()}")
                return True
            remaining = max(0.0, deadline - time.time())
            wait = min(remaining, READY_RETRY_SECONDS)
            self.log.event(
                f"ready retry attempt={attempt} "
                f"t=+{time.time() - started:.1f}s c2s_4008=no "
                f"next_retry_in={wait:.1f}s wire={self.wire_state()}")
            if remaining <= 0.0:
                break
            time.sleep(wait)
        self.log.event(
            f"ready FAILED reason=no C2S 4008 after {attempt} attempts "
            f"in {READY_RETRY_WINDOW_SECONDS:.0f}s wire={self.wire_state()}")
        return False


def arm_start_gate(wire: WireTapLog, injector: Input, server: ServerLog,
                   host: Host | None, log: SceneLog,
                   timing: LoadingGateTiming | None = None) -> bool:
    """Only the ready guest may receive the host's explicit start command."""
    if not ReadyPillGate(wire, injector, log).run():
        return False
    if not server.wait_for("0FA8", READY_CONFIRM_SECONDS):
        log.event("ready FAILED reason=no 0FA8 after C2S 4008")
        return False
    log.event("ready guest 0FA8 confirmed (guest is ready)")
    if host is None:
        log.event("host start FAILED reason=no host bot")
        return False
    if timing is not None:
        timing.mark("gate_start")
    host.command("start")
    return True


class Host:
    """The room host bot: created before entry, driven by a command file."""

    def __init__(self, out_dir: Path, music_id: int, user_index_id: int,
                 log: SceneLog, start_delay: float = 20.0):
        self.out_dir = out_dir
        self.music_id = music_id
        self.user_index_id = user_index_id
        self.log = log
        self.start_delay = start_delay
        self.dir = out_dir / "host"
        self.dir.mkdir(parents=True, exist_ok=True)
        self.cmd_file = self.dir / "host.cmd"
        self.process: subprocess.Popen | None = None

    def start(self) -> None:
        self.cmd_file.write_text("", encoding="utf-8")
        self.process = subprocess.Popen(
            [sys.executable, str(SCRIPT_DIR / "wine-room-host.py"),
             "--out-dir", str(self.dir),
             "--user-index-id", str(self.user_index_id),
             "--music-id", str(self.music_id),
             "--hold", "600", "--start-delay", str(self.start_delay)],
            stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        (self.dir / "host.pid").write_text(f"{self.process.pid}\n", encoding="utf-8")
        self.log.event(f"host started pid={self.process.pid}")

    def command(self, token: str) -> None:
        with open(self.cmd_file, "a", encoding="utf-8") as handle:
            handle.write(token + "\n")
        self.log.event(f"host command queued {token}")

    def note_boundaries(self, log: SceneLog, label: str) -> None:
        """Log the host bot's pulse and keepalive witness for this run."""
        host_log = self.dir / "host.log"
        if not host_log.is_file():
            log.event(f"host boundary {label} no host.log")
            return
        lines = [
            line for line in host_log.read_text(encoding="utf-8").splitlines()
            if any(marker in line for marker in (
                "recreate", "keepalive", "guest JOINED", "room created",
            ))
        ]
        for line in lines[-12:]:
            log.event(f"host boundary {label} {line}")

    def wait_for_room(self, timeout: float = 30.0) -> bool:
        deadline = time.time() + timeout
        log_file = self.dir / "host.log"
        while time.time() < deadline:
            if log_file.is_file() and "host room created" in log_file.read_text(encoding="utf-8"):
                return True
            time.sleep(0.5)
        return False

    def stop(self) -> None:
        if self.process is None:
            return
        subprocess.run(
            ["kill", "-TERM", str(self.process.pid)], capture_output=True, timeout=10
        )
        try:
            self.process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            subprocess.run(["kill", "-KILL", str(self.process.pid)], capture_output=True)
        self.log.event("host stopped")


def hover_press_join(frames: Frames, injector: Input, server: ServerLog,
                     log: SceneLog, shots: Path, join_timeout: float) -> bool:
    """One #240 OPEN arm 1 stimulus: hover, capture the highlight, press.

    One stimulus per boot. The X warp settles the exe's own row highlight;
    the capture is the evidence that the hot zone is under the pointer.
    The press carries no SetCursorPos, so it lands on that same hovered
    control instead of a Wine-relative cursor position.
    """
    x, y = injector.cite("room-row-title")
    rest = frames.grab()
    injector.warp_pointer(x, y)
    time.sleep(0.6)
    frames.grab()
    delta = frames.row_highlight_delta(rest)
    frames.capture(shots / "room-row-hover.png")
    log.event(f"room row hover delta={delta:.2f} at ({x},{y})")
    injector.send_press()
    return server.wait_for("0BBA", join_timeout)


class StartCueObserver:
    """Frames and wire around the first song start, with no scene claim.

    The cue leg first inventories the joined room's controls, then probes
    the guest READY pill, then queues the host's explicit start command.
    Every poll names the wire frames since 0BBA; the distinct frame PNGs
    are observations for the later signature legs, not Loading/Playing
    evidence by themselves.
    """

    def __init__(self, frames: Frames, wire: WireTapLog, injector: Input,
                 host: Host, log: SceneLog, shots: Path) -> None:
        self.frames = frames
        self.wire = wire
        self.injector = injector
        self.host = host
        self.log = log
        self.shots = shots
        self.started_at = time.time()
        self.observations = ObservationRecorder(frames, shots, "waiting-cue")
        self.ready_sent = False
        self.host_started = False
        self.gate_logged = False

    @property
    def captures(self) -> int:
        return self.observations.count

    def poll(self, elapsed: float) -> None:
        name = self.observations.save_if_new()
        shot = f" shot={name}" if name else ""
        opcodes = ",".join(self.wire.opcodes_since(3002))
        self.log.event(
            f"cue t=+{elapsed:.1f}s label={self.frames.scene_label()} "
            f"mean={self.frames.mean_luma():.1f} wire={opcodes}{shot}"
        )
        if not self.gate_logged and self.wire.saw(4011):
            self.log.event("cue wire S2C 4011 seen (start gate answered)")
            self.gate_logged = True

    def run(self, seconds: float) -> None:
        self.log.event(
            f"cue discovery begin seconds={seconds:.1f}s "
            f"quiet={CUE_QUIET_SECONDS:.1f}s "
            f"host_start_at={CUE_HOST_START_SECONDS:.1f}s"
        )
        while time.time() - self.started_at < seconds:
            elapsed = time.time() - self.started_at
            if not self.ready_sent and elapsed >= CUE_QUIET_SECONDS:
                self.log.event("cue stimulus guest ready-pill (visible control)")
                self.injector.send_click("ready-pill")
                self.ready_sent = True
            if not self.host_started and elapsed >= CUE_HOST_START_SECONDS:
                self.log.event(
                    "cue stimulus host start command (host owns 4010 StartGame)")
                self.host.command("start")
                self.host_started = True
            self.poll(elapsed)
            time.sleep(1.0)
        opcodes = ",".join(self.wire.opcodes_since(3002))
        self.log.event(
            f"cue discovery end frames={self.captures} wire={opcodes}")
        self.host.note_boundaries(self.log, "start-cue")


def observe_start_cue(frames: Frames, wire: WireTapLog, injector: Input,
                      host: Host, log: SceneLog, shots: Path,
                      seconds: float) -> None:
    """Inventory the Waiting controls, then time the first start stimuli."""
    waiting_affordance_lines(frames, log)
    StartCueObserver(frames, wire, injector, host, log, shots).run(seconds)


def no_join_failure_message(join_mode: str) -> str:
    """Name the stimulus count that this join mode can actually send."""
    if join_mode == "hover-press":
        return "stage waiting FAILED reason=no 0BBA after one hover-press"
    return "stage waiting FAILED reason=no 0BBA after two joins"


def drive(arguments, frames: Frames, server: ServerLog, injector: Input,
          log: SceneLog, shots: Path, wire: WireTapLog,
          timing: LoadingGateTiming | None = None) -> list[str]:
    reached: list[str] = []
    targets = SCENE_TARGETS
    wanted = targets[: targets.index(arguments.target) + 1]
    if timing is None:
        out_dir = Path(arguments.attach)
        wire_path = (Path(arguments.wire_log) if arguments.wire_log
                     else out_dir / "wire" / "room-stage.log")
        timing = LoadingGateTiming(
            out_dir / "artifacts" / TIMING_FILE_NAME, wire_path)

    def close_timing() -> None:
        if not timing.is_recording:
            return
        timing.stop_wire()
        incomplete = timing.write()
        if incomplete:
            log.event(f"loading timing INCOMPLETE legs={','.join(incomplete)}")
        else:
            log.event(f"loading timing file={timing.path}")

    def board_ready() -> bool:
        frames.grab()
        return frames.board_is_up()

    # Name a modal before the board poll: a dialog covers the client, so no
    # amount of waiting can render a scene (#1176).
    frames.grab()
    if wine_component_prompt_is_up(frames.last):
        frames.capture(shots / PROBE_FAILURE_SHOT)
        log.event(stage_planet_failure_line(frames.last, PROBE_FAILURE_SHOT))
        return reached
    if not wait_until(board_ready, 150.0, 2.0):
        # Keep the failing framebuffer: a blind failure cannot be triaged.
        frames.capture(shots / PROBE_FAILURE_SHOT)
        log.event(stage_planet_failure_line(frames.last, PROBE_FAILURE_SHOT))
        return reached
    if not capture_scene(frames, log, shots, "planet", "probe:board"):
        frames.capture(shots / "probe-failure.png")
        return reached
    reached.append("planet")

    opened = False
    for attempt in range(1, 4):
        dismiss_popup(frames, injector, log, shots=shots)
        injector.send_click("easy-emblem")
        if server.wait_for("03EA", 30.0):
            opened = True
            break
        log.event(f"retry easy-emblem attempt={attempt} reason=no 03EA")
    if not opened:
        log.event("stage channel FAILED reason=no 03EA after three emblem clicks")
        frames.capture(shots / "probe-failure.png")
        return reached
    dismiss_popup(frames, injector, log, shots=shots)
    if not capture_scene(frames, log, shots, "channel", "server:03EA"):
        frames.capture(shots / "probe-failure.png")
        return reached
    reached.append("channel")
    if "room" not in wanted:
        return reached

    host = None
    wire_mash: WireMashArm | None = None
    if arguments.host_user_index_id:
        host = Host(Path(arguments.attach), arguments.music_id,
                    arguments.host_user_index_id, log,
                    arguments.host_start_delay)
        host.start()
        # The room must exist BEFORE the guest asks for the list: a room
        # created afterwards needs another 2005 event to reach the client
        # (docs/wine-boot.md, Attempt 12: entries land on fresh 2005 data).
        if not host.wait_for_room(40.0):
            log.event("host FAILED reason=no room created")
        else:
            log.event("host room created")
        time.sleep(2)
    try:
        def reopen_live_list() -> bool:
            """Force a fresh channel list after a dead dialog.

            A dialog that reopened without asking for the list again has
            blank rows and a dead enter face (docs/captures: planet-verify
            findings.md, "Reopen works cleanly only after a real family
            switch"). Switching family reconnects and re-requests, then the
            EASY emblem brings the list back.
            """
            log.event("reopen live channel list via family switch")
            injector.send_click("normal-emblem")
            time.sleep(3)
            injector.send_click("easy-emblem")
            if not server.wait_for("03EA", 25.0):
                return False
            dismiss_popup(frames, injector, log)
            return True

        def enter_room_stage() -> bool:
            for attempt in range(1, 4):
                dismiss_popup(frames, injector, log)
                injector.send_click("channel-enter")
                if server.wait_for("03EC", 15.0):
                    return True
                log.event(f"enter attempt {attempt} got no 03EC")
                if attempt == 1:
                    # The 07D2 room list can still be painting when the
                    # channel capture lands; repeat the same aim before
                    # forcing a family switch (which re-logs the session).
                    log.event("channel row settle retry (no family switch)")
                    time.sleep(3.0)
                    continue
                if attempt < 3 and not reopen_live_list():
                    log.event("reopen_live_list failed")
            return False

        def attempt_join() -> bool:
            if arguments.row_dismiss == "auto":
                if not dismiss_popup(frames, injector, log, tries=2):
                    log.event("join attempt with the message box still up")
            else:
                log.event("join attempt with row-dismiss=none (message box left up)")
            if arguments.join_mode == "hover-press":
                return hover_press_join(frames, injector, server, log, shots,
                                        arguments.join_timeout)
            injector.send_double_click("room-row-title")
            return server.wait_for("0BBA", arguments.join_timeout)

        entered = enter_room_stage()
        if not entered:
            log.event("stage room FAILED reason=no 03EC after two enter clicks")
            frames.capture(shots / "probe-failure.png")
            return reached

        # Capture the room stage on arrival: the stage itself is the scene
        # (its chrome replaces the board), while the hosted row inside it
        # needs a member/music poll (07DA/07E8) that can be ~36 s away or,
        # as this leg measured, may not come before the idle fuse returns
        # the client to the board.
        time.sleep(2)
        if not capture_scene(frames, log, shots, "room", "server:03EC"):
            frames.capture(shots / "probe-failure.png")
            return reached
        reached.append("room")
        if "waiting" not in wanted:
            return reached

        wire.note(log, "room stage entered")
        repaint = None
        if arguments.row_repaint == "recreate" and host is not None:
            # The idle fuse can return the client to the board before its
            # member/music poll paints the row. A host rebuild sends fresh
            # 2005 data while the guest sits on the room stage (Attempt 12).
            def repaint() -> None:
                host.command("recreate")
        room_wait = RoomPaintWait(
            frames, injector, wire, log, arguments.row_dismiss, server)
        painted = room_wait.run(40.0, repaint, arguments.repaint_delay)
        log.event(f"room row painted={painted}")
        if host is not None:
            host.note_boundaries(log, "row-paint")
        joined = painted and attempt_join()
        log.event(f"join attempt 1 joined={joined}")
        # The #240 OPEN arm 1 calls for one stimulus per boot. The warm
        # re-entry is the qualified dclick path's second attempt; the
        # hover-press experiment must not send a second press in one boot.
        if not joined and arguments.join_mode == "dclick":
            # Warm re-entry (docs/wine-boot.md, Attempt 13 "reliable loop"):
            # the idle stage fuse makes the client send FFF0 and authorise
            # again by itself, and the next room entry paints its row at
            # once from the cached room detail instead of waiting a fresh
            # 36 s poll.
            if server.wait_for("03EA", 150.0):
                dismiss_popup(frames, injector, log)
                warm_wait = RoomPaintWait(
                    frames, injector, wire, log, "auto", server)
                if enter_room_stage() and warm_wait.run(25.0):
                    joined = attempt_join()
                    log.event(f"join attempt 2 joined={joined}")
        if not joined:
            log.event(no_join_failure_message(arguments.join_mode))
            frames.capture(shots / "probe-failure.png")
            return reached
        if arguments.observe_waiting_seconds > 0:
            observe_waiting_transition(
                frames, wire, log, shots, arguments.observe_waiting_seconds)
            log.event("stage waiting NOT claimed reason=observation-only")
            return reached
        time.sleep(3)
        dismiss_popup(frames, injector, log)
        log.event(waiting_evidence_line(frames.waiting_metrics()))
        if not capture_scene(frames, log, shots, "waiting", "server:0BBA"):
            frames.capture(shots / "probe-failure.png")
            return reached
        reached.append("waiting")
        if arguments.cue_discover_seconds > 0:
            if host is None:
                log.event("cue discovery FAILED reason=no host bot")
            else:
                observe_start_cue(frames, wire, injector, host, log, shots,
                                  arguments.cue_discover_seconds)
            return reached
        if "loading" not in wanted:
            return reached

        # Wire-triggered tap arm (Leg 2 pan): taps start on the first
        # 4014 tick, NOT behind the Playing pixel capture, whose
        # Loading gate a 147-class badge miss never passes. Armed
        # before the host start command so no tick can slip past the
        # poll offsets; finished in the finally below while the
        # client is still booted.
        wire_mash_key = getattr(arguments, "playing_wire_mash_key", "")
        wire_mash_di_chart = getattr(
            arguments, "playing_wire_mash_di_chart", "")
        if wire_mash_key or wire_mash_di_chart:
            wire_path = (Path(arguments.wire_log) if arguments.wire_log
                         else Path(arguments.attach) / "wire"
                         / "room-stage.log")
            wire_mash = WireMashArm(
                wire_path, Path(arguments.server_log), arguments.account,
                wire_mash_key,
                getattr(arguments, "playing_wire_mash_delay_seconds", 0.0),
                getattr(arguments, "playing_wire_mash_interval_ms", 210),
                getattr(arguments, "playing_wire_mash_seconds", 45.0),
                log,
                (_di_feed_spawner(
                    injector, Path(arguments.attach),
                    Path(wire_mash_di_chart) if wire_mash_di_chart else None)
                 if getattr(arguments, "playing_wire_mash_di", False)
                    or wire_mash_di_chart
                 else injector.send_key_mash_xtest
                 if getattr(arguments, "playing_wire_mash_xtest", False)
                 else injector.send_key_mash),
                getattr(arguments,
                        "playing_wire_mash_cue_timeout_seconds",
                        WIRE_MASH_CUE_DEFAULT_TIMEOUT_SECONDS),
                hold_ms=getattr(arguments, "playing_wire_mash_hold_ms",
                                WIRE_MASH_HOLD_MS),
                scancode=getattr(arguments, "playing_wire_mash_scancode",
                                 False),
                focus=getattr(arguments,
                              "playing_wire_mash_xtest_focus", False))
            wire_mash.start()
            log.event(f"wire mash armed names={wire_mash_key} "
                      f"cue=first-4014 hold_ms={wire_mash.hold_ms} "
                      f"chart={wire_mash_di_chart or '-'} "
                      f"scancode={1 if wire_mash.scancode else 0}")
        timing.start_wire()
        # A tap arm must sample before the host's start command: ffmpeg needs
        # time to open the display, and the loader frame is short-lived.
        early_stream = (X11FrameStream(arguments.display)
                        if arguments.loading_tap else None)
        try:
            if not arm_start_gate(wire, injector, server, host, log, timing):
                frames.capture(shots / "probe-failure.png")
                return reached

            def loading_cue() -> bool:
                return (wire.saw_direction("C2S", C2S_LOADING_OPCODE)
                        or server.saw("0FAC"))

            stream = early_stream or X11FrameStream(arguments.display)
            try:
                if arguments.loading_tap:
                    probe = LoadingInputProbe(
                        stream, frames, log, shots, injector, wire,
                        arguments.loading_tap, LOADING_PROBE_TIMEOUT_SECONDS)
                    loading_reached = probe.run()
                else:
                    watcher = LoadingFrameWatch(
                        stream, frames, log, shots, loading_cue,
                        LOADING_PROBE_TIMEOUT_SECONDS, timing)
                    loading_reached = watcher.run()
            finally:
                stream.stop()
            if arguments.loading_tap and loading_reached:
                reached.append("loading")
            if arguments.loading_tap:
                return reached
        finally:
            if early_stream is not None:
                early_stream.stop()
            close_timing()
        if not loading_reached:
            return reached
        reached.append("loading")
        if "playing" not in wanted:
            return reached

        def poll_play() -> bool:
            frames.grab()
            lane, hud = frames.playing_metrics()
            opcodes = ",".join(wire.opcodes_since(3002))
            log.event(
                f"play observe lane={lane:.3f} hud={hud:.3f} "
                f"label={frames.scene_label()} wire={opcodes}")
            return frames.playing_is_up() and wire.saw(4014)

        if not wait_until(poll_play, PLAYING_TIMEOUT_SECONDS, 2.0):
            log.event("stage playing FAILED reason=no 4014 with play pixels")
            capture_probe_failure(frames, shots)
            return reached
        log.event(playing_evidence_line(frames.playing_metrics()))
        if not capture_scene(frames, log, shots, "playing", "server:4014"):
            frames.capture(shots / "probe-failure.png")
            return reached
        reached.append("playing")
        hold_seconds = getattr(arguments, "playing_hold_seconds", 0.0)
        mash_key = getattr(arguments, "playing_mash_key", "")
        mash_start = getattr(arguments, "playing_mash_start", 0.0)
        mash_end = getattr(arguments, "playing_mash_end", 0.0)
        if hold_seconds > 0:
            # A chart-time audio leg (e.g. pan-stepped strikes at a late
            # chart position) needs the tap to keep recording after the
            # scene capture; poll so the end of song (fail/clear) is timed
            # in the drive log against the wire.
            log.event(f"playing hold seconds={hold_seconds:.0f}")
            started = time.monotonic()
            deadline = started + hold_seconds
            last_poll = 0.0
            last_tap = -1.0
            while time.monotonic() < deadline:
                elapsed = time.monotonic() - started
                if mash_key and mash_start <= elapsed <= mash_end \
                        and elapsed - last_tap >= 0.8:
                    injector.send_key_tap(mash_key)
                    log.event(
                        f"playing mash key={mash_key} t=+{elapsed:.1f}s")
                    last_tap = elapsed
                if elapsed - last_poll >= 2.0:
                    frames.grab()
                    opcodes = ",".join(wire.opcodes_since(3002))
                    log.event(
                        f"playing hold t=+{elapsed:.1f}s "
                        f"label={frames.scene_label()} wire={opcodes}")
                    last_poll = elapsed
                time.sleep(0.25)
    finally:
        if wire_mash is not None:
            wire_mash.finish()
        if host is not None:
            host.stop()
    return reached


def drive_side_scenes(arguments, frames: Frames, server: ServerLog,
                      injector: Input, log: SceneLog, shots: Path,
                      wire: WireTapLog) -> list[str]:
    """Reach a #330 side scene; reuse the pinned planet->room walk if needed.

    The plan's last step names the reported scene. A room-side boot disables
    the host bot: these scenes need no room host, only the pinned lobby walk.
    """
    dismiss_stale_crash_report(frames, injector, log)
    plan = SIDE_PLANS[arguments.target]
    if plan.needs_room:
        room_arguments = argparse.Namespace(**vars(arguments))
        room_arguments.target = "room"
        room_arguments.host_user_index_id = 0
        reached = drive(room_arguments, frames, server, injector, log,
                        shots, wire)
        if "room" not in reached:
            return reached
    else:
        reached = []
        if not wait_until(lambda: board_ready(frames), 150.0, 2.0):
            frames.capture(shots / PROBE_FAILURE_SHOT)
            log.event(stage_planet_failure_line(frames.last, PROBE_FAILURE_SHOT))
            return reached
        if not capture_scene(frames, log, shots, "planet", "probe:board"):
            frames.capture(shots / "probe-failure.png")
            return reached
        reached.append("planet")
    if plan.prime_aim:
        injector.send_click(plan.prime_aim)
        time.sleep(1.0)
    reached.extend(execute_side_plan(plan, frames, injector, log, shots))
    return reached


def read_env(out_dir: Path, wine_prefix: str) -> dict:
    """The run's env (from rig-run.sh's env.sh) plus this process's own."""
    merged = dict(os.environ)
    env_file = out_dir / "env.sh"
    if env_file.is_file():
        for line in env_file.read_text(encoding="utf-8").splitlines():
            if line.startswith("export ") and "=" in line:
                key, value = line[len("export "):].split("=", 1)
                merged[key] = value.strip("'")
    if wine_prefix:
        merged["WINEPREFIX"] = wine_prefix
    return merged


def build_argument_parser() -> argparse.ArgumentParser:
    """One parser for the CLI and the seam tests that check its targets."""
    parser = argparse.ArgumentParser(prog="wine-scene")
    parser.add_argument("--attach", required=True)
    parser.add_argument("--display", required=True)
    parser.add_argument("--shots", default="")
    parser.add_argument("--target", default="loading",
                        choices=SCENE_TARGETS + list(SIDE_TARGETS))
    parser.add_argument("--music-id", type=int, default=757)
    parser.add_argument("--account", default="tester")
    parser.add_argument("--server-log",
                        default=str(Path.home() / "memoryer-local" / "server.log"))
    parser.add_argument("--host-user-index-id", type=int, default=3)
    parser.add_argument("--join-timeout", type=float, default=12.0)
    parser.add_argument("--observe-waiting-seconds", type=float, default=0.0,
                        help="poll frames and wire after a joined 0BBA without "
                             "claiming a Waiting scene (cue-discovery leg)")
    parser.add_argument("--cue-discover-seconds", type=float, default=0.0,
                        help="after a proven Waiting capture, inventory the "
                             "controls and observe the first song start")
    parser.add_argument("--host-start-delay", type=float, default=20.0,
                        help="host's automatic start delay after JOINED")
    parser.add_argument("--playing-mash-key", default="",
                        help="lane key to tap repeatedly during the "
                             "Playing hold (e.g. k for lane 5); empty "
                             "disables. A press sounds the lane's "
                             "candidate sample even when it does not rate "
                             "(empty-press arm, docs/audio-playing-cues-statics.md)")
    parser.add_argument("--playing-mash-start", type=float, default=0.0,
                        help="seconds after the Playing capture when "
                             "mashing starts")
    parser.add_argument("--playing-mash-end", type=float, default=0.0,
                        help="seconds after the Playing capture when "
                             "mashing stops")
    parser.add_argument("--playing-hold-seconds", type=float, default=0.0,
                        help="after the Playing capture, keep the song "
                             "running this long (polling frames and wire) "
                             "so the owned-sink tap covers late-chart "
                             "strikes; 0 stops at the capture")
    parser.add_argument("--playing-wire-mash-key", default="",
                        help="comma-separated lane keys to tap in one "
                             "helper process (e.g. k for lane 5, or a "
                             "rotation k,s,d,...); empty disables. The "
                             "train starts on the first 4014 wire tick "
                             "(or the server log's 0FAE line), not on a "
                             "pixel label, so a Loading-gate miss cannot "
                             "starve it (Leg 2 pan; the cue's monotonic "
                             "stamp lands in drive.log)")
    parser.add_argument("--playing-wire-mash-delay-seconds", type=float,
                        default=0.0,
                        help="seconds after the first 4014 tick before "
                             "tapping starts")
    parser.add_argument("--playing-wire-mash-interval-ms", type=int,
                        default=210,
                        help="helper sleep between taps (tap period is "
                             "this plus the 40 ms hold)")
    parser.add_argument("--playing-wire-mash-seconds", type=float,
                        default=45.0,
                        help="tap-train span after the delay")
    parser.add_argument("--playing-wire-mash-hold-ms", type=int,
                        default=WIRE_MASH_HOLD_MS,
                        help="key-down hold per tap in ms (default 40; "
                             "the registration probe uses 150)")
    parser.add_argument("--playing-wire-mash-scancode", action="store_true",
                        help="send KEYEVENTF_SCANCODE taps (keymashsc): "
                             "the exe judges lanes from its buffered "
                             "DirectInput keyboard, so virtual-key taps "
                             "may never register (Leg 2 follow-up)")
    parser.add_argument("--playing-wire-mash-xtest", action="store_true",
                        help="tap as XTEST fake keys on the run display "
                             "instead of the SendInput helper: Wine's "
                             "DirectInput keyboard driver reads X11 key "
                             "events, which SendInput never generates "
                             "(Leg 2 attempt-2 arm)")
    parser.add_argument("--playing-wire-mash-di", action="store_true",
                        help="feed lane taps through the #699 "
                             "DirectInput interposer instead of X11 or "
                             "SendInput: on the first 4014 cue the "
                             "drive atomically writes the rotation "
                             "feed the staged dinput.dll polls, so "
                             "taps enter via GetDeviceData, the path "
                             "FUN_00544ca0 drains (ev_3b04ec0e...)")
    parser.add_argument("--playing-wire-mash-di-chart", default="",
                        help="pinned note-head schedule ('<ms>:<dik>' "
                             "groups, from the Rust di-chart-schedule "
                             "over crates/o2jam-file + o2jam-game) "
                             "fed through the #699 interposer at exact "
                             "chart onsets instead of the blind "
                             "rotation; implies --playing-wire-mash-di, "
                             "and the lane-key argument then only "
                             "arms the first-4014 cue wait")
    parser.add_argument("--playing-wire-mash-xtest-focus",
                        action="store_true",
                        help="with --playing-wire-mash-xtest, first "
                             "XSetInputFocus the exe window so fake "
                             "keys route by keyboard focus, not only "
                             "the PointerRoot warp (focus "
                             "falsification vs the xt2 pack; the "
                             "chosen window is verified by "
                             "XGetInputFocus in drive.log)")
    parser.add_argument("--playing-wire-mash-cue-timeout-seconds",
                        type=float,
                        default=WIRE_MASH_CUE_DEFAULT_TIMEOUT_SECONDS,
                        help="how long to wait for the first 4014 tick "
                             "before the arm reports FAILED")
    parser.add_argument("--row-dismiss", choices=["auto", "none"],
                        default="auto",
                        help="auto clears the no-response modal; none keeps "
                             "the session whose OK button sends FFF0")
    parser.add_argument("--repaint-delay", type=float, default=0.0,
                        help="seconds from room entry before a host recreate")
    parser.add_argument("--wire-log", default="",
                        help="the run's pass-through wire log (defaults to "
                             "OUT_DIR/wire/room-stage.log)")
    parser.add_argument("--join-mode", choices=["dclick", "hover-press"],
                        default="dclick",
                        help="join stimulus: the qualified double-click or the "
                             "#240 OPEN arm 1 X-warp hover then one press")
    parser.add_argument("--row-repaint", choices=["none", "recreate"],
                        default="none",
                        help="host-side room rebuild that repaints the list from "
                             "fresh 2005 data (docs/wine-boot.md Attempt 12)")
    parser.add_argument("--wineprefix", default=os.environ.get("WINEPREFIX", ""))
    parser.add_argument("--no-host", action="store_true")
    parser.add_argument("--signature-selftest", choices=("match", "mismatch"),
                        help="feed a synthetic frame to the signature gate "
                             "and exit nonzero when it is refused")
    parser.add_argument("--loading-probe-selftest",
                        choices=("early-loader", "song-ended"),
                        help="feed a short frame sequence through the "
                             "Loading gate (hermetic seam for #1178)")
    parser.add_argument("--loading-input-probe-selftest",
                        choices=("loader-x", "song-ended"),
                        help="feed synthetic frames and wire through the "
                             "Loading X/back probe (hermetic seam for #611)")
    parser.add_argument("--loading-tap", choices=("x", "escape"),
                        help="tap this key on the first judged Loading frame "
                             "and keep before/after frames with the wire view")
    parser.add_argument("--timing-selftest", action="store_true",
                        help="write a synthetic four-leg timing TSV "
                             "(hermetic seam for #620)")
    parser.add_argument("--prompt-check", metavar="PNG",
                        help="print the stage-planet failure line for one "
                             "captured frame (hermetic seam for #1176)")
    return parser


def main() -> int:
    parser = build_argument_parser()
    arguments = parser.parse_args()
    if arguments.no_host:
        arguments.host_user_index_id = 0

    out_dir = Path(arguments.attach).resolve()
    if arguments.prompt_check:
        with Image.open(arguments.prompt_check) as image:
            frame = np.asarray(image.convert("RGB")).astype(np.int16)
        print(stage_planet_failure_line(frame, PROBE_FAILURE_SHOT))
        return 0
    if arguments.signature_selftest:
        return 0 if signature_selftest(arguments.signature_selftest, out_dir) else 1
    if arguments.loading_probe_selftest:
        return 0 if loading_probe_selftest(
            arguments.loading_probe_selftest, out_dir) else 1
    if arguments.loading_input_probe_selftest:
        return 0 if loading_input_probe_selftest(
            arguments.loading_input_probe_selftest, out_dir) else 1
    if arguments.timing_selftest:
        return 0 if loading_timing_selftest(out_dir) else 1
    shots = Path(arguments.shots) if arguments.shots else out_dir / "artifacts" / "screenshots"
    shots.mkdir(parents=True, exist_ok=True)
    log = SceneLog(out_dir / "drive.log")
    log.event(f"drive start display={arguments.display} target={arguments.target} "
              f"account={arguments.account} host_user={arguments.host_user_index_id}")
    # Probe frames are working pixels, not evidence: keep them out of the
    # run dir so the provenance manifest lists only the scene captures.
    probe_dir = Path(tempfile.mkdtemp(prefix="wine-scene-probe-"))
    frames = Frames(arguments.display, probe_dir)
    server = ServerLog(Path(arguments.server_log), arguments.account)
    wire = WireTapLog(Path(arguments.wire_log) if arguments.wire_log
                      else out_dir / "wire" / "room-stage.log")
    injector = Input(arguments.display,
                     read_env(out_dir, arguments.wineprefix), log)
    reached: list[str] = []
    try:
        if arguments.target in SIDE_TARGETS:
            reached = drive_side_scenes(
                arguments, frames, server, injector, log, shots, wire)
        else:
            reached = drive(
                arguments, frames, server, injector, log, shots, wire)
    finally:
        log.event(f"drive done reached={','.join(reached)} probe_dir={probe_dir}")
    return 0 if reached else 1


if __name__ == "__main__":
    sys.exit(main())
