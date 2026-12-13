//! Views of a [`Report`]: functions of the model, writing nothing themselves.

use std::fmt::Write as _;

use serde_json::{Value as Json, json};

use super::{CaseResult, Fault, Outcome, Refusal, Report, Started, Stop, Summary};

/// The JSON schema's name.
pub const SCHEMA: &str = "zetesis-corpus-test";
/// The JSON schema's version.
pub const VERSION: u64 = 1;

/// The report as JSON, schema [`SCHEMA`] version [`VERSION`].
#[must_use]
pub fn json(report: &Report) -> Json {
    json!({
        "schema": SCHEMA,
        "version": VERSION,
        "batch": { "name": report.batch, "sha256": report.batch_sha256 },
        "index_sha256": report.index_sha256,
        "runner": {
            "version": report.runner.version,
            "executable_sha256": report.runner.executable_sha256,
        },
        "profile": {
            "case_deadline_seconds": report.profile.deadline.as_secs_f64(),
            "answer_bytes": report.profile.answer_bytes,
        },
        "settings": { "threads": report.threads.get() },
        "cancelled": report.cancelled,
        "passed": report.passed(),
        "cases": report.cases.iter().map(case).collect::<Vec<_>>(),
    })
}

fn case(case: &CaseResult) -> Json {
    let (kind, detail) = outcome(&case.outcome);
    json!({
        "id": case.id,
        "path": case.path,
        "files": case.files.iter().map(|(path, sha256)| json!({ "path": path, "sha256": sha256 })).collect::<Vec<_>>(),
        "outcome": kind,
        "detail": detail,
        "families": case.families.iter().map(family).collect::<Vec<_>>(),
    })
}

fn family(summary: &Summary) -> Json {
    json!({
        "scenario": summary.scenario,
        "optimal": summary.optimal,
        "satisfiable": summary.satisfiable,
        "answer_sets": summary.answer_sets,
        "displays": summary.displays,
        "shown_sets": summary.shown_sets,
        "cost": summary.cost,
    })
}

/// An outcome's name and its detail; `null` when it has none.
fn outcome(outcome: &Outcome) -> (&'static str, Json) {
    match outcome {
        Outcome::Passed => ("passed", Json::Null),
        Outcome::Failed(mismatch) => (
            "failed",
            json!({ "line": mismatch.line, "expected": mismatch.expected, "found": mismatch.found }),
        ),
        Outcome::Refused(refusal) => ("refused", json!(refused(refusal))),
        Outcome::Inconclusive(stop) => ("inconclusive", json!(stopped(stop))),
        Outcome::Error(fault) => ("error", json!(faulted(fault))),
        Outcome::NotStarted => ("not-started", Json::Null),
    }
}

fn refused(refusal: &Refusal) -> String {
    match refusal {
        Refusal::Admission(reason) => format!("admission: {reason}"),
        Refusal::Clingcon => "the contract is checked with clingcon".into(),
    }
}

fn stopped(stop: &Stop) -> String {
    match stop {
        Stop::Deadline => "deadline".into(),
        Stop::Cancelled => "cancelled".into(),
        Stop::AnswerBudget => "answer budget".into(),
        Stop::Allowance(reason) => reason.clone(),
    }
}

fn faulted(fault: &Fault) -> String {
    match fault {
        Fault::Contract(reason) => format!("contract: {reason}"),
        Fault::Bundle(reason) => format!("files: {reason}"),
        Fault::Solver(reason) => format!("solver: {reason}"),
        Fault::Check(reason) => format!("check: {reason}"),
        Fault::Panic(reason) => format!("panic: {reason}"),
        Fault::DidNotReturn => "did not return".into(),
        Fault::Deadline => "deadline beyond the clock".into(),
        Fault::Thread(reason) => format!("thread: {reason}"),
    }
}

/// One line of the terminal table: the outcome and the case's id, then the
/// detail, if any.
fn line(case: &CaseResult) -> String {
    let (kind, detail) = outcome(&case.outcome);
    let detail = match (&case.outcome, detail) {
        (Outcome::Failed(mismatch), _) => format!(
            "  line {}: expected {}, found {}",
            mismatch.line, mismatch.expected, mismatch.found
        ),
        (_, Json::String(text)) => format!("  {text}"),
        _ => String::new(),
    };
    format!("{kind:<12} {}{detail}", case.id)
}

/// The progress line of a case as it starts: `[position/total] id`.
#[must_use]
pub fn started(case: Started<'_>) -> String {
    format!("[{}/{}] {}", case.position, case.total, case.id)
}

/// The terminal table: one line per case, then the totals.
#[must_use]
pub fn table(report: &Report) -> String {
    let mut text: String = report.cases.iter().map(|case| line(case) + "\n").collect();
    let count = |kind: &str| {
        report
            .cases
            .iter()
            .filter(|case| outcome(&case.outcome).0 == kind)
            .count()
    };
    let totals: Vec<String> = [
        "passed",
        "failed",
        "refused",
        "inconclusive",
        "error",
        "not-started",
    ]
    .into_iter()
    .map(|kind| format!("{} {kind}", count(kind)))
    .collect();
    let _ = writeln!(
        text,
        "{}: {}{}",
        report.batch,
        totals.join(", "),
        if report.cancelled { "; cancelled" } else { "" }
    );
    text
}

#[cfg(test)]
mod tests {
    use super::{Fault, faulted};

    #[test]
    fn each_fault_s_detail_names_its_kind() {
        let why = || "x".to_owned();
        let details = [
            (Fault::Contract(why()), "contract: x"),
            (Fault::Bundle(why()), "files: x"),
            (Fault::Solver(why()), "solver: x"),
            (Fault::Check(why()), "check: x"),
            (Fault::Panic(why()), "panic: x"),
            (Fault::DidNotReturn, "did not return"),
            (Fault::Deadline, "deadline beyond the clock"),
            (Fault::Thread(why()), "thread: x"),
        ];
        for (fault, detail) in details {
            assert_eq!(faulted(&fault), detail);
        }
    }
}
