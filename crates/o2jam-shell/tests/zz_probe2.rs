use o2jam_file::data_root::install_root;
use o2jam_render::Frame;
use o2jam_shell::playing::{HighwayGeometry, LivePlay, PlaySkin};

#[test]
fn probe_lane_three_head() {
    let path = install_root().join("O2Jam/Image/Playing1.opi");
    let archive = std::fs::read(&path).expect("archive");
    for (label, skin) in [
        ("from_archive", PlaySkin::from_archive(&archive)),
        (
            "staged",
            PlaySkin::from_archive_for_stage(&archive, Some(1)),
        ),
    ] {
        let Some(skin) = skin else {
            println!("{label}: no skin");
            continue;
        };
        for lane in 0..7u8 {
            let head = skin.note_head(lane);
            println!(
                "{label} lane {lane} head: {}",
                match head {
                    Some(_) => "some".to_string(),
                    None => "NONE".to_string(),
                }
            );
        }
        let onsets: Vec<(u8, u64, u32)> = (0..7u8).map(|l| (l, 1900, 7u32)).collect();
        let mut live = LivePlay::new(&onsets);
        live.set_skin(skin);
        let geom = HighwayGeometry::centered(800, 600);
        let mut buf = vec![0u32; 800 * 600];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &geom,
            1120,
        );
        for lane in 0..7u8 {
            let column = geom.lane_rect(lane);
            let left = column.x as usize;
            let right = (column.x + column.w as i32) as usize;
            let rows: Vec<usize> = (0..480)
                .filter(|row| (left..right).any(|x| buf[row * 800 + x] != 0))
                .collect();
            let first = rows.first().copied().unwrap_or(0);
            let last = rows.last().copied().unwrap_or(0);
            println!(
                "{label} lane {lane} ink rows {first}..{last} count {}",
                rows.len()
            );
        }
    }
}
