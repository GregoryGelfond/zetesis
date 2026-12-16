//! A report serializes as one versioned JSON document of its observations.

use std::time::Duration;

use serde_json::json;
use zetesis_bench::config::Configuration;
use zetesis_bench::host::Host;
use zetesis_bench::report::{
    BatchIdentity, DocumentIssue, Family, Identities, Limits, Observation, Output, PeakMemory,
    Report, Role, Route, RunStatus, SCHEMA, Solver, StopReason, Tool, Unread, VERSION, Verdict,
};
use zetesis_validation::process::{Exit, Stop};

use crate::support::seals::file_seal;
use crate::support::table::assert_rows;

fn identities() -> Identities {
    let text = "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"s\"\n\
                command = [\"s\", \"{program}\"]\nreads = \"none\"\n";
    let configuration = Configuration::parse(text.as_bytes()).unwrap();
    Identities {
        tool: Tool {
            name: "zetesis-bench".into(),
            version: "0.0.0".into(),
            executable: file_seal(),
        },
        host: Host::default(),
        configuration: configuration.file().clone(),
        batch: BatchIdentity {
            name: "b".into(),
            sha256: "11".into(),
            index_sha256: "22".into(),
        },
        limits: Limits {
            deadline_seconds: 60,
            answer_bytes: 1024,
            capture_bytes: 2048,
        },
        rounds: 1,
        warmups: 0,
        reference: None,
        systems: Vec::new(),
        cases: Vec::new(),
    }
}

fn observation(verdict: Verdict) -> Observation {
    Observation {
        case: "t/a".into(),
        system: "s".into(),
        round: 1,
        role: Role::Measured,
        wall: Duration::from_millis(1500),
        peak_memory: PeakMemory::NotMeasured,
        exit: Some(Exit {
            code: Some(0),
            signal: None,
        }),
        cleanup_failures: Vec::new(),
        stop: Some(Stop::Completed),
        output: Output {
            bytes: 3,
            sha256: "33".into(),
        },
        solver: Solver::Unknown,
        verdict,
    }
}

fn document(observations: Vec<Observation>) -> serde_json::Value {
    let planned = observations.len();
    Report::new(identities(), RunStatus::Complete, planned, observations)
        .unwrap()
        .to_json()
        .unwrap()
}

#[test]
fn a_report_names_its_schema() {
    assert_eq!(document(Vec::new())["schema"], SCHEMA);
}

#[test]
fn a_report_names_its_version() {
    assert_eq!(document(Vec::new())["version"], VERSION);
}

#[test]
fn a_report_keeps_the_run_file_text() {
    let report = document(Vec::new());
    assert!(
        report["configuration"]["text"]
            .as_str()
            .unwrap()
            .starts_with("batch")
    );
}

#[test]
fn a_report_states_its_status_as_a_kind() {
    assert_eq!(document(Vec::new())["status"], json!({"kind": "complete"}));
}

#[test]
fn an_unreaped_child_is_named_in_the_status() {
    let report = Report::new(
        identities(),
        RunStatus::ChildNotReaped { child: 7 },
        1,
        Vec::new(),
    )
    .unwrap();
    assert_eq!(
        report.to_json().unwrap()["status"],
        json!({"kind": "child_not_reaped", "child": 7})
    );
}

#[test]
fn wall_time_is_written_in_seconds() {
    let report = document(vec![observation(Verdict::Unchecked)]);
    assert_eq!(report["observations"][0]["wall_seconds"], json!(1.5));
}

#[test]
fn unmeasured_memory_is_written_as_not_measured() {
    let report = document(vec![observation(Verdict::Unchecked)]);
    assert_eq!(
        report["observations"][0]["peak_memory"],
        json!({"kind": "not_measured"})
    );
}

#[test]
fn a_stop_is_written_with_its_reason() {
    let report = document(vec![observation(Verdict::Stopped {
        reason: StopReason::Signal { signal: 9 },
    })]);
    assert_eq!(
        report["observations"][0]["verdict"],
        json!({"kind": "stopped", "reason": {"kind": "signal", "signal": 9}})
    );
}

#[test]
fn a_read_family_is_written_with_its_route() {
    let report = document(vec![observation(Verdict::Read {
        family: Family {
            sha256: "44".into(),
            answer_sets: 2,
            distinct_displays: 1,
            route: Route::NotVerified,
        },
    })]);
    assert_eq!(
        report["observations"][0]["verdict"]["family"]["route"],
        "not_verified"
    );
}

#[test]
fn a_document_refusal_is_written_with_its_issue() {
    let report = document(vec![observation(Verdict::Unread {
        reason: Unread::Document {
            issue: DocumentIssue::Incomplete,
            detail: "d".into(),
        },
    })]);
    assert_eq!(
        report["observations"][0]["verdict"]["reason"]["issue"],
        "incomplete"
    );
}

#[test]
fn read_and_unchecked_verdicts_are_timed() {
    let family = Family {
        sha256: String::new(),
        answer_sets: 0,
        distinct_displays: 0,
        route: Route::NotApplicable,
    };
    assert!(Verdict::Read { family }.timed() && Verdict::Unchecked.timed());
}

#[test]
fn verdicts_without_answers_are_not_timed() {
    let untimed = [
        Verdict::Stopped {
            reason: StopReason::BenchDeadline,
        },
        Verdict::Unread {
            reason: Unread::ExitStatus { code: 2 },
        },
        Verdict::OverAnswerBytes { answer_bytes: 1 },
    ];
    assert!(untimed.iter().all(|verdict| !verdict.timed()));
}

#[test]
fn every_stop_reason_has_its_own_label() {
    let reasons = [
        StopReason::BenchDeadline,
        StopReason::SolverDeadline,
        StopReason::CaptureAllowance,
        StopReason::Signal { signal: 9 },
        StopReason::FailedStart {
            detail: String::new(),
        },
        StopReason::Cancelled,
        StopReason::CaptureFailure {
            detail: String::new(),
        },
    ];
    let labels: std::collections::BTreeSet<_> = reasons
        .into_iter()
        .map(|reason| Verdict::Stopped { reason }.label())
        .collect();
    assert_eq!(labels.len(), 7);
}

#[test]
fn each_verdict_kind_has_its_own_label() {
    let family = Family {
        sha256: String::new(),
        answer_sets: 0,
        distinct_displays: 0,
        route: Route::NotApplicable,
    };
    let labels = [
        Verdict::Unread {
            reason: Unread::ExitStatus { code: 2 },
        }
        .label(),
        Verdict::OverAnswerBytes { answer_bytes: 1 }.label(),
        Verdict::Read { family }.label(),
        Verdict::Unchecked.label(),
    ];
    assert_eq!(labels, ["unread", "over answer bytes", "read", "unchecked"]);
}

#[test]
fn a_report_keeps_its_observations_in_order() {
    let mut second = observation(Verdict::Unchecked);
    second.round = 2;
    let report = Report::new(
        identities(),
        RunStatus::Complete,
        2,
        vec![observation(Verdict::Unchecked), second],
    )
    .unwrap();
    let rounds: Vec<u32> = report.observations().iter().map(|o| o.round).collect();
    assert_eq!(rounds, [1, 2]);
}

/// Whether a report of a run of `status`, `planned` processes and
/// `observed` observations can be made.
fn fits(status: RunStatus, planned: usize, observed: usize) -> bool {
    let observations = vec![observation(Verdict::Unchecked); observed];
    Report::new(identities(), status, planned, observations).is_ok()
}

// A complete run observed every process it planned; a run that stopped
// early observed no more than it planned.
#[test]
fn whether_observations_fit_a_run_is_as_tabled() {
    assert_rows([
        (
            "complete, every process observed",
            fits(RunStatus::Complete, 2, 2),
            true,
        ),
        (
            "complete, a process unobserved",
            fits(RunStatus::Complete, 1, 0),
            false,
        ),
        (
            "cancelled, a process unobserved",
            fits(RunStatus::Cancelled, 1, 0),
            true,
        ),
        (
            "cancelled after its last process",
            fits(RunStatus::Cancelled, 1, 1),
            true,
        ),
        (
            "more observations than planned",
            fits(RunStatus::Cancelled, 1, 2),
            false,
        ),
    ]);
}
