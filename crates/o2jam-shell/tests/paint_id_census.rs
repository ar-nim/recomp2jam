//! Bulk guard for declared paint ids across every stageable scene.
//!
//! The 7.55 control lists declare `IMAGE`, `TEXT`, `BACK`, and
//! `DIALOG` ids. For each block the client can stage, every declared
//! id must carry a control code on a placement with a positive rect,
//! or be listed as OPEN with a reason in that scene's coverage file
//! under `docs/parity/coverage/`. A staged code with a zero rect is
//! not ink. Unknown ids fail the test; so does a stale ledger row.
//! With `PAINT_CENSUS_PRINT_OPEN=1`, the test also prints the ledger
//! tables that `scripts/gen-paint-census-open.py` writes to the docs.
//! Archives absent: the test prints its SKIP line and returns.
//! Never embeds asset bytes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use o2jam_file::data_root::{checkout_install_root, install_root, pack_dir_for_test};
use o2jam_file::{
    decode_control_text, find_opi_entry, opi_entry_body, parse_control_list, parse_opi, ControlList,
};
use o2jam_shell::staging::{
    read_install_archives, stage_change_nickname_sheet, stage_change_title_sheet,
    stage_conference_sheet, stage_dialog, stage_emotion_sheet, stage_event_sheet,
    stage_gift_view_sheet, stage_messenger_sheet, stage_music_info_sheet, stage_question2_sheet,
    stage_shopping_bag_add_sheet, stage_skill_info_sheet, stage_state, stage_whisper_sheet, Dialog,
    MessengerSheet, StageContext, StagingArchive, State, CHANGENICKNAME_DIALOG_BLOCK,
    CHANGETITLE_DIALOG_BLOCK, CONFERENCE_DIALOG_BLOCK, DIALOG_TABLE, EMOTION_DIALOG_BLOCK,
    EVENT_DIALOG_BLOCK, GIFTVIEW_DIALOG_BLOCK, MESSENGER_SHEETS, MUSICINFO_DIALOG_BLOCK,
    PARKED_DIALOG_TABLE, QUESTION2_DIALOG_BLOCK, SKILLIINFO_DIALOG_BLOCK, STAGE_TABLE,
    WHISPER_DIALOG_BLOCK,
};

/// Named in SKIP output and in every ledger assertion message.
const TEST_NAME: &str = "paint_declared_ids_are_staged_or_documented_open";

/// Set by the doc generator to ask for machine-readable ledger tables.
const PRINT_MODE_ENV: &str = "PAINT_CENSUS_PRINT_OPEN";
const TABLE_MARKER: &str = "PAINT_CENSUS_TABLE";
const OPEN_MARKER: &str = "PAINT_CENSUS_OPEN";

/// Reason for an id whose code is staged at an all-zero rect. The exe
/// skips the rect getter without a bind flag (`FUN_0048a620`, file
/// `0x8a620`); a placement at frame origin cannot ink.
const Z_REASON: &str = "Z: declared with no geometry; the block stages a code and a zero rect";

/// Census role for declared ids whose ink is written only at runtime.
/// They stay OPEN in the staged-id table; OPEN no longer implies that a
/// rect source is missing (evidence: `docs/playing-digits.md` §1).
const RUNTIME_INK_REASON: &str = "R: runtime ink, never staged:";

/// The 19 `STATE_PLAYING` ids with a pinned runtime painter and no rect
/// source in the 7.55 control list or `.bnd`.
const PLAYING_RUNTIME_INK_IDS: &[&str] = &[
    "IDC_IMAGE_SPLAY_LIFEGAUGE",
    "IDC_IMAGE_SPLAY_LIFEGAUGE1",
    "IDC_IMAGE_SPLAY_LIFEGAUGE2",
    "IDC_IMAGE_SPLAY_LIFEGAUGE3",
    "IDC_IMAGE_SPLAY_LIFEGAUGE4",
    "IDC_IMAGE_SPLAY_LIFEGAUGE5",
    "IDC_IMAGE_SPLAY_LIFEGAUGE6",
    "IDC_IMAGE_SPLAY_LIFEGAUGE7",
    "IDC_IMAGE_SPLAY_LIFEGAUGE8",
    "IDC_IMAGE_SPLAY_LIFEGAUGE_BACK",
    "IDC_IMAGE_SPLAY_NOTECOMBONUM1",
    "IDC_IMAGE_SPLAY_NOTECOMBONUM2",
    "IDC_IMAGE_SPLAY_NOTECOMBONUM3",
    "IDC_IMAGE_SPLAY_NOTECOMBONUM4",
    "IDC_IMAGE_SPLAY_NOTE_LNCOMBONUM1",
    "IDC_IMAGE_SPLAY_NOTE_LNCOMBONUM2",
    "IDC_IMAGE_SPLAY_NOTE_LNCOMBONUM3",
    "IDC_IMAGE_SPLAY_NOTE_LNCOMBONUM4",
    "IDC_IMAGE_SPLAY_NOTE_LNCOMBONUM_EFFECT",
];

const INTERFACE_LIST: &str = "ControlList_Interface.txt";
const PLAYING_LIST: &str = "ControlList_Playing.txt";

const CENSUS_HEADING: &str = "## Paint-id census";
const OPEN_HEADING: &str = "### OPEN paint ids";

/// Which production call stages a block's placements. `None` means
/// the archive declares the block but the client has no staging row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StageTarget {
    State(State),
    Dialog(Dialog),
    Messenger(MessengerSheet),
    ShoppingBagAdd,
    /// `DIALOG_MUSICINFO`: the exe mounts it from message type `0x17`
    /// (file `0x76330`); our client parks its bind rects at boot.
    MusicInfo,
    /// `DIALOG_GIFTVIEW`: a 5018 answer posts scene type `0xc` (file
    /// `0x90950`); our client parks its bind rects at boot.
    GiftView,
    /// `DIALOG_EMOTION`: Waiting's type-`0xb` mount (file `0x4b81e0`);
    /// our client parks its bind rects at boot.
    Emotion,
    /// `DIALOG_SKILLIINFO`: Shop/MyRoom type-`0xd` mount (files
    /// `0x499760`/`0x4a3ee0`); our client parks its bind rects at boot.
    SkillInfo,
    /// `DIALOG_CHANGENICKNAME`: Shop/MyRoom type-`0xe` mount (files
    /// `0x9d560`/`0xa54e0`); our client parks its bind rects at boot.
    ChangeNickname,
    /// `DIALOG_CHANGETITLE`: type-`0xa` pump mount (file `0x59210`);
    /// our client parks its bind rects at boot.
    ChangeTitle,
    /// `DIALOG_WHISPER`: Room type-`0x9` mount (file `0x8fb40`);
    /// our client parks its bind rects at boot.
    Whisper,
    /// `DIALOG_QUESTION2`: Waiting type-`0x3` mount (file `0xb8b90`);
    /// our client parks its bind rects at boot.
    Question2,
    /// `DIALOG_EVENT`: Room type-`0x13` mount (file `0x8fd20`);
    /// our client parks its bind rects at boot.
    Event,
    /// `DIALOG_CONFERENCE`: Room type-`0x14` mount (file `0x8fd20`);
    /// our client parks its bind rects at boot.
    Conference,
}

/// One block of the census, its coverage file, and its staging seam.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Scene {
    block: String,
    doc: &'static str,
    target: Option<StageTarget>,
    playing: bool,
}

/// Declared ids with their control codes. A `SET` clone keeps the
/// member's code, so code membership is the staged-id test.
type DeclaredIds = BTreeMap<String, u32>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Counts {
    declared: usize,
    resolved: usize,
    open: usize,
}

#[derive(Debug, Default)]
struct CensusDoc {
    rows: BTreeMap<String, Counts>,
    open: BTreeMap<(String, String), String>,
}

/// One scene's derived ledger, ready to be printed in doc table shape.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SceneLedger {
    doc: &'static str,
    census_row: String,
    open_rows: Vec<String>,
}

fn coverage_doc(state: State) -> &'static str {
    match state {
        State::Room => "room.md",
        State::Channel => "channel.md",
        State::Waiting => "waiting.md",
        State::Shop => "item-shop.md",
        State::MusicShop => "music-shop.md",
        State::MyRoom => "myroom.md",
        State::Planet => "planet.md",
        State::Lanking => "lanking.md",
        State::Result => "result.md",
        State::Payment | State::Payment2 => "payment.md",
        State::Playing => "playing.md",
        State::Avi => "avi.md",
        State::Loading => "loading.md",
        State::Tutorial => "tutorial.md",
    }
}

/// A declared block with no stage call lands in the dialog ledger.
/// Every `STATE_*` block the client stages has its own `State` row
/// and never reaches this fallback.
fn parked_doc(_block: &str) -> &'static str {
    "dialogs.md"
}

fn stage_scenes() -> Vec<Scene> {
    let mut out = Vec::new();
    for row in STAGE_TABLE {
        if let Some(block) = row.block {
            out.push(Scene {
                block: block.to_owned(),
                doc: coverage_doc(row.state),
                target: Some(StageTarget::State(row.state)),
                playing: matches!(row.archive, StagingArchive::Playing),
            });
        }
    }
    for row in DIALOG_TABLE {
        out.push(Scene {
            block: row.block.to_owned(),
            doc: coverage_doc(row.host),
            target: Some(StageTarget::Dialog(row.dialog)),
            playing: false,
        });
    }
    for sheet in MESSENGER_SHEETS {
        out.push(Scene {
            block: sheet.block_name().to_owned(),
            doc: coverage_doc(State::Planet),
            target: Some(StageTarget::Messenger(sheet)),
            playing: false,
        });
    }
    out.push(Scene {
        block: "DIALOG_SHOPPINGBAG_ADD".to_owned(),
        doc: coverage_doc(State::Shop),
        target: Some(StageTarget::ShoppingBagAdd),
        playing: false,
    });
    out.push(Scene {
        block: MUSICINFO_DIALOG_BLOCK.to_owned(),
        doc: "dialogs.md",
        target: Some(StageTarget::MusicInfo),
        playing: false,
    });
    out.push(Scene {
        block: GIFTVIEW_DIALOG_BLOCK.to_owned(),
        doc: "dialogs.md",
        target: Some(StageTarget::GiftView),
        playing: false,
    });
    for row in PARKED_DIALOG_TABLE {
        let target = match row.block {
            EMOTION_DIALOG_BLOCK => StageTarget::Emotion,
            SKILLIINFO_DIALOG_BLOCK => StageTarget::SkillInfo,
            CHANGENICKNAME_DIALOG_BLOCK => StageTarget::ChangeNickname,
            CHANGETITLE_DIALOG_BLOCK => StageTarget::ChangeTitle,
            WHISPER_DIALOG_BLOCK => StageTarget::Whisper,
            QUESTION2_DIALOG_BLOCK => StageTarget::Question2,
            EVENT_DIALOG_BLOCK => StageTarget::Event,
            CONFERENCE_DIALOG_BLOCK => StageTarget::Conference,
            block => panic!("{TEST_NAME}: no stage target for parked block {block}"),
        };
        out.push(Scene {
            block: row.block.to_owned(),
            doc: "dialogs.md",
            target: Some(target),
            playing: false,
        });
    }
    out
}

/// Every declared block with paint ids becomes a scene. A block the
/// client does not stage is still a scene row, with all ids OPEN; a
/// new block in a future archive cannot disappear from the census.
fn all_scenes(interface_list: &ControlList, playing_list: &ControlList) -> Vec<Scene> {
    let mut scenes = stage_scenes();
    for (list, playing) in [(interface_list, false), (playing_list, true)] {
        for block in &list.blocks {
            if declared_ids(list, &block.name).is_empty()
                || scenes.iter().any(|s| s.block == block.name)
            {
                continue;
            }
            scenes.push(Scene {
                block: block.name.clone(),
                doc: parked_doc(&block.name),
                target: None,
                playing,
            });
        }
    }
    scenes.sort_by(|left, right| left.block.cmp(&right.block));
    scenes
}

fn control_list(archive: &[u8], name: &str) -> ControlList {
    let entries = parse_opi(archive).expect("archive directory parses");
    let entry = find_opi_entry(&entries, name).expect("control list in archive");
    let body = opi_entry_body(archive, entry).expect("control list body");
    let text = decode_control_text(body).expect("control list decodes");
    parse_control_list(&text).expect("control list parses")
}

fn is_paint_id(id: &str) -> bool {
    id.starts_with("IDC_IMAGE_")
        || id.starts_with("IDC_TEXT_")
        || id.starts_with("IDC_BACK")
        || id.starts_with("IDC_DIALOG")
}

fn declared_ids(list: &ControlList, block: &str) -> DeclaredIds {
    let Some(block) = list.blocks.iter().find(|row| row.name == block) else {
        return DeclaredIds::new();
    };
    block
        .all_entries()
        .into_iter()
        .filter(|entry| is_paint_id(&entry.id))
        .map(|entry| (entry.id.clone(), entry.code))
        .collect()
}

/// The one `StageContext` the strict guard and its doc generator use.
/// Both passes stage through this seam: a print run from a different
/// build once reported two parked sheets as resolved while the strict
/// guard saw them unstaged (`docs/parity/backlog.md`, 2026-12-04).
fn census_stage_context() -> StageContext {
    StageContext::default()
}

/// Codes a production stage call carries, split by whether any placement
/// with that code has a rect that can ink. The exe zeroes a control's rect
/// when its block has no bind flag (`FUN_0048a620`, file `0x8a620`), so
/// code membership alone never proves coverage.
#[derive(Debug, Default)]
struct StagedCodes {
    inking: BTreeSet<u32>,
    staged: BTreeSet<u32>,
}

impl StagedCodes {
    fn record(&mut self, code: u32, can_ink: bool) {
        self.staged.insert(code);
        if can_ink {
            self.inking.insert(code);
        }
    }

    fn inks(&self, code: u32) -> bool {
        self.inking.contains(&code)
    }

    /// A code was staged only with an empty rect, at frame origin alone.
    fn is_geometryless(&self, code: u32) -> bool {
        self.staged.contains(&code) && !self.inks(code)
    }
}

/// The placements the production stage call returns. `SET` clones repeat
/// a code, so one inking placement covers the member's declaration.
fn staged_codes(scene: &Scene, interface: &[u8], playing: &[u8], ctx: StageContext) -> StagedCodes {
    let archive = if scene.playing { playing } else { interface };
    let report = match scene.target {
        Some(StageTarget::State(state)) => stage_state(archive, state, ctx),
        Some(StageTarget::Dialog(dialog)) => stage_dialog(interface, dialog, ctx),
        Some(StageTarget::Messenger(sheet)) => stage_messenger_sheet(interface, sheet, ctx),
        Some(StageTarget::ShoppingBagAdd) => stage_shopping_bag_add_sheet(interface, ctx),
        Some(StageTarget::MusicInfo) => stage_music_info_sheet(interface, ctx),
        Some(StageTarget::GiftView) => stage_gift_view_sheet(interface, ctx),
        Some(StageTarget::Emotion) => stage_emotion_sheet(interface, ctx),
        Some(StageTarget::SkillInfo) => stage_skill_info_sheet(interface, ctx),
        Some(StageTarget::ChangeNickname) => stage_change_nickname_sheet(interface, ctx),
        Some(StageTarget::ChangeTitle) => stage_change_title_sheet(interface, ctx),
        Some(StageTarget::Whisper) => stage_whisper_sheet(interface, ctx),
        Some(StageTarget::Question2) => stage_question2_sheet(interface, ctx),
        Some(StageTarget::Event) => stage_event_sheet(interface, ctx),
        Some(StageTarget::Conference) => stage_conference_sheet(interface, ctx),
        None => return StagedCodes::default(),
    };
    let mut codes = StagedCodes::default();
    for placed in report.art.into_iter().flat_map(|art| art.placements) {
        let can_ink = placed.rect.w > 0 && placed.rect.h > 0;
        codes.record(placed.code, can_ink);
    }
    codes
}

/// Strip the backticks around a markdown table cell.
fn cell_text(cell: &str) -> &str {
    cell.strip_prefix('`')
        .and_then(|text| text.strip_suffix('`'))
        .unwrap_or(cell)
}

fn table_cells(line: &str) -> Vec<&str> {
    let line = line.trim();
    let Some(inner) = line
        .strip_prefix('|')
        .and_then(|line| line.strip_suffix('|'))
    else {
        return Vec::new();
    };
    inner.split('|').map(str::trim).collect()
}

/// Read one coverage file's census section. Only rows under the two
/// named headings count: other tables in a state note cannot pin a
/// paint id by accident.
fn read_census_doc(path: &Path) -> CensusDoc {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("{}: cannot read {}: {error}", TEST_NAME, path.display()));
    let mut doc = CensusDoc::default();
    let mut section = "";
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("## ") {
            section = if trimmed == CENSUS_HEADING {
                "census"
            } else {
                ""
            };
            continue;
        }
        if trimmed.starts_with("### ") {
            section = if section == "census" && trimmed == OPEN_HEADING {
                "open"
            } else {
                ""
            };
            continue;
        }
        let cells = table_cells(trimmed);
        // Table headers and alignment rows are not data. Every data
        // cell names a block or id inside backticks.
        if !cells.first().is_some_and(|cell| cell.starts_with('`')) {
            continue;
        }
        match (section, cells.as_slice()) {
            ("census", [block, declared, resolved, open]) => {
                let counts = Counts {
                    declared: parse_count(path, block, declared),
                    resolved: parse_count(path, block, resolved),
                    open: parse_count(path, block, open),
                };
                let block = cell_text(block).to_owned();
                assert!(
                    doc.rows.insert(block.clone(), counts).is_none(),
                    "{TEST_NAME}: {}: duplicate census row for {block}",
                    path.display()
                );
            }
            ("open", [id, block, reason]) => {
                let id = cell_text(id).to_owned();
                let block = cell_text(block).to_owned();
                assert!(
                    !reason.is_empty() && *reason != "reason",
                    "{TEST_NAME}: {}: OPEN id {id} in {block} has no reason",
                    path.display()
                );
                assert!(
                    doc.open
                        .insert((block, id.clone()), (*reason).to_owned())
                        .is_none(),
                    "{TEST_NAME}: {}: duplicate OPEN id {id}",
                    path.display()
                );
            }
            _ => {}
        }
    }
    doc
}

fn parse_count(path: &Path, block: &str, cell: &str) -> usize {
    cell.parse().unwrap_or_else(|_| {
        panic!(
            "{TEST_NAME}: {}: {} has a non-numeric count: {cell}",
            path.display(),
            cell_text(block)
        )
    })
}

fn docs_dir() -> std::path::PathBuf {
    checkout_install_root()
        .parent()
        .expect("install-root has a checkout parent")
        .join("docs/parity/coverage")
}

/// Format one row of a scene's census table.
fn census_row(scene: &Scene, counts: Counts) -> String {
    format!(
        "| `{}` | {} | {} | {} |",
        scene.block, counts.declared, counts.resolved, counts.open
    )
}

/// Format one row of a scene's OPEN table.
fn open_row(id: &str, block: &str, reason: &str) -> String {
    format!("| `{id}` | `{block}` | {reason} |")
}

/// Print the derived tables in the exact shape the coverage docs use.
/// Grouping by doc makes one run rewrite every scene file together.
fn print_ledgers(ledgers: &[SceneLedger]) {
    let mut by_doc: BTreeMap<&'static str, Vec<&SceneLedger>> = BTreeMap::new();
    for ledger in ledgers {
        by_doc.entry(ledger.doc).or_default().push(ledger);
    }
    for (doc, scenes) in by_doc {
        println!("{TABLE_MARKER} {doc}");
        println!("| block | declared | resolved | OPEN |");
        println!("|---|---|---:|---:|");
        for scene in &scenes {
            println!("{}", scene.census_row);
        }
        let open_rows: Vec<&String> = scenes
            .iter()
            .flat_map(|scene| scene.open_rows.iter())
            .collect();
        if !open_rows.is_empty() {
            println!("{OPEN_MARKER} {doc}");
            println!("| id | block | reason |");
            println!("|---|---|---|");
            for row in open_rows {
                println!("{row}");
            }
        }
        println!();
    }
}

/// One assertion per declared id, plus a ledger-count check. The
/// first unknown id is named in the failure message. The returned
/// ledger is only used by the doc generator's print mode.
fn assert_scene(
    scene: &Scene,
    interface: &[u8],
    playing: &[u8],
    interface_list: &ControlList,
    playing_list: &ControlList,
    docs: &Path,
    generating: bool,
) -> SceneLedger {
    let list = if scene.playing {
        playing_list
    } else {
        interface_list
    };
    let declared = declared_ids(list, &scene.block);
    let staged = staged_codes(scene, interface, playing, census_stage_context());
    let doc = read_census_doc(&docs.join(scene.doc));
    let empty = Counts::default();
    let row = doc.rows.get(&scene.block).unwrap_or(&empty);
    assert!(
        generating || doc.rows.contains_key(&scene.block),
        "{TEST_NAME}: {} has no census row for {}",
        scene.doc,
        scene.block
    );

    let mut first_open = None;
    let mut open_rows = Vec::new();
    for (id, code) in &declared {
        if staged.inks(*code) {
            continue;
        }
        let key = (scene.block.clone(), id.clone());
        let reason = doc.open.get(&key).cloned().unwrap_or_else(|| {
            assert!(
                staged.is_geometryless(*code),
                "{TEST_NAME}: UNKNOWN paint id {id} (code 0x{code:08X}) in block {}; add an OPEN row with a reason to {}",
                scene.block,
                scene.doc
            );
            assert!(
                generating,
                "{TEST_NAME}: missing OPEN row for {id} in {} (use the generator)",
                scene.block
            );
            Z_REASON.to_owned()
        });
        open_rows.push(open_row(id, &scene.block, &reason));
        if first_open.is_none() {
            first_open = Some(id.clone());
        }
    }
    for (block, id) in doc.open.keys() {
        if block == &scene.block {
            assert!(
                generating || declared.contains_key(id),
                "{TEST_NAME}: stale OPEN row {id} in {}: not declared by {}",
                scene.doc,
                scene.block
            );
        }
    }

    let resolved = declared.values().filter(|code| staged.inks(**code)).count();
    let open = declared.len() - resolved;
    let actual = Counts {
        declared: declared.len(),
        resolved,
        open,
    };
    assert!(
        generating || *row == actual,
        "{TEST_NAME}: {} row for {} disagrees with the archive",
        scene.doc,
        scene.block
    );
    println!(
        "{} [{}] declared={} resolved={} OPEN={} first_open={}",
        scene.block,
        scene.doc,
        actual.declared,
        actual.resolved,
        actual.open,
        first_open.unwrap_or_else(|| "-".to_owned())
    );
    SceneLedger {
        doc: scene.doc,
        census_row: census_row(scene, actual),
        open_rows,
    }
}

/// Every parked row names the host whose exe handler posts the mount
/// message and stages real ink through a boot caller. The generic
/// `Dialog` table stays clear: no painter or modal consumes these sheets.
/// Live caller chain: main.rs::run_play -> assemble_online_session ->
/// session::OnlineSession::stage_live_art -> live_art::stage_live_scenes
/// -> one `stage_*_sheet_parked` per block -> the matching
/// `staging::stage_*_sheet`. Details in `docs/parked-dialog-mounts.md`.
/// Live chain: main.rs::run_play -> assemble_online_session ->
/// session::OnlineSession::stage_live_art -> live_art::stage_live_scenes
/// -> one `stage_*_sheet_parked` per block -> the matching
/// `staging::stage_*_sheet`. CONFIRMED seam: reads the real 7.55
/// archive control lists and staged rects, and cross-checks the census
/// ledger in `docs/parity/coverage/dialogs.md`; see
/// `docs/parked-dialog-mounts.md`.
#[test]
fn parked_dialog_rows_resolve_their_paint_ids() {
    let scenes = stage_scenes();
    let expected_hosts = [
        (EMOTION_DIALOG_BLOCK, State::Waiting, 6),
        (SKILLIINFO_DIALOG_BLOCK, State::Shop, 10),
        // Paint census counts IDC_BACK/IDC_TEXT/IDC_IMAGE/IDC_DIALOG only;
        // each sheet's buttons and edit control are interactive, not paint.
        (CHANGENICKNAME_DIALOG_BLOCK, State::Shop, 2),
        (CHANGETITLE_DIALOG_BLOCK, State::Waiting, 2),
        (WHISPER_DIALOG_BLOCK, State::Room, 2),
        (QUESTION2_DIALOG_BLOCK, State::Waiting, 2),
        (EVENT_DIALOG_BLOCK, State::Room, 2),
        (CONFERENCE_DIALOG_BLOCK, State::Room, 2),
    ];
    for (block, host, resolved_count) in expected_hosts {
        let row = PARKED_DIALOG_TABLE
            .iter()
            .find(|row| row.block == block)
            .unwrap_or_else(|| panic!("{TEST_NAME}: no parked row for {block}"));
        assert_eq!(row.host, host, "{TEST_NAME}: {block} mount host");
        assert!(
            Dialog::from_block(block).is_none(),
            "{TEST_NAME}: {block} must not enter the generic dialog table"
        );
        let scene = scenes
            .iter()
            .find(|scene| scene.block == block)
            .unwrap_or_else(|| panic!("{TEST_NAME}: no census scene for {block}"));
        assert!(scene.target.is_some(), "{TEST_NAME}: {block} is unstaged");
        assert_eq!(scene.doc, "dialogs.md", "{TEST_NAME}: {block} ledger");

        let root = install_root();
        let Some(_data) = pack_dir_for_test(&root, "parked_dialog_rows_resolve_their_paint_ids")
        else {
            continue;
        };
        let interface = read_install_archives(&root)
            .interface
            .expect("interface archive");
        let list = control_list(&interface, INTERFACE_LIST);
        let staged = staged_codes(scene, &interface, &[], census_stage_context());
        let declared = declared_ids(&list, block);
        let resolved = declared.values().filter(|code| staged.inks(**code)).count();
        assert_eq!(
            resolved, resolved_count,
            "{TEST_NAME}: {block} inking paint ids"
        );
        // The generator runs this guard in print mode before it can
        // rewrite the ledger; only the strict pass compares the row.
        let generating = std::env::var_os(PRINT_MODE_ENV).is_some_and(|value| !value.is_empty());
        if !generating {
            let doc = read_census_doc(&docs_dir().join("dialogs.md"));
            let row = doc
                .rows
                .get(block)
                .unwrap_or_else(|| panic!("{TEST_NAME}: dialogs.md has no row for {block}"));
            assert_eq!(row.resolved, resolved, "{TEST_NAME}: {block} census row");
        }
    }
}

/// Runtime ink must not acquire a staged rect, and the census must say
/// so. Evidence: `FUN_004e21c0` (file `0xe21c0`, decompile batch
/// ev_4a50fd5c290fc44b1623def21d3897e7d0a78680249392c15c36e344b6e35c62)
/// reads UI `+0x6d0` and writes four digit positions; `FUN_0049f620`
/// (VA `0x49f620`, same batch) computes `0x1401d088 + slot`. Both use
/// live control state, not a `.bnd` rect; `docs/playing-digits.md` §1
/// pins the unbound control run. The seam suffices because the live
/// frame ink has its own boot-chain guard,
/// `live_judge_outcomes_repaint_life_gauge_and_break_combo_from_boot`;
/// this test pins the staging boundary and the census wording only.
/// Live chain: `main.rs::run_play` -> `GameLoop::ingest_snapshot` ->
/// Playing paint loop; exe `FUN_004e21c0` (file `0xe21c0`) reads UI
/// `+0x6d0` and writes four digit positions, and `FUN_0049f620`
/// computes `0x1401d088 + slot` (`ev_4a50fd5c290fc44b1623def21d3897e7d0a78680249392c15c36e344b6e35c62`).
/// Seam suffices because the live frame ink has its own boot-chain
/// guard; this pins the staging boundary and census wording.
#[test]
fn playing_runtime_ink_ids_are_unstaged_and_labelled_runtime_ink() {
    let root = install_root();
    let Some(_data) = pack_dir_for_test(
        &root,
        "playing_runtime_ink_ids_are_unstaged_and_labelled_runtime_ink",
    ) else {
        return;
    };
    let archives = read_install_archives(&root);
    let playing = archives.playing.as_deref().expect("playing archive");
    let playing_list = control_list(playing, PLAYING_LIST);
    let declared = declared_ids(&playing_list, "STATE_PLAYING");
    let scene = Scene {
        block: "STATE_PLAYING".to_owned(),
        doc: "playing.md",
        target: Some(StageTarget::State(State::Playing)),
        playing: true,
    };
    let staged = staged_codes(&scene, &[], playing, census_stage_context());
    let doc = read_census_doc(&docs_dir().join("playing.md"));

    for id in PLAYING_RUNTIME_INK_IDS {
        let code = declared
            .get(*id)
            .unwrap_or_else(|| panic!("{TEST_NAME}: {id} is not declared by {PLAYING_LIST}"));
        assert!(
            !staged.inks(*code),
            "{TEST_NAME}: {id} got a staged rect; the exe writes it at runtime"
        );
        let key = ("STATE_PLAYING".to_owned(), (*id).to_owned());
        let reason = doc
            .open
            .get(&key)
            .unwrap_or_else(|| panic!("{TEST_NAME}: {id} has no OPEN census row"));
        assert!(
            reason.starts_with(RUNTIME_INK_REASON),
            "{TEST_NAME}: {id} must be labelled runtime ink, not unresolved staging"
        );
        assert!(
            reason.contains("live_judge_outcomes_repaint_life_gauge_and_break_combo_from_boot"),
            "{TEST_NAME}: {id} must name its live painter guard"
        );
    }
}

/// A code only counts as ink when some placement carries a real rect.
/// Synthetic: no archive needed, and mutation of the rect test goes red.
/// OPEN DEVIATION: pure shell staging-set helper over synthetic codes;
/// the exe has no equivalent bookkeeping type. The rule "a code is ink
/// only with a nonzero rect" is a harness boundary, not an exe claim.
/// Next evidence step: none for parity; keep as harness guard.
#[test]
fn staged_code_with_a_zero_rect_is_not_inking() {
    let mut codes = StagedCodes::default();
    codes.record(0x1210_0001, false);
    assert!(!codes.inks(0x1210_0001));
    assert!(codes.is_geometryless(0x1210_0001));

    codes.record(0x1210_0002, true);
    assert!(codes.inks(0x1210_0002));
    assert!(!codes.is_geometryless(0x1210_0002));

    codes.record(0x1210_0001, true);
    assert!(codes.inks(0x1210_0001));
    assert!(!codes.is_geometryless(0x1210_0001));
}

/// CONFIRMED seam: live archive census guard over every 7.55
/// `Interface`/`Playing` control list. It checks that every declared
/// paint id is either staged with a nonzero rect or has an OPEN row
/// with a reason and next evidence step in `docs/parity/coverage/*.md`.
/// It makes no exe behaviour claim beyond the archive data.
#[test]
fn paint_declared_ids_are_staged_or_documented_open() {
    let root = install_root();
    // The gate's SKIP-label audit names the test function at this
    // call site, so the literal stays here rather than TEST_NAME.
    let Some(_data) = pack_dir_for_test(&root, "paint_declared_ids_are_staged_or_documented_open")
    else {
        return;
    };
    let archives = read_install_archives(&root);
    let interface = archives.interface.as_deref().expect("interface archive");
    let playing = archives.playing.as_deref().expect("playing archive");
    let interface_list = control_list(interface, INTERFACE_LIST);
    let playing_list = control_list(playing, PLAYING_LIST);
    let docs = docs_dir();

    let generating = std::env::var_os(PRINT_MODE_ENV).is_some_and(|value| !value.is_empty());
    let mut ledgers = Vec::new();
    for scene in all_scenes(&interface_list, &playing_list) {
        ledgers.push(assert_scene(
            &scene,
            interface,
            playing,
            &interface_list,
            &playing_list,
            &docs,
            generating,
        ));
    }
    if generating {
        print_ledgers(&ledgers);
    }
}
