//! The terminal summary `measure` prints: a view of a [`Report`], holding
//! no measurement of its own.
//!
//! For each system it counts the verdicts of the measured rounds. For each
//! case and system it gives the [`median`] wall time of the measured rounds
//! when every round scheduled was read (or, for a system whose output is not
//! read, every round is unchecked, and says so); otherwise the verdicts.
//! A run of fewer than [`CLAIM_ROUNDS`] measured rounds is labelled a
//! screen. A system whose executable changed during the run
//! ([`crate::report::SystemIdentity::held`]) has every measurement
//! unavailable. Lines stay short: names come first, one per line.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io;
use std::time::Duration;

use crate::report::{Observation, Report, Role, RunStatus, Verdict};

/// Measured rounds below which a run is a screen and supports no claim.
pub const CLAIM_ROUNDS: u32 = 3;

/// The median of `values`: the middle value, or the mean of the two middle
/// values of an even count; `None` for no value. The order of `values` does
/// not matter.
#[must_use]
pub fn median(values: &[Duration]) -> Option<Duration> {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let middle = sorted.len() / 2;
    match sorted.len() {
        0 => None,
        length if length % 2 == 1 => Some(sorted[middle]),
        // The values are sorted, so the difference never saturates.
        _ => Some(sorted[middle - 1] + sorted[middle].saturating_sub(sorted[middle - 1]) / 2),
    }
}

/// Write the summary of `report` to `output`.
///
/// # Errors
/// The error of writing to `output`.
pub fn write(report: &Report, output: &mut impl io::Write) -> io::Result<()> {
    output.write_all(text(report).as_bytes())
}

/// The summary of `report` as text.
#[must_use]
pub fn text(report: &Report) -> String {
    let mut text = String::new();
    header(report, &mut text);
    let width = report
        .systems()
        .iter()
        .map(|system| system.name.len())
        .max()
        .unwrap_or(0);
    for system in report.systems() {
        let line = if system.held() {
            counts(measured(report, None, &system.name))
        } else {
            CHANGED.to_owned()
        };
        let _ = writeln!(text, "{:width$}  {line}", system.name);
    }
    for case in report.cases() {
        let _ = writeln!(text, "\n{}", case.id);
        for system in report.systems() {
            let rounds = measured(report, Some(&case.id), &system.name);
            let cell = if system.held() {
                cell(&rounds, report.rounds())
            } else {
                UNAVAILABLE.to_owned()
            };
            let _ = writeln!(text, "  {:width$}  {cell}", system.name);
        }
    }
    text
}

/// The cell of a system whose executable changed during the run.
const UNAVAILABLE: &str = "unavailable";

/// The line of a system whose executable changed during the run.
const CHANGED: &str = "unavailable: an executable changed during the run";

fn header(report: &Report, text: &mut String) {
    let rounds = report.rounds();
    let plural = if rounds == 1 { "" } else { "s" };
    let screen = if rounds < CLAIM_ROUNDS {
        ": a screen"
    } else {
        ""
    };
    let _ = writeln!(text, "{rounds} measured round{plural}{screen}");
    let status = match report.status() {
        RunStatus::Complete => "complete".to_owned(),
        RunStatus::Cancelled => "cancelled".to_owned(),
        RunStatus::ChildNotReaped { child } => format!("stopped: process {child} not reaped"),
    };
    let run = report.processes_run();
    let _ = write!(
        text,
        "{status}: {run} of {} processes run",
        report.planned_processes()
    );
    match report.observations().len() - run {
        0 => text.push_str("\n\n"),
        failed => {
            let _ = write!(text, ", {failed} could not start\n\n");
        }
    }
}

/// The measured observations of `system`, on `case` or on every case.
fn measured<'report>(
    report: &'report Report,
    case: Option<&str>,
    system: &str,
) -> Vec<&'report Observation> {
    report
        .observations()
        .iter()
        .filter(|observation| {
            observation.role == Role::Measured
                && observation.system == system
                && case.is_none_or(|case| observation.case == case)
        })
        .collect()
}

/// Each verdict's label with its count, in the labels' order.
fn counts(observations: Vec<&Observation>) -> String {
    let mut counts = BTreeMap::<&str, usize>::new();
    for observation in observations {
        *counts.entry(observation.verdict.label()).or_default() += 1;
    }
    if counts.is_empty() {
        return "not run".to_owned();
    }
    let counts: Vec<String> = counts
        .into_iter()
        .map(|(label, count)| format!("{label} {count}"))
        .collect();
    counts.join(", ")
}

/// One case and system: the median when every scheduled round has a time
/// of one kind, else the verdicts and how many rounds ran.
fn cell(rounds: &[&Observation], scheduled: u32) -> String {
    let all = |kind: fn(&Verdict) -> bool| rounds.iter().all(|round| kind(&round.verdict));
    let complete = u32::try_from(rounds.len()).is_ok_and(|count| count == scheduled);
    let walls: Vec<Duration> = rounds.iter().map(|round| round.wall).collect();
    let time = median(&walls).map(|wall| format!("{:.3} s", wall.as_secs_f64()));
    match time {
        Some(time) if complete && all(|verdict| matches!(verdict, Verdict::Read { .. })) => time,
        Some(time) if complete && all(|verdict| matches!(verdict, Verdict::Unchecked)) => {
            format!("{time} unchecked")
        }
        _ if complete => counts(rounds.to_vec()),
        _ => format!(
            "{} ({} of {scheduled} rounds run)",
            counts(rounds.to_vec()),
            rounds.len()
        ),
    }
}
