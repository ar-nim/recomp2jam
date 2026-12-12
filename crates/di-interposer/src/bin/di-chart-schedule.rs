//! Compile one OJN level's note heads into a `<ms>:<dik>` schedule.

use std::io;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;
use di_interposer::chart_schedule::{
    groups_from_chart, hold_spans_from_chart, schedule_text_from_chart,
    schedule_text_with_holds_from_chart,
};
use o2jam_file::{parse_ojn, parse_ojn_level_events};
use o2jam_game::build_level_chart;

#[derive(Parser)]
#[command(
    name = "di-chart-schedule",
    about = "Compile an .ojn level's note heads into the DirectInput interposer schedule format"
)]
struct Arguments {
    /// Chart file (`.ojn`), read through `o2jam-file`.
    #[arg(long)]
    ojn: PathBuf,

    /// Difficulty slice index (0 Easy, 1 Normal, 2 Hard).
    #[arg(long, default_value_t = 2)]
    level: usize,

    /// Inclusive window start in song milliseconds.
    #[arg(long, default_value_t = 0)]
    start_ms: u64,

    /// Inclusive window end in song milliseconds.
    #[arg(long)]
    end_ms: u64,

    /// Destination schedule file; stdout when omitted.
    #[arg(long)]
    out: Option<PathBuf>,

    /// Emit head-to-tail hold durations (`<dik>@<span_ms>`) for
    /// paired long-note records instead of bare note-head taps.
    #[arg(long)]
    holds: bool,
}

fn main() -> Result<()> {
    let arguments = Arguments::parse();
    let bytes = std::fs::read(&arguments.ojn)
        .with_context(|| format!("reading {}", arguments.ojn.display()))?;
    let header = parse_ojn(&bytes)
        .with_context(|| format!("parsing header of {}", arguments.ojn.display()))?;
    let events = parse_ojn_level_events(&bytes, arguments.level).with_context(|| {
        format!(
            "parsing level {} of {}",
            arguments.level,
            arguments.ojn.display()
        )
    })?;
    let chart = build_level_chart(header.bpm, &events);
    let text = if arguments.holds {
        schedule_text_with_holds_from_chart(&chart, arguments.start_ms, arguments.end_ms)
    } else {
        schedule_text_from_chart(&chart, arguments.start_ms, arguments.end_ms)
    };
    let groups = groups_from_chart(&chart, arguments.start_ms, arguments.end_ms);
    let holds_suffix = if arguments.holds {
        let spans = hold_spans_from_chart(&chart)
            .into_iter()
            .filter(|span| (arguments.start_ms..=arguments.end_ms).contains(&span.head_ms))
            .collect::<Vec<_>>();
        let detail = spans
            .iter()
            .map(|span| format!("lane{}:{}>{}", span.lane, span.head_ms, span.tail_ms))
            .collect::<Vec<_>>()
            .join(",");
        format!(" holds={} spans={detail}", spans.len())
    } else {
        String::new()
    };
    match &arguments.out {
        Some(out) => {
            std::fs::write(out, &text).with_context(|| format!("writing {}", out.display()))?;
            println!(
                "song_id={} level={} window_ms={}..={} groups={} hits={}{} out={}",
                header.song_id,
                arguments.level,
                arguments.start_ms,
                arguments.end_ms,
                groups.len(),
                chart.hit_count(),
                holds_suffix,
                out.display()
            );
        }
        None => {
            use std::io::Write as _;
            io::stdout()
                .write_all(text.as_bytes())
                .context("writing schedule to stdout")?;
        }
    }
    Ok(())
}
