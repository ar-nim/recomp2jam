//! Deterministic guards for the rig's NORMAL-mode popup detector (#497).
//!
//! Live chain: `scripts/planet-to-waiting.sh` and `scripts/rig-wave.py` call
//! `scripts/lib/planet_popup.py` / `scripts/lib/popup_state.py`, which decide
//! whether a fresh frame licenses the OK click before the Planet -> Channel
//! transition. These tests write synthetic frames and drive that exact query;
//! no Wine, Memoryer, display, or game data is used.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

const FIXTURE_SCRIPT: &str = r#"
import sys
from pathlib import Path

from PIL import Image, ImageDraw

sys.path.insert(0, sys.argv[1])
import popup_state

out = Path(sys.argv[2])
body = (0, 105, 165)
ok_plate = (181, 178, 181)
board = (33, 26, 52)
left, top, right, bottom = popup_state.NORMAL_MODE_NOTICE.box
aim = popup_state.aim("normal-mode-ok")
half_width = 8  # fixture geometry measured from the cited capture, not code

for name, with_ok_face in (("captured-notice.png", True), ("blue-lookalike.png", False)):
    image = Image.new("RGB", (800, 600), board)
    ImageDraw.Draw(image).rectangle((left, top, right - 1, bottom - 1), fill=body)
    if with_ok_face:
        ImageDraw.Draw(image).rectangle(
            (aim.x - half_width, aim.y - half_width,
             aim.x + half_width, aim.y + half_width),
            fill=ok_plate,
        )
    image.save(out / name)
"#;

const SCORE_SCRIPT: &str = r#"
import sys
from pathlib import Path

sys.path.insert(0, sys.argv[1])
import popup_state

frame = Path(sys.argv[2])
adapter = popup_state.ImageFrameAdapter.from_path(frame)
state = popup_state.query_popup(popup_state.NORMAL_MODE_NOTICE, adapter)
print(f"{state.score:.3f} {state.body_score:.3f}")
"#;

struct FixtureDir {
    path: PathBuf,
}

impl Drop for FixtureDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

impl FixtureDir {
    fn new(scenario: &str) -> FixtureDir {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock is after the epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("channel-popup-{scenario}-{nanos}"));
        fs::create_dir_all(&path).expect("fixture dir");
        FixtureDir { path }
    }

    fn frame(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .canonicalize()
        .expect("repo root resolves")
}

fn python(args: &[&str]) -> Output {
    Command::new("python3")
        .args(args)
        .output()
        .expect("python3 runs the popup detector")
}

fn fixtures(scenario: &str) -> FixtureDir {
    let dir = FixtureDir::new(scenario);
    let lib = repo_root().join("scripts/lib");
    let output = python(&[
        "-c",
        FIXTURE_SCRIPT,
        lib.to_str().expect("lib path is UTF-8"),
        dir.path.to_str().expect("fixture path is UTF-8"),
    ]);
    assert!(
        output.status.success(),
        "fixture writer failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    dir
}

fn detect(frame: &Path) -> String {
    let helper = repo_root().join("scripts/lib/planet_popup.py");
    let output = python(&[
        helper.to_str().expect("helper path is UTF-8"),
        "check",
        frame.to_str().expect("frame path is UTF-8"),
    ]);
    assert!(
        output.status.success(),
        "detector failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("detector prints ASCII")
        .trim()
        .to_owned()
}

fn scores(frame: &Path) -> (String, String) {
    let lib = repo_root().join("scripts/lib");
    let output = python(&[
        "-c",
        SCORE_SCRIPT,
        lib.to_str().expect("lib path is UTF-8"),
        frame.to_str().expect("frame path is UTF-8"),
    ]);
    assert!(
        output.status.success(),
        "score query failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).expect("score query prints ASCII");
    let words: Vec<_> = text.split_whitespace().collect();
    assert_eq!(words.len(), 2, "score query prints two numbers: {text}");
    (words[0].to_owned(), words[1].to_owned())
}

/// OPEN DEVIATION: synthetic PNG fixture colors (`body (0,105,165)`, `ok_plate
/// (181,178,181)`, `board (33,26,52)`, `half_width` 8) and the Python detector's
/// score thresholds/three-decimal output are capture- and script-pinned, not exe
/// statics. Separately, the exe gate inside `FUN_0048e280` (VA `0x48e280`, file
/// `0x8e280`, `ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`)
/// is a DOWNLOAD-ACTIVE gate, NOT a relay gate: at VA `0x48e2aa` it loads
/// `ECX = [0x77a868]` (the download manager singleton, not the relay object)
/// before calling `FUN_004f7a10` (which returns `this + 0x58`), and when `+0x58 == 1`
/// posts type-1 notice `0x647210` (CP949 "song download active" caption, not a
/// relay caption) via `FUN_00478c90(1,0,0x647210,0)` and returns before family
/// radio select, `FUN_0058c640`/`FUN_0058c6c0` connect and `0x1b` post
/// (`ev_60cffcb9882b23dc6a036174e5f931e94d925c61b629994987237635e043cba2`,
/// `ev_78e2feed5e17e5fdf9ffc699accbd6602e69626ac37aac165a3780043d798590`,
/// `ev_96f1880c8b1b7e1119a1b2a17f71c36f1470d4d391065af125eabcb73c01ba66`,
/// fresh byte read `ev_36b4b7095a587f588d2d07dc403bac9a08158eefd20ff076e36cd4eca75c480d`).
/// The real relay-down flag is `[0x768358 + 0x10410]` and the NORMAL-only caption
/// is `0x644d98` (`ev_e5f411b61af64bbb7ad38c86234c53dee0f55bbf761783af41b792081139f24f`,
/// `ev_df13fd9cd450b54c41f61f7b793b84d5a5c3ae2f1517f2715a52f48fe4da6631`), used by
/// Live Battle refusal arms, not by `0x48e280`. Also batch
/// `ev_1e9f6e90e155ef89432414b07049f45146a910e4a1e6608882d9846bd60aa964`.
/// Retro #490 (boot 3 blind channel click with notice up).
/// next evidence step: pin type-1 sheet placement and OK child rect for the download-active notice `0x647210` (and separately pin the `[0x768358+0x10410]` relay gate's own notice `0x644d98` rect) from `FUN_00478c90` type-1 open statics and derive detector body/brush colors from GDI statics (#916)
#[test]
fn captured_notice_fixture_admits_the_ok_click_after_the_exe_notice_gate() {
    let dir = fixtures("captured-notice");
    let frame = dir.frame("captured-notice.png");

    assert_eq!(
        detect(&frame),
        "up",
        "blue body plus its pinned OK face is a modal"
    );
    let (admitted, body) = scores(&frame);
    assert_eq!(
        admitted, "1.000",
        "an admitted click sees the raw body score"
    );
    assert_eq!(body, "1.000", "synthetic body fills the pinned box");
}

/// OPEN DEVIATION: blue promo look-alike colors and `half_width` 8 come from a
/// capture-derived fixture composition, and `1.000`/`0.000` scores and `up`/`down`
/// strings belong to the Python `popup_state.py`/`planet_popup.py` harness
/// contract — none are exe code rules. Related exe gate in `FUN_0048e280`
/// (VA `0x48e280`, file `0x8e280`) is a DOWNLOAD-ACTIVE gate, not a relay gate:
/// `ECX = [0x77a868]` (download manager) before `FUN_004f7a10` (`this+0x58`) == 1
/// posts download-active notice at VA `0x647210` and skips the channel connect
/// path (`ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`,
/// `ev_60cffcb9882b23dc6a036174e5f931e94d925c61b629994987237635e043cba2`,
/// `ev_78e2feed5e17e5fdf9ffc699accbd6602e69626ac37aac165a3780043d798590`,
/// caption bytes `ev_36b4b7095a587f588d2d07dc403bac9a08158eefd20ff076e36cd4eca75c480d`).
/// Real relay flag is `[0x768358 + 0x10410]` with NORMAL-only caption `0x644d98`
/// (`ev_e5f411b61af64bbb7ad38c86234c53dee0f55bbf761783af41b792081139f24f`,
/// `ev_df13fd9cd450b54c41f61f7b793b84d5a5c3ae2f1517f2715a52f48fe4da6631`).
/// Retro #490 (boot 1 blind emblem click, boot 2 no `03EA`); refusing OK face
/// also stops `dismiss_popup` from blind-clicking a look-alike.
/// next evidence step: pin exe notice sheet OK child rect and GDI body/brush color from `CInformation`/type-1 dialog open statics so blue-promo false-positive geometry is derived from the exe sheet rather than capture boxes (#916)
#[test]
fn blue_promo_lookalike_fixture_refuses_the_ok_click_and_zeroes_the_score() {
    let dir = fixtures("blue-lookalike");
    let frame = dir.frame("blue-lookalike.png");

    assert_eq!(
        detect(&frame),
        "down",
        "blue body alone cannot admit a click"
    );
    let (admitted, body) = scores(&frame);
    assert_eq!(admitted, "0.000", "a refused frame cannot drive dismissal");
    assert_eq!(body, "1.000", "the fixture really is a blue look-alike");
}
