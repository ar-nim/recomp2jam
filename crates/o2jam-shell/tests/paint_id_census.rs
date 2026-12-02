//! Bulk guard for declared paint ids across every stageable scene.
//!
//! The 7.55 control lists declare `IMAGE`, `TEXT`, `BACK`, and
//! `DIALOG` ids. For each block the client can stage, every declared
//! id must carry a control code in a `ScenePlacement`, or be listed as
//! OPEN with a reason in that scene's coverage file under
//! `docs/parity/coverage/`. Unknown ids fail the test; so does a
//! stale ledger row. Archives absent: the test prints its SKIP line
//! and returns. Never embeds asset bytes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use o2jam_file::data_root::{checkout_install_root, install_root, pack_dir_for_test};
use o2jam_file::{
    decode_control_text, find_opi_entry, opi_entry_body, parse_control_list, parse_opi, ControlList,
};
use o2jam_shell::staging::{
    read_install_archives, stage_dialog, stage_messenger_sheet, stage_shopping_bag_add_sheet,
    stage_state, Dialog, MessengerSheet, StageContext, StagingArchive, State, DIALOG_TABLE,
    MESSENGER_SHEETS, STAGE_TABLE,
};

/// Named in SKIP output and in every ledger assertion message.
const TEST_NAME: &str = "paint_declared_ids_are_staged_or_documented_open";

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
    open: BTreeSet<(String, String)>,
}

fn coverage_doc(state: State) -> &'static str {
    match state {
        State::Room => "room.md",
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

/// A declared block with no stage call lands in the ledger file for
/// its family. `STATE_CHANNEL` is the code-only lobby channel (no
/// `State` row); parked dialog sheets have no live mount.
fn parked_doc(block: &str) -> &'static str {
    if block == "STATE_CHANNEL" {
        "channel.md"
    } else {
        "dialogs.md"
    }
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

/// Codes of the placements the production stage call returns. The
/// same code appears on `SET` clones, so a member's declaration is
/// covered even when the clone carries its parent's id.
fn staged_codes(
    scene: &Scene,
    interface: &[u8],
    playing: &[u8],
    ctx: StageContext,
) -> BTreeSet<u32> {
    let archive = if scene.playing { playing } else { interface };
    let report = match scene.target {
        Some(StageTarget::State(state)) => stage_state(archive, state, ctx),
        Some(StageTarget::Dialog(dialog)) => stage_dialog(interface, dialog, ctx),
        Some(StageTarget::Messenger(sheet)) => stage_messenger_sheet(interface, sheet, ctx),
        Some(StageTarget::ShoppingBagAdd) => stage_shopping_bag_add_sheet(interface, ctx),
        None => return BTreeSet::new(),
    };
    report
        .art
        .into_iter()
        .flat_map(|art| art.placements)
        .map(|placed| placed.code)
        .collect()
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
                    doc.open.insert((block, id.clone())),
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

/// One assertion per declared id, plus a ledger-count check. The
/// first unknown id is named in the failure message.
fn assert_scene(
    scene: &Scene,
    interface: &[u8],
    playing: &[u8],
    interface_list: &ControlList,
    playing_list: &ControlList,
    docs: &Path,
) {
    let list = if scene.playing {
        playing_list
    } else {
        interface_list
    };
    let declared = declared_ids(list, &scene.block);
    let staged = staged_codes(scene, interface, playing, StageContext::default());
    let doc = read_census_doc(&docs.join(scene.doc));
    let row = doc.rows.get(&scene.block).unwrap_or_else(|| {
        panic!(
            "{TEST_NAME}: {} has no census row for {}",
            scene.doc, scene.block
        )
    });

    let mut first_open = None;
    for (id, code) in &declared {
        if staged.contains(code) {
            continue;
        }
        assert!(
            doc.open.contains(&(scene.block.clone(), id.clone())),
            "{TEST_NAME}: UNKNOWN paint id {id} (code 0x{code:08X}) in block {}; add an OPEN row with a reason to {}",
            scene.block,
            scene.doc
        );
        if first_open.is_none() {
            first_open = Some(id.clone());
        }
    }
    for (block, id) in &doc.open {
        if block == &scene.block {
            assert!(
                declared.contains_key(id),
                "{TEST_NAME}: stale OPEN row {id} in {}: not declared by {}",
                scene.doc,
                scene.block
            );
        }
    }

    let resolved = declared
        .values()
        .filter(|code| staged.contains(code))
        .count();
    let open = declared.len() - resolved;
    let actual = Counts {
        declared: declared.len(),
        resolved,
        open,
    };
    assert_eq!(
        *row, actual,
        "{TEST_NAME}: {} row for {} disagrees with the archive",
        scene.doc, scene.block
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
}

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

    for scene in all_scenes(&interface_list, &playing_list) {
        assert_scene(
            &scene,
            interface,
            playing,
            &interface_list,
            &playing_list,
            &docs,
        );
    }
}
