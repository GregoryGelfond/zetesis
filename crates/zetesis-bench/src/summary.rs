//! The terminal summary `measure` prints: a view of a [`Report`], holding
//! no measurement of its own.
//!
//! For each system it counts the verdicts of the measured rounds. For each
//! case and system it gives the [`median`] wall time of the measured rounds
//! when every round scheduled was read (or, for a system whose output is not
//! read, every round is unchecked, and says so); otherwise the verdicts.
//! The measured observations are grouped once, by case and system, so the
//! cost grows with the observations and the cells, not their product.
//!
//! Every run is labelled exploratory: this version checks no contract, so
//! no run supports a claim (`docs/0.10.0/bench.md`, section 4). A run of
//! fewer than [`CLAIM_ROUNDS`] measured rounds is also labelled a screen.
//! A system whose measurements are unavailable
//! ([`crate::report::Report::unavailable`]) has every line say so, its own
//! line why. Lines stay short: names come first, one per line.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io;
use std::time::Duration;

use crate::report::{Observation, Report, Role, RunStatus, Unavailable, Verdict};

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
    let measured = Measured::of(report);
    let width = report
        .systems()
        .iter()
        .map(|system| system.name.len())
        .max()
        .unwrap_or(0);
    let unavailable = report.unavailable();
    for (system, unavailable) in report.systems().iter().zip(&unavailable) {
        let line = match unavailable {
            None => counts(measured.system(&system.name)),
            Some(Unavailable::Changed) => CHANGED.to_owned(),
            Some(Unavailable::Unsealed) => UNSEALED.to_owned(),
        };
        let _ = writeln!(text, "{:width$}  {line}", system.name);
    }
    for case in report.cases() {
        let _ = writeln!(text, "\n{}", case.id);
        for (system, unavailable) in report.systems().iter().zip(&unavailable) {
            let cell = match unavailable {
                None => cell(measured.cell(&case.id, &system.name), report.rounds()),
                Some(_) => UNAVAILABLE.to_owned(),
            };
            let _ = writeln!(text, "  {:width$}  {cell}", system.name);
        }
    }
    text
}

/// The label of a run that checks no contract.
const EXPLORATORY: &str = "exploratory";

/// The cell of a system whose measurements are unavailable.
const UNAVAILABLE: &str = "unavailable";

/// The line of a system whose executable changed during the run.
const CHANGED: &str = "unavailable: an executable changed during the run";

/// The line of a system whose output named an executable that could not
/// be sealed.
const UNSEALED: &str = "unavailable: an executable it named could not be sealed";

fn header(report: &Report, text: &mut String) {
    let rounds = report.rounds();
    let plural = if rounds == 1 { "" } else { "s" };
    let screen = if rounds < CLAIM_ROUNDS {
        "a screen, "
    } else {
        ""
    };
    let _ = writeln!(
        text,
        "{rounds} measured round{plural}: {screen}{EXPLORATORY}"
    );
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

/// A report's measured observations, grouped in one pass: by case and
/// system, and by system.
struct Measured<'report> {
    cells: BTreeMap<(&'report str, &'report str), Vec<&'report Observation>>,
    systems: BTreeMap<&'report str, Vec<&'report Observation>>,
}

impl<'report> Measured<'report> {
    fn of(report: &'report Report) -> Self {
        let mut measured = Self {
            cells: BTreeMap::new(),
            systems: BTreeMap::new(),
        };
        let observations = report.observations().iter();
        for observation in observations.filter(|observation| observation.role == Role::Measured) {
            let (case, system) = (observation.case.as_str(), observation.system.as_str());
            measured
                .cells
                .entry((case, system))
                .or_default()
                .push(observation);
            measured
                .systems
                .entry(system)
                .or_default()
                .push(observation);
        }
        measured
    }

    /// The measured observations of `system`, on every case.
    fn system(&self, system: &str) -> &[&'report Observation] {
        self.systems.get(system).map_or(&[], Vec::as_slice)
    }

    /// The measured observations of `system` on `case`.
    fn cell(&self, case: &'report str, system: &'report str) -> &[&'report Observation] {
        self.cells.get(&(case, system)).map_or(&[], Vec::as_slice)
    }
}

/// Each verdict's label with its count, in the labels' order.
fn counts(observations: &[&Observation]) -> String {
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
/// of one kind, else the verdicts and how many rounds ran, a round that
/// could not start counted among the verdicts alone.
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
        _ if complete => counts(rounds),
        _ => format!(
            "{} ({} of {scheduled} rounds run)",
            counts(rounds),
            rounds.iter().filter(|round| round.started()).count()
        ),
    }
}
