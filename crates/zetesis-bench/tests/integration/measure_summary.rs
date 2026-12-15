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

fn ms(milliseconds: u64) -> Duration {
    Duration::from_millis(milliseconds)
}

#[test]
fn no_value_has_no_median() {
    assert_eq!(median(&[]), None);
}

#[test]
fn the_median_of_an_odd_count_is_the_middle_value() {
    assert_eq!(median(&[ms(9), ms(1), ms(5)]), Some(ms(5)));
}

#[test]
fn the_median_of_an_even_count_is_the_mean_of_the_middle_values() {
    assert_eq!(median(&[ms(8), ms(1), ms(4), ms(100)]), Some(ms(6)));
}

#[test]
fn the_median_of_two_maximal_values_does_not_overflow() {
    assert_eq!(median(&[Duration::MAX, Duration::MAX]), Some(Duration::MAX));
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

fn report_of(
    rounds: u32,
    status: RunStatus,
    systems: Vec<SystemIdentity>,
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
        cases: vec![CaseIdentity {
            id: "t/a".into(),
            program: "corpus/a.lp".into(),
            files: Vec::new(),
        }],
    };
    Report::new(identities, status, 6, observations)
}

fn line_of<'text>(text: &'text str, start: &str) -> &'text str {
    text.lines()
        .find(|line| line.trim_start().starts_with(start))
        .unwrap_or_else(|| panic!("no line starts with {start}:\n{text}"))
}

#[test]
fn fewer_than_three_rounds_are_a_screen() {
    let text = text(&report(2, RunStatus::Complete, Vec::new()));
    assert!(text.starts_with("2 measured rounds: a screen"), "{text}");
}

#[test]
fn three_rounds_are_not_a_screen() {
    let text = text(&report(3, RunStatus::Complete, Vec::new()));
    assert!(!text.contains("screen"), "{text}");
}

#[test]
fn one_round_is_named_in_the_singular() {
    let text = text(&report(1, RunStatus::Complete, Vec::new()));
    assert!(text.starts_with("1 measured round: a screen"), "{text}");
}

#[test]
fn the_status_counts_the_processes_run() {
    let observations = vec![observation("zetesis", Role::Measured, 10, read())];
    let text = text(&report(1, RunStatus::Cancelled, observations));
    assert!(text.contains("cancelled: 1 of 6 processes run"), "{text}");
}

#[test]
fn the_status_counts_the_processes_that_could_not_start_apart() {
    let mut failed = observation("zetesis", Role::Measured, 0, failed_start());
    failed.stop = None;
    let ran = observation("clingo", Role::Measured, 10, read());
    let text = text(&report(1, RunStatus::Complete, vec![failed, ran]));
    assert!(
        text.contains("complete: 1 of 6 processes run, 1 could not start"),
        "{text}"
    );
}

#[test]
fn an_unreaped_child_is_named_in_the_status() {
    let text = text(&report(
        1,
        RunStatus::ChildNotReaped { child: 42 },
        Vec::new(),
    ));
    assert!(text.contains("process 42 not reaped"), "{text}");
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

#[test]
fn a_case_read_in_every_round_shows_its_median() {
    let observations = vec![
        observation("zetesis", Role::Measured, 300, read()),
        observation("zetesis", Role::Measured, 100, read()),
        observation("zetesis", Role::Measured, 200, read()),
        observation("zetesis", Role::Warmup, 900, read()),
    ];
    let text = text(&report(3, RunStatus::Complete, observations));
    let case = text.split("t/a\n").nth(1).unwrap();
    assert_eq!(line_of(case, "zetesis"), "  zetesis  0.200 s");
}

#[test]
fn an_unchecked_case_says_so_beside_its_median() {
    let observations = vec![observation(
        "zetesis",
        Role::Measured,
        1500,
        Verdict::Unchecked,
    )];
    let text = text(&report(1, RunStatus::Complete, observations));
    assert!(text.contains("  zetesis  1.500 s unchecked"), "{text}");
}

#[test]
fn a_case_with_a_stopped_round_shows_its_verdicts() {
    let observations = vec![
        observation("zetesis", Role::Measured, 100, read()),
        observation("zetesis", Role::Measured, 100, deadline()),
    ];
    let text = text(&report(2, RunStatus::Complete, observations));
    let case = text.split("t/a\n").nth(1).unwrap();
    assert_eq!(line_of(case, "zetesis"), "  zetesis  deadline 1, read 1");
}

#[test]
fn a_case_missing_rounds_shows_how_many_ran() {
    let observations = vec![observation("zetesis", Role::Measured, 100, read())];
    let text = text(&report(3, RunStatus::Cancelled, observations));
    let case = text.split("t/a\n").nth(1).unwrap();
    assert_eq!(
        line_of(case, "zetesis"),
        "  zetesis  read 1 (1 of 3 rounds run)"
    );
}

#[test]
fn a_system_whose_executable_changed_is_unavailable_in_every_line() {
    let observations = vec![observation("clingo", Role::Measured, 100, read())];
    let systems = vec![system("zetesis", held()), system("clingo", changed())];
    let text = text(&report_of(1, RunStatus::Complete, systems, observations));
    let case = text.split("t/a\n").nth(1).unwrap();
    assert_eq!(
        (line_of(&text, "clingo"), line_of(case, "clingo")),
        (
            "clingo   unavailable: an executable changed during the run",
            "  clingo   unavailable"
        )
    );
}

#[test]
fn the_summary_is_written_whole() {
    let report = report(1, RunStatus::Complete, Vec::new());
    let mut written = Vec::new();
    write(&report, &mut written).unwrap();
    assert_eq!(written, text(&report).into_bytes());
}
