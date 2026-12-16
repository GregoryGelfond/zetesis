//! The terminal summary is a view of a report, with its one median.

use std::time::Duration;

use zetesis_bench::config::{Configuration, Reads};
use zetesis_bench::host::Host;
use zetesis_bench::report::{
    BatchIdentity, CaseIdentity, Family, Identities, Limits, Observation, Output, PeakMemory,
    Report, Role, Route, RunStatus, Sealed, Solver, StopReason, SystemIdentity, Tool, Verdict,
};
use zetesis_bench::summary::{median, text, write};

use crate::support::seals::{changed, file_seal, held};
use crate::support::table::assert_rows;

fn ms(milliseconds: u64) -> Duration {
    Duration::from_millis(milliseconds)
}

// No value has no median; an odd count's is the middle value; an even
// count's is the mean of the middle two, which does not overflow.
#[test]
fn medians_are_as_tabled() {
    let maximal = [Duration::MAX, Duration::MAX];
    assert_rows([
        ("no value", median(&[]), None),
        ("an odd count", median(&[ms(9), ms(1), ms(5)]), Some(ms(5))),
        (
            "an even count",
            median(&[ms(8), ms(1), ms(4), ms(100)]),
            Some(ms(6)),
        ),
        ("two maximal values", median(&maximal), Some(Duration::MAX)),
    ]);
}

fn read() -> Verdict {
    Verdict::Read {
        family: Family {
            sha256: String::new(),
            answer_sets: 1,
            distinct_displays: 1,
            route: Route::NotApplicable,
        },
    }
}

fn deadline() -> Verdict {
    Verdict::Stopped {
        reason: StopReason::BenchDeadline,
    }
}

fn failed_start() -> Verdict {
    Verdict::Stopped {
        reason: StopReason::FailedStart {
            detail: "denied".into(),
        },
    }
}

fn observation(system: &str, role: Role, wall: u64, verdict: Verdict) -> Observation {
    Observation {
        case: "t/a".into(),
        system: system.into(),
        round: 1,
        role,
        wall: ms(wall),
        peak_memory: PeakMemory::NotMeasured,
        exit: None,
        cleanup_failures: Vec::new(),
        stop: None,
        output: Output {
            bytes: 0,
            sha256: String::new(),
        },
        solver: Solver::Unknown,
        verdict,
    }
}

fn system(name: &str, executable: Sealed) -> SystemIdentity {
    SystemIdentity {
        name: name.into(),
        command: Vec::new(),
        reads: Reads::None,
        executable,
        solvers: Vec::new(),
        version: None,
    }
}

/// A report of the systems `zetesis` and `clingo`, whose executables held.
fn report(rounds: u32, status: RunStatus, observations: Vec<Observation>) -> Report {
    let systems = vec![system("zetesis", held()), system("clingo", held())];
    report_of(rounds, status, systems, observations)
}

/// A report of `systems` on the one case `t/a`.
fn report_of(
    rounds: u32,
    status: RunStatus,
    systems: Vec<SystemIdentity>,
    observations: Vec<Observation>,
) -> Report {
    built(rounds, status, systems, vec![case("t/a")], observations)
}

fn case(id: &str) -> CaseIdentity {
    CaseIdentity {
        id: id.into(),
        program: format!("corpus/{id}.lp"),
        files: Vec::new(),
    }
}

fn built(
    rounds: u32,
    status: RunStatus,
    systems: Vec<SystemIdentity>,
    cases: Vec<CaseIdentity>,
    observations: Vec<Observation>,
) -> Report {
    let text = "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"s\"\n\
                command = [\"s\", \"{program}\"]\nreads = \"none\"\n";
    let identities = Identities {
        tool: Tool {
            name: String::new(),
            version: String::new(),
            executable: file_seal(),
        },
        host: Host::default(),
        configuration: Configuration::parse(text.as_bytes())
            .unwrap()
            .file()
            .clone(),
        batch: BatchIdentity {
            name: "b".into(),
            sha256: String::new(),
            index_sha256: String::new(),
        },
        limits: Limits {
            deadline_seconds: 1,
            answer_bytes: 1,
            capture_bytes: 1,
        },
        rounds,
        warmups: 0,
        reference: None,
        systems,
        cases,
    };
    let planned = if status == RunStatus::Complete {
        observations.len()
    } else {
        STOPPED_EARLY_PLANNED
    };
    Report::new(identities, status, planned, observations).unwrap()
}

/// Processes planned in a report of a run that stopped early.
const STOPPED_EARLY_PLANNED: usize = 6;

fn line_of<'text>(text: &'text str, start: &str) -> &'text str {
    text.lines()
        .find(|line| line.trim_start().starts_with(start))
        .unwrap_or_else(|| panic!("no line starts with {start}:\n{text}"))
}

// A run checks no contract in this version, so every run is exploratory;
// one of fewer than three measured rounds is a screen besides.
#[test]
fn the_first_line_labels_a_run_by_its_rounds_as_tabled() {
    let first = |rounds| {
        let text = text(&report(rounds, RunStatus::Complete, Vec::new()));
        text.lines().next().unwrap_or_default().to_owned()
    };
    assert_rows(
        [
            (
                "one round",
                first(1),
                "1 measured round: a screen, exploratory",
            ),
            (
                "two rounds",
                first(2),
                "2 measured rounds: a screen, exploratory",
            ),
            ("three rounds", first(3), "3 measured rounds: exploratory"),
        ]
        .map(|(row, found, expected)| (row, found, expected.to_owned())),
    );
}

// The summary groups a report's observations once, so its cost grows with
// the observations, not with their number times the cells.
#[test]
fn a_summary_of_many_cases_is_written_at_once() {
    let cases: Vec<String> = (0..40_000).map(|case| format!("t/{case}")).collect();
    let observations = cases
        .iter()
        .map(|case| Observation {
            case: case.clone(),
            ..observation("zetesis", Role::Measured, 10, read())
        })
        .collect();
    let systems = vec![system("zetesis", held())];
    let identities = cases.iter().map(|id| case(id)).collect();
    let report = built(1, RunStatus::Complete, systems, identities, observations);
    let started = std::time::Instant::now();
    let text = text(&report);
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(text.matches("0.010 s").count(), cases.len());
}

/// The status line of a summary: the second.
fn status(report: &Report) -> String {
    let text = text(report);
    text.lines().nth(1).unwrap_or_default().to_owned()
}

// The status names how the run ended and counts the processes run among
// those planned, and apart from them those that could not start.
#[test]
fn the_status_line_is_as_tabled() {
    let ran = || observation("zetesis", Role::Measured, 10, read());
    let unstarted = Observation {
        stop: None,
        ..observation("clingo", Role::Measured, 0, failed_start())
    };
    let unreaped = RunStatus::ChildNotReaped { child: 42 };
    let rows = [
        (
            "cancelled",
            report(1, RunStatus::Cancelled, vec![ran()]),
            "cancelled: 1 of 6 processes run",
        ),
        (
            "a process could not start",
            report(1, RunStatus::Complete, vec![ran(), unstarted]),
            "complete: 1 of 2 processes run, 1 could not start",
        ),
        (
            "an unreaped child",
            report(1, unreaped, Vec::new()),
            "stopped: process 42 not reaped: 0 of 6 processes run",
        ),
    ];
    assert_rows(rows.map(|(row, report, expected)| (row, status(&report), expected.to_owned())));
}

#[test]
fn a_system_counts_each_verdict_of_its_measured_rounds() {
    let observations = vec![
        observation("zetesis", Role::Warmup, 10, deadline()),
        observation("zetesis", Role::Measured, 10, read()),
        observation("zetesis", Role::Measured, 10, deadline()),
        observation("zetesis", Role::Measured, 10, read()),
    ];
    let text = text(&report(3, RunStatus::Complete, observations));
    assert_eq!(line_of(&text, "zetesis"), "zetesis  deadline 1, read 2");
}

#[test]
fn a_system_without_a_measured_round_is_not_run() {
    let text = text(&report(1, RunStatus::Complete, Vec::new()));
    assert_eq!(line_of(&text, "clingo"), "clingo   not run");
}

/// The line of `zetesis` under the case `t/a` in the summary of `report`.
fn cell(report: &Report) -> String {
    let text = text(report);
    let case = text.split("t/a\n").nth(1).unwrap_or_default();
    line_of(case, "zetesis").to_owned()
}

// A case read in every round shows its median, of the measured rounds
// alone; an unchecked one says so beside it; one with a round stopped shows
// its verdicts; one missing rounds shows how many ran.
#[test]
fn a_case_s_line_is_as_tabled() {
    let measured = |wall, verdict| observation("zetesis", Role::Measured, wall, verdict);
    let rows = [
        (
            "read in every round",
            report(
                3,
                RunStatus::Complete,
                vec![
                    measured(300, read()),
                    measured(100, read()),
                    measured(200, read()),
                    observation("zetesis", Role::Warmup, 900, read()),
                ],
            ),
            "  zetesis  0.200 s",
        ),
        (
            "unchecked",
            report(
                1,
                RunStatus::Complete,
                vec![measured(1500, Verdict::Unchecked)],
            ),
            "  zetesis  1.500 s unchecked",
        ),
        (
            "a stopped round",
            report(
                2,
                RunStatus::Complete,
                vec![measured(100, read()), measured(100, deadline())],
            ),
            "  zetesis  deadline 1, read 1",
        ),
        (
            "missing rounds",
            report(3, RunStatus::Cancelled, vec![measured(100, read())]),
            "  zetesis  read 1 (1 of 3 rounds run)",
        ),
        (
            "missing rounds, one of them not started",
            report(
                3,
                RunStatus::Cancelled,
                vec![measured(100, read()), measured(0, failed_start())],
            ),
            "  zetesis  failed start 1, read 1 (1 of 3 rounds run)",
        ),
    ];
    assert_rows(rows.map(|(row, report, expected)| (row, cell(&report), expected.to_owned())));
}

/// The lines of `clingo` in the summary of `report`: its own, and the one
/// under the case `t/a`.
fn clingo_lines(report: &Report) -> (String, String) {
    let text = text(report);
    let case = text.split("t/a\n").nth(1).unwrap_or_default();
    (
        line_of(&text, "clingo").to_owned(),
        line_of(case, "clingo").to_owned(),
    )
}

// Which bytes ran for a system is not known when one of its executables
// changed during the run, or when its output named one that could not be
// sealed; each line of the system says it is unavailable, its own line why.
#[test]
fn each_unavailable_system_is_unavailable_in_every_line_as_tabled() {
    let measured = observation("clingo", Role::Measured, 100, read());
    let unsealed = Observation {
        solver: Solver::Unsealed {
            path: "/absent".into(),
            detail: "d".into(),
        },
        ..measured.clone()
    };
    let systems = vec![system("zetesis", held()), system("clingo", changed())];
    let lines = |line: &str| (line.to_owned(), "  clingo   unavailable".to_owned());
    assert_rows([
        (
            "an executable changed",
            clingo_lines(&report_of(1, RunStatus::Complete, systems, vec![measured])),
            lines("clingo   unavailable: an executable changed during the run"),
        ),
        (
            "a named executable could not be sealed",
            clingo_lines(&report(1, RunStatus::Complete, vec![unsealed])),
            lines("clingo   unavailable: an executable it named could not be sealed"),
        ),
    ]);
}

#[test]
fn the_summary_is_written_whole() {
    let report = report(1, RunStatus::Complete, Vec::new());
    let mut written = Vec::new();
    write(&report, &mut written).unwrap();
    assert_eq!(written, text(&report).into_bytes());
}
