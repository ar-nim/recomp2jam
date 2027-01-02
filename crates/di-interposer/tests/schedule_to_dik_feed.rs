use di_interposer::{
    buffered_flags, build_feed, encode_feed, events_until, keyboard_state_at, parse_schedule,
    FeedEntry, HEADER_MAGIC, PRESSED_BIT, RECORD_BYTES,
};

const THREE_GROUPS: &str = include_str!("../../../fixtures/di-interposer/three-groups.txt");

fn fixture_feed() -> Vec<FeedEntry> {
    let schedule = parse_schedule(THREE_GROUPS).expect("synthetic fixture must parse");
    build_feed(&schedule, 1_000_000, 80)
}

/// OPEN DEVIATION (tool schedule grammar + synthetic fixture; not an exe format).
/// Exe context: lane DIK defaults `KEY_1..KEY_7` at `FUN_00543290` (VA `0x543290`, file
/// `0x143290`) are `1f 20 21 39 24 25 26` (ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30).
/// Live chain: `di-interposer` CLI `main` (src/main.rs) -> `parse_schedule` -> `build_feed`
/// -> `encode_feed` -> C `dinput-interposer` DLL -> `GetDeviceData` -> `FUN_00544ca0`.
/// next evidence step: run a generated schedule through `di-interposer` into the C DLL on
/// a Wine rig pack and confirm feed-load count and judge registration (#699, #916; judge
/// registration is OPEN in `docs/di-interposer.md`).
#[test]
fn parse_schedule_reads_synthetic_chart_groups() {
    let schedule = parse_schedule(THREE_GROUPS).expect("synthetic fixture must parse");

    assert_eq!(schedule.groups.len(), 3);
    assert_eq!(schedule.groups[0].time_ms, 2400);
    assert_eq!(schedule.groups[0].diks(), vec![0x1f, 0x20]);
    assert_eq!(schedule.groups[2].time_ms, 90240);
}

/// OPEN DEVIATION (our schedule parser rule, not exe behavior).
/// Fresh batch ev_1757a30bef10ce803ea425f663d5510f8180acf6e7691aa77de0d80c83e1b975:
/// FUN_00543290 fills KEY_1..KEY_7 from Option.ini without rejecting duplicate
/// values (it maps each DIK byte to the lowest matching slot 1..7), and
/// FUN_00544b50 scans the 37-byte `+0x344` table linearly and stops at the first
/// match. Rejecting a duplicate DIK inside one schedule group is our tool
/// grammar rule (the exe never parses schedule text).
/// Live chain: `di-interposer` CLI `main` -> `parse_schedule` -> `parse_group` (tool seam).
/// Policy note: keep duplicate rejection until an owner ruling decides whether
/// the rig tool should mirror Option.ini duplicates (first-slot wins) or keep
/// the stricter schedule grammar. Next evidence step: scan the Option.ini
/// key-bind UI writer for duplicate binding handling (#699).
#[test]
fn parse_schedule_rejects_duplicate_dik_in_one_group() {
    let error = parse_schedule("2400:1f,1f\n").expect_err("duplicate DIK must fail");

    assert!(matches!(
        error,
        di_interposer::ScheduleError::DuplicateDik { dik: 0x1f, .. }
    ));
}

/// OPEN DEVIATION (80 ms tap fallback + feed expansion policy, not exe constants).
/// Fresh read of FUN_00544ca0 (ev_1757a30bef10ce803ea425f663d5510f8180acf6e7691aa77de0d80c83e1b975):
/// the input thread drains 0x10-byte DirectInput records and takes the press
/// branch when the second dword has bit 0x80 set, the release branch when clear;
/// it has no timer or tap length. The 80 ms hold is our `build_feed` fallback
/// (`src/main.rs` `--hold-ms` default 80).
/// Live chain: `di-interposer` CLI `main` -> `build_feed` -> `encode_feed` -> C DLL.
/// Policy note: the 80 ms tap duration is a tool constant, never exe parity;
/// next evidence step is a DIK-sweep rig run with life/Bonus registration
/// witnesses to choose a tool default (#699, #916).
#[test]
fn build_feed_emits_press_before_release_for_each_dik() {
    let feed = fixture_feed();

    assert_eq!(
        feed[0],
        FeedEntry {
            time_ms: 1_002_400,
            dik: 0x1f,
            pressed: true
        }
    );
    assert_eq!(
        feed[1],
        FeedEntry {
            time_ms: 1_002_400,
            dik: 0x20,
            pressed: true
        }
    );
    assert_eq!(
        feed[2],
        FeedEntry {
            time_ms: 1_002_480,
            dik: 0x1f,
            pressed: false
        }
    );
}

/// OPEN DEVIATION (mixes exe tail-release rule with our 80 ms tap fallback policy).
/// Fresh read of FUN_00576540 (ev_1757a30bef10ce803ea425f663d5510f8180acf6e7691aa77de0d80c83e1b975):
/// the keyup arm judges bit-24 (`0x1000000`) tail records on release with
/// tiers <7 / <0x13 / <0x1a ms, so releasing a held stroke at its explicit
/// tail onset matches the judge; the 80 ms tap release is our build_feed policy.
/// Live chain: `di-interposer` CLI `main` -> `parse_schedule` -> `build_feed`.
/// Policy note: the 80 ms tap duration is tool-only; next evidence step is a
/// rig run on a shipped long-note chart verifying key-down persists to tail
/// onset and tail judgements fire on key-up once DIK registration is solved (#699, #916).
#[test]
fn build_feed_releases_a_held_stroke_after_its_explicit_span() {
    let schedule = parse_schedule("3462:26@5769\n5538:39\n").expect("hold schedule must parse");

    let feed = build_feed(&schedule, 1_000_000, 80);

    // The lane-6 head releases at its tail onset (3462 + 5769),
    // not after the 80 ms tap fallback; the tap keeps the fallback.
    assert!(feed.contains(&FeedEntry {
        time_ms: 1_000_000 + 3462 + 5769,
        dik: 0x26,
        pressed: false,
    }));
    assert!(feed.contains(&FeedEntry {
        time_ms: 1_000_000 + 5538 + 80,
        dik: 0x39,
        pressed: false,
    }));
    assert!(!feed.contains(&FeedEntry {
        time_ms: 1_000_000 + 3462 + 80,
        dik: 0x26,
        pressed: false,
    }));
}

/// OPEN DEVIATION (Rust text-parser input validation; exe never reads schedule text).
/// The exe consumes DirectInput state/buffered records (`FUN_00544ca0` at VA `0x544ca0`,
/// file `0x144ca0`, ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99).
/// Live chain: `di-interposer` CLI `main` -> `parse_schedule` -> `parse_stroke` -> `ScheduleError::InvalidHold`.
/// seam: tool input-format contract for `<dik>@<hold_ms>` parsing.
/// next evidence step: audit malformed binary-feed rejection in `tools/di-interposer/dinput-interposer.c`
/// (`read_feed_entries`) where the C runtime surface consumes bytes (#699).
#[test]
fn parse_schedule_rejects_an_invalid_hold_duration() {
    let error = parse_schedule("0:26@soon\n").expect_err("bad hold must fail");

    assert!(matches!(
        error,
        di_interposer::ScheduleError::InvalidHold { .. }
    ));
}

/// CONFIRMED for the press bit `0x80` in a `0x100`-byte DIK-indexed keyboard state array.
/// Exe `FUN_005441b0` (VA `0x5441b0`, file `0x1441b0`) calls `GetDeviceState` (vtable `+0x24`,
/// size `0x100`) into `this+0x88` and indexes it by table DIK byte `+0x344+slot`, and
/// `FUN_00544a40` tests `byte & 0x80` for the pressed state
/// (ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30).
/// seam: `keyboard_state_at` is the Rust reference model of DirectInput state (the C DLL
/// owns the runtime copy); exact replay timing in `entries` is feed policy, not asserted here.
#[test]
fn keyboard_state_at_sets_only_the_scheduled_dik_bytes() {
    let feed = fixture_feed();

    let state = keyboard_state_at(&feed, 1_002_400);

    assert_eq!(state[0x1f], PRESSED_BIT);
    assert_eq!(state[0x20], PRESSED_BIT);
    assert_eq!(state[0x26], 0);
    assert_eq!(state.iter().filter(|&&byte| byte == PRESSED_BIT).count(), 2);
}

/// CONFIRMED for release clearing the DIK byte's `0x80` press bit (byte becomes `0`).
/// Exe `FUN_00544a40` (VA `0x544a40`, file `0x144a40`) takes its release edge arm when
/// `(state_byte & 0x80) == 0` from nonzero edge state, and `FUN_005441b0` reads the
/// `0x100`-byte state buffer (ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30).
/// seam: `keyboard_state_at` is the Rust reference model of DirectInput `GetDeviceState`
/// state bytes (the C DLL implements the live array); hold duration itself is feed policy.
#[test]
fn keyboard_state_at_clears_the_dik_after_hold() {
    let feed = fixture_feed();

    let state = keyboard_state_at(&feed, 1_002_480);

    assert_eq!(state[0x1f], 0);
    assert_eq!(state[0x20], 0);
}

/// CONFIRMED for the buffered press flag bit `0x80` on `dwData`.
/// Exe input thread `FUN_00544ca0` (VA `0x544ca0`, file `0x144ca0`) drains 16-byte records
/// via `GetDeviceData` (vtable `+0x28`, count `0x20`) and takes the press branch on
/// `(second_dword & 0x80) != 0` (ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99).
/// seam: `events_until`/`buffered_flags` are the Rust reference model of buffered-record
/// flags (`events_until`'s `(since, now]` window is a helper filter, not asserted here).
#[test]
fn events_until_marks_a_press_with_the_exe_flag() {
    let feed = fixture_feed();

    let events = events_until(&feed, 1_000_000, 1_002_400);
    let flags: Vec<u8> = events.iter().copied().map(buffered_flags).collect();

    assert_eq!(flags, vec![PRESSED_BIT, PRESSED_BIT]);
}

/// CONFIRMED for the buffered release flag having bit `0x80` clear (`0` in the low byte).
/// Exe `FUN_00544ca0` (VA `0x544ca0`, file `0x144ca0`) branches to its release poster on
/// `(dwData & 0x80) == 0` in both buffered arms
/// (ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99); the test checks
/// only the flag byte, not upper `dwData` bits.
/// seam: `events_until`/`buffered_flags` are the Rust reference model of buffered flags.
#[test]
fn events_until_marks_a_release_without_the_exe_flag() {
    let feed = fixture_feed();

    let events = events_until(&feed, 1_002_400, 1_002_480);
    let flags: Vec<u8> = events.iter().copied().map(buffered_flags).collect();

    assert_eq!(flags, vec![0, 0]);
}

/// OPEN DEVIATION (Rust-to-C `feed.bin` container layout, never parsed by the exe).
/// Header `O2DI1701`, version 1, u32 count and 16-byte records with code `DIK | pressed<<8`
/// are our serializer format; the exe's `GetDeviceData` record is `dwOfs/dwData/dwTimeStamp/dwSequence`
/// tested with `dwData & 0x80` in `FUN_00544ca0` (VA `0x544ca0`, file `0x144ca0`,
/// ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99).
/// Live chain: `di-interposer` CLI `main` -> `encode_feed` -> `feed.bin` -> C DLL `read_feed_entries`.
/// next evidence step: static trace of `tools/di-interposer/dinput-interposer.c` proving feed
/// code bit 8 becomes DirectInput `dwData` bit 7 (`0x80`) in `GetDeviceData` records (#699).
#[test]
fn encode_feed_writes_the_little_endian_header_and_first_record() {
    let feed = fixture_feed();

    let bytes = encode_feed(&feed).expect("synthetic feed fits the header");

    assert_eq!(&bytes[0..8], HEADER_MAGIC);
    assert_eq!(&bytes[8..16], &[1, 0, 0, 0, 12, 0, 0, 0]);
    assert_eq!(bytes.len(), 16 + 12 * RECORD_BYTES);
    assert_eq!(&bytes[16..24], &1_002_400_u64.to_le_bytes());
    assert_eq!(&bytes[24..28], &0x11f_u32.to_le_bytes());
}

/// OPEN DEVIATION (bit 8 of the packed feed code is our C-reader convention, not exe's).
/// The exe tests bit `0x80` of DirectInput `dwData` (`FUN_00544ca0`, VA `0x544ca0`, file
/// `0x144ca0`, ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99);
/// translating packed `DIK | pressed<<8` into `dwData` happens inside our C stand-in.
/// Live chain: `di-interposer` CLI `main` -> `encode_feed` -> C DLL `read_feed_entries` -> `GetDeviceData`.
/// next evidence step: static + rig log check of the C `GetDeviceData` copy showing release
/// records carry `dwData & 0x80 == 0` after feed code `0x100 == 0` (#699, #916).
#[test]
fn encode_feed_writes_release_with_pressed_bit_clear() {
    // The C reader derives `pressed` from bit 8 of the code word, so a
    // release for DIK 0x1f encodes as 0x0000001f (bit 8 = 0) after its
    // press at 0x0000011f. The old reader rejected bit 8 = 0 outright,
    // which dropped every release (surv-rerun record, 783596).
    let entries = [
        FeedEntry {
            time_ms: 1_002_400,
            dik: 0x1f,
            pressed: true,
        },
        FeedEntry {
            time_ms: 1_002_480,
            dik: 0x1f,
            pressed: false,
        },
    ];

    let bytes = encode_feed(&entries).expect("press/release pair fits the header");

    assert_eq!(&bytes[24..28], &0x11f_u32.to_le_bytes());
    assert_eq!(&bytes[40..44], &0x1f_u32.to_le_bytes());
    assert_eq!(bytes[40] & 0x80, 0);
}

/// OPEN DEVIATION (external schedule file counts/times pinned from an earlier chart run).
/// Exe `KEY_7` default DIK is `0x26` (`FUN_00543290`, VA `0x543290`, file `0x143290`,
/// ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30), but `403` groups
/// and `2400`/`90240` ms come from the external schedule file, not exe statics.
/// seam: env-gated external artifact guard (`DI_INTERPOSER_PINNED_SCHEDULE`), skipped by default.
/// next evidence step: regenerate the schedule from the pinned song's `.ojn` level events
/// via `TempoMap::ms_at_tick` and compare group count/onsets without relying on a local path (#699, #916).
#[test]
fn pinned_chart_feed_compiles_when_the_local_schedule_is_present() {
    let Ok(path) = std::env::var("DI_INTERPOSER_PINNED_SCHEDULE") else {
        return;
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };

    let schedule = parse_schedule(&text).expect("pinned schedule must parse");

    assert_eq!(schedule.groups.len(), 403);
    assert_eq!(schedule.groups[0].time_ms, 2400);
    assert_eq!(schedule.groups[0].diks(), vec![0x26]);
    assert_eq!(schedule.groups.last().expect("403 groups").time_ms, 90240);
}
