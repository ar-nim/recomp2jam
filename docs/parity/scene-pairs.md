# Scene pairs — which client screens have a pinned exe frame

Backlog row 4. Base `56313a66`, Room pair port on `lane/scene-room-final`.
Method: `docs/parity-method.md`. Evidence:
`scripts/check-scene-parity.py` `PAIRS`/`FRAME_VERDICTS`, the 7.55 exe hash
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
and the capture docs named below. No exe was booted and no capture was made
in this lane.

A *pair* means a `PAIRS` row: an 800x600 `exe.png` under
`~/scratch/paired-shots-v3/states/<state>/`, an 800x600 `<our-shot>-native.png`
from `recomp2jam shots`, a USABLE frame, and structural SSIM ≥ 0.99.
A frame without a native companion, or a frame below the bar, is not a pair.

## Client screen inventory

`Screen` is the main-flow state machine (`crates/o2jam-shell/src/screen.rs`).
`SideScreen` is the lobby overlay set (`crates/o2jam-shell/src/screens/side.rs`);
five side screens share a `Screen` name and two (Payment, Tutorial) are
side-only. Both sets are listed below, so every screen the client can show
has one row.

<!-- scene-inventory:start -->
| Client screen | Enum | PAIR state | Exe frame path | Client shot | Frame verdict | Why no pair / gate value | Capture recipe |
|---|---|---|---|---|---|---|---|
| Avi | `Screen::Avi` | — | `~/scratch/avi-completion/win1/exe/artifacts/screenshots/avi-splash.png` (qualified; `docs/captures/journey-audit/287-avi.md`) | `avi.png` (400x300; no native) | not in `FRAME_VERDICTS` | No 800x600 native companion; splash frame is a cited pack artifact, not a `states/` pair | R-AVI |
| Channel | `Screen::Channel` | `channel` | `~/scratch/paired-shots-v3/states/channel/exe.png` | `channel-native.png` | USABLE | Pair; 0.9913 | — |
| Room | `Screen::Room` | `room` | `~/scratch/paired-shots-v3/states/room/exe.png` | `room-native.png` (0.9937); `room.png` (400x300 preview) | USABLE | Pair; 0.9937 after the sheet-baked inactive chrome rest, exe notice bytes and fallback rank | R-ROOM |
| Waiting | `Screen::Waiting` | `waiting-master`, `music-select` | `~/scratch/paired-shots-v3/states/waiting-master/exe.png`, `music-select/exe.png`; `waiting-guest/exe.png` | `waiting-master-native.png`, `musicselect-native.png` (pairs); `waiting.png`, `waiting-guest.png` (previews) | USABLE | Pairs; 0.9904 / 0.9905; `waiting-guest` has only a preview | R-WAIT |
| Loading | `Screen::Loading` | — | `~/scratch/paired-shots/states/loading-gate/exe.png`; `~/scratch/p347-ab/pack/frames/ref/loading.png` (`docs/captures/journey-audit/292-loading.md`) | `loading.png` (400x300; no native) | not in `FRAME_VERDICTS` | No native companion; cited Loading frame is a different scenario from the walked shot | R-LOAD |
| Playing | `Screen::Playing` | — | No frame under `~/scratch/paired-shots*/states`; `~/scratch/p378/guest-playing-1/guest/artifacts/screenshots/guest-playing-entry.png` (`docs/captures/journey-audit/293-playing.md`) | `playing-native.png` | not in `FRAME_VERDICTS` | Only a 3KEY guest pack exists; it measures 0.4928 against our 7KEY shot, and the exe 7KEY highway remained unpainted (#326) | R-PLAY |
| Result | `Screen::Result` | — | No frame (`docs/captures/journey-audit/294-result.md`: no provenance-backed exe Result frame; the 4x3 photo is not a frame) | `result-native.png` | — | No exe frame; no gate row | R-RESULT |
| Planet | `Screen::Planet`, `SideScreen::Planet` | `planet` | `~/scratch/paired-shots-v3/states/planet/exe.png` | `planet-native.png` | USABLE | Pair; 0.9976 | — |
| Lanking | `Screen::Lanking`, `SideScreen::Lanking` | — | `~/scratch/paired-shots-v3/states/lanking/exe.png` — **not a Lanking frame** (`docs/lanking.md`) | `lanking-native.png` | MISLABELLED | The directory shows Item Shop entry; 0.4045 against our ranking board. No valid exe ranking frame exists | R-LANK |
| MyRoom | `Screen::Myroom`, `SideScreen::MyRoom` | `myroom` | `~/scratch/paired-shots-v3/states/myroom/exe.png` | `myroom-native.png` | USABLE | Pair; 0.9907 | — |
| Shop | `Screen::Shop`, `SideScreen::Shop` | `itemshop-entry`, `itemshop-cart` | `~/scratch/paired-shots-v3/states/itemshop-entry/exe.png`, `itemshop-cart/exe.png` | `shop-native.png`, `shop-cart-native.png` | USABLE | Both pairs pass: entry 0.9920 after the staged-geometry read (`docs/parity/itemshop-entry-pair.md`), cart 0.9921 after the exe phase-9 port (`docs/parity/shop-cart-pose.md`). The ≥0.99 rig states in `~/scratch/paired-shots-v6` are rig legs, not `recomp2jam shots` | R-SHOP |
| MusicShop | `Screen::MusicShop`, `SideScreen::MusicShop` | `musicshop` | `~/scratch/paired-shots-v3/states/musicshop/exe.png` | `musicshop-native.png` | USABLE | Pair; 0.9906 | — |
| Payment | `SideScreen::Payment` | — | `~/scratch/paired-shots-v3/states/payment/exe.png`; `~/scratch/side-scenes/b8-cash/artifacts/screenshots/cash-charge.png` (`docs/captures/journey-audit/296-payment.md`) | `payment-native.png` | UNUSABLE | Wine could not render the web surface (black rectangle); 0.9195, and a bad frame is refused before SSIM | R-PAY |
| Tutorial | `SideScreen::Tutorial` | — | `~/scratch/paired-shots-v3/states/tutorial/exe.png`; `~/scratch/side-scenes/b7-tutorial/artifacts/screenshots/tutorial.png` (`docs/captures/journey-audit/313-tutorial.md`) | `tutorial-native.png` | USABLE | Native companion exists, but measures 0.9875 (v3) / 0.9878 (B7), below 0.99 | R-TUT |
<!-- scene-inventory:end -->

## Other pinned states with a verdict, but no client native companion

These are dialogs or scenario variants, not `Screen`/`SideScreen` values. They
stay in `FRAME_VERDICTS` so a mislabelled or unusable frame can never enter
`PAIRS` by accident.

| Verdict state | Frame path under `~/scratch/paired-shots-v3/states/` | Client shot | Verdict |
|---|---|---|---|
| `channel-popup` | `channel-popup/exe.png` | `channel.png` (preview only) | USABLE |
| `room-no-hover` | `room-no-hover/exe.png` | `room-native.png` (0.9937 after the Room pair) | USABLE |
| `create-room` | `create-room/exe.png` | `room.png` (preview only) | USABLE |
| `waiting-master` | `waiting-master/exe.png` | `waiting-master-native.png` (0.9904; paired) | USABLE |
| `waiting-guest` | `waiting-guest/exe.png` | `waiting-guest.png` (preview only) | USABLE |
| `music-select` | `music-select/exe.png` | `musicselect-native.png` (0.9905; paired) | USABLE |
| `options-key` | `options-key/exe.png` | `options.png` (preview only) | USABLE |
| `lanking` | `lanking/exe.png` | `lanking-native.png` (0.4045) | MISLABELLED |
| `payment` | `payment/exe.png` | `payment-native.png` (0.9195) | UNUSABLE |

## Scene measurements behind the `PAIRS` rows (9 states)

The scripted native shot set was regenerated at this base with
`target/debug/recomp2jam shots --out-dir DIR` (env: `CARGO_MANIFEST_DIR` and
`O2JAM_INSTALL_ROOT` unset). Every USABLE frame with an 800x600 native
companion was measured with the checker's own structural SSIM:

| Frame state | Native shot | Structural SSIM | Bar 0.99 |
|---|---|---:|---|
| `room` | `room-native.png` | 0.9667 at the restored native shot; 0.9831 after the pinned scenario; 0.9937 after the sheet-baked rest, exe notice bytes and fallback rank | PASS (0.9937) |
| `itemshop-entry` | `shop-native.png` | 0.671 legacy rust leg / 0.7804 earlier native → 0.9920 after the staged-geometry read | PASS (0.9920) |
| `itemshop-cart` | `shop-native.png` at base; `shop-cart-native.png` before/after the cart pose port | 0.5939 / 0.9848 / 0.9921 | PASS (0.9921) |
| `tutorial` | `tutorial-native.png` | 0.9875 | FAIL |
| `music-select` | `musicselect-native.png` | 0.9905 after the scenario port | PASS (paired) |
| `lanking` | `lanking-native.png` | 0.4045 | FAIL (MISLABELLED) |
| `payment` | `payment-native.png` | 0.9195 | FAIL (UNUSABLE) |
| `planet` | `planet-native.png` | 0.9976 | PASS (already paired) |
| `channel` | `channel-native.png` | 0.9913 | PASS (already paired) |
| `musicshop` | `musicshop-native.png` | 0.9906 | PASS (already paired) |
| `myroom` | `myroom-native.png` | 0.9907 | PASS (already paired) |
| `waiting-master` | `waiting-master-native.png` | 0.9904 | PASS (new pair) |
| `music-select` | `musicselect-native.png` | 0.9905 | PASS (paired) |

The music-select gap was mostly scenario: caching the dialog instead of opening it moved structural SSIM 0.4089 → 0.9520; the later scenario port reached 0.9905 and the state entered `PAIRS` (`docs/parity/musicselect-native-scene.md`). Room reached the bar at 0.9937 once inactive `0x1320` chrome rested on the bound `State_Room.ojs` sheet (#113 state dispatch at file `0xf6a30`), the notice head used the exe's own CP949 literal and the rank well printed its fallback. The residual avatar and chat scenario differences stay OPEN in `docs/parity/room.md`.

The cart gap was the set-card animation phase, not glyph shape: the
exe's CAvatar paint selects one frame per 66 ms step from a 48-step
phase counter (file `0x12b9b0`); the pinned cart frame samples frame 9
while the entry frame samples frame 21. The cart shot restages the
card bodies at that frame before painting. See
`docs/parity/shop-cart-pose.md`; no font raster was touched.

The rig states that reached the bar (`tutorial` in v5; `itemshop-entry`
and `waiting-master` in v6) came from rig legs, which write
`states/<state>/rust.png`, not from `recomp2jam shots`. A rig frame alone
cannot satisfy `PAIRS` as the gate is written. The entry row was added only
after a fresh `recomp2jam shots` native frame measured 0.9920 against the
pinned v3 exe frame; the region read is in `docs/parity/itemshop-entry-pair.md`.

## Capture recipes

Quoted from `docs/rig-runbook.md` (§ Standard run, § Wine leg, § AFK runner,
§ Boot/drive/aim/observe, § Loading gate timing). Every recipe uses a private
display and a per-run null audio sink; both legs share one Memoryer, and the
run's `memoryer_pid`/`memoryer_boot_epoch` must match or the pair is void.
Finish every exe leg with:

```sh
scripts/rig-run.sh stop OUT
scripts/rig-provenance.sh emit OUT --producer <binary> --producer-kind exe \
    --producer-version 7.55 --capture-tool ffmpeg
scripts/run-manifest.sh verify OUT
scripts/rig-provenance.sh cite OUT --claim exe
```

- **R-AVI** — runbook boot/drive plus the splash-specific watcher in
  `docs/captures/journey-audit/287-avi.md`:
  `scripts/rig-run.sh run :161 OUT -- rig-wine.sh launch argv.txt`,
  `watch-key.py` (winegcc `sikey.exe.so` SendInput on the second splash),
  `wine-scene.py --attach OUT --target planet`, `rig-run.sh stop`.
  Next step: stage a full-native companion so the cited splash frame can
  enter `PAIRS`.
- **R-ROOM** — `scripts/rig-wine-run.sh OUT_DIR --target room|loading --display :N`
  with `--target room`; the runbook calls this Wine leg "qualified to the
  room stage".
- **R-WAIT** — `scripts/rig-run.sh run <display> <out-dir> -- <binary> [args...]`
  then `scripts/planet-to-waiting.sh --attach <out-dir> --display :N`.
  Dismiss the blue NORMAL-mode popup before any canvas click
  (`scripts/lib/planet_popup.py`, OK face `(400,365)`). Guest and song-panel
  states need the two-session path; the runbook has no single exact command
  for the guest seat, so that arm stays OPEN.
- **R-LOAD** — `scripts/rig-wine-run.sh OUT_DIR --target loading --display :N
  --music-id ID`; `scripts/wine-scene.py --attach OUT --display :N` streams
  x11grab at 10 fps from before the 4012 cue and keeps the first frame whose
  Loading boxes pass. Proof boot: `:150`,
  `artifacts/screenshots/loading.png` sha256
  `454af50a8dd800d95f3893d72d942c7a149df5bf90a3afb8982508f6673eb668`.
- **R-PLAY** — `scripts/rig-afk.sh OUT_DIR --pair native --scene-script
  scripts/planet-to-waiting.sh --target playing --music-id ID --inject-keys
  lane-0,lane-3,... --inject-count N --min-frames N --display :N`. The runbook
  requires one shared input trace (`recomp2jam-input-v1`) and records the
  trace ID in both manifests. The Wine leg stops at Loading (render-thread
  wedge, #326), so a 7KEY exe highway frame has no qualified recipe yet.
- **R-RESULT** — no recipe: the runbook's AFK runner accepts
  `--target loading|playing` only, and the Result audit says all reused packs
  stop before Result. Next step: extend the drive to a 4018 Result frame,
  then quote that command here before claiming a pair.
- **R-LANK** — no recipe: `docs/lanking.md` records static refutation of every
  exe entry control and wire word; the runbook names no Lanking drive. A new
  live entry path must be found before a frame can be captured and relabelled.
- **R-SHOP, R-PAY, R-TUT** — no per-side command exists in the runbook. Its
  generic leg applies: `scripts/rig-run.sh run <display> <out-dir> -- <binary>
  [args...]`, then `scripts/planet-to-waiting.sh --attach <out-dir> --display
  :N`, aim from staged BND rects (`scripts/rig-drive.sh`), observe with
  `scripts/wine-scene.py --attach OUT --display :N`. The B7 tutorial pack adds
  the Room FIRSTSTEP click `(689,16)`; the B8 payment pack adds the Item Shop
  cash-charge plate `(92,355)`. Next step: pin the side-entry drive for each
  state as an exact command, with the same scenario on both legs, before
  adding a `PAIRS` row.

## Guards

`crates/o2jam-shell/tests/scene_pairs_inventory.rs` reads the inventory
between the markers above. It fails if a `Screen`/`SideScreen` variant, a
`PAIRS` state or a refused frame verdict is not listed, so a new screen
cannot silently inherit an absent frame. The scene parity gate itself still
checks size, frame verdict and the 0.99 bar on the six existing rows.
