//! Each reader turns a process's end, exit status and output into a verdict.

use zetesis_bench::config::Reads;
use zetesis_bench::reader::{Ending, ReadLimits, display_bytes, verdict};
use zetesis_bench::report::{DocumentIssue, Family, Route, StopReason, Unread, Verdict};
use zetesis_validation::answers;
use zetesis_validation::process::{Exit, Stop};

use crate::support::table::assert_rows;

const CLINGO_TWO: &[u8] = include_bytes!("../fixtures/bench/clingo-two-answers.json");
const CLINGO_UNSAT: &[u8] = include_bytes!("../fixtures/bench/clingo-unsatisfiable.json");
const CLINGO_OPTIMUM: &[u8] = include_bytes!("../fixtures/bench/clingo-optimum.json");
const ZETESIS_TWO: &[u8] = include_bytes!("../fixtures/bench/zetesis-two-answers.json");
const ZETESIS_UNSAT: &[u8] = include_bytes!("../fixtures/bench/zetesis-unsatisfiable.json");
const ZETESIS_DEADLINE: &[u8] = include_bytes!("../fixtures/bench/zetesis-deadline.json");

const LIMITS: ReadLimits = ReadLimits {
    capture_bytes: 1 << 20,
    answer_bytes: 1 << 20,
};

fn ended(code: i32, stdout: &[u8]) -> Ending<'_> {
    Ending {
        stop: Stop::Completed,
        exit: Some(Exit {
            code: Some(code),
            signal: None,
        }),
        failure: None,
        stdout,
    }
}

fn read(reads: Reads, code: i32, stdout: &[u8]) -> Verdict {
    verdict(reads, &ended(code, stdout), LIMITS)
}

fn family(verdict: &Verdict) -> &Family {
    match verdict {
        Verdict::Read { family } => family,
        other => panic!("expected a read family, got {other:?}"),
    }
}

/// The family `verdict` read, or the verdict when it read none.
fn read_family(verdict: Verdict) -> Result<Family, Verdict> {
    match verdict {
        Verdict::Read { family } => Ok(family),
        other => Err(other),
    }
}

/// The issue of the document `verdict` refused, or the verdict when it
/// refused no document.
fn issue(verdict: Verdict) -> Result<DocumentIssue, Verdict> {
    match verdict {
        Verdict::Unread {
            reason: Unread::Document { issue, .. },
        } => Ok(issue),
        other => Err(other),
    }
}

/// The verdict on a process that ended by `stop_kind` with `exit`, its
/// capture having failed as `ReadStdout: broken`.
fn stopped_by(stop_kind: Stop, exit: Option<Exit>) -> Verdict {
    let ending = Ending {
        stop: stop_kind,
        exit,
        failure: Some("ReadStdout: broken"),
        stdout: b"",
    };
    verdict(Reads::None, &ending, LIMITS)
}

#[test]
fn each_way_a_process_stops_is_read_as_tabled() {
    let killed = Exit {
        code: None,
        signal: Some(9),
    };
    let stopped = |reason| Verdict::Stopped { reason };
    let rows = [
        (
            "the bench deadline",
            stopped_by(Stop::Deadline, None),
            stopped(StopReason::BenchDeadline),
        ),
        (
            "cancellation",
            stopped_by(Stop::Cancelled, None),
            stopped(StopReason::Cancelled),
        ),
        (
            "the capture allowance",
            stopped_by(Stop::OutputLimit, None),
            stopped(StopReason::CaptureAllowance),
        ),
        (
            "a capture failure, with its description",
            stopped_by(Stop::Failure, None),
            stopped(StopReason::CaptureFailure {
                detail: "ReadStdout: broken".into(),
            }),
        ),
        (
            "a signal",
            stopped_by(Stop::Completed, Some(killed)),
            stopped(StopReason::Signal { signal: 9 }),
        ),
        (
            "an end without an exit status",
            stopped_by(Stop::Completed, None),
            stopped(StopReason::CaptureFailure {
                detail: "the process ended without an exit status".into(),
            }),
        ),
    ];
    assert_rows(rows);
}

#[test]
fn a_stop_precedes_the_reader() {
    // A deadline is a stop even for a system whose output is read.
    let ending = Ending {
        stop: Stop::Deadline,
        exit: None,
        failure: None,
        stdout: CLINGO_TWO,
    };
    assert_eq!(
        verdict(Reads::ClingoJson, &ending, LIMITS),
        Verdict::Stopped {
            reason: StopReason::BenchDeadline
        }
    );
}

#[test]
fn an_unread_system_is_unchecked_whatever_its_exit() {
    assert_eq!(read(Reads::None, 1, b"anything"), Verdict::Unchecked);
}

#[test]
fn each_read_document_counts_its_answer_sets_as_tabled() {
    let rows = [
        (
            "clingo, two answer sets",
            read(Reads::ClingoJson, 30, CLINGO_TWO),
            2,
        ),
        (
            "clingo, unsatisfiable",
            read(Reads::ClingoJson, 20, CLINGO_UNSAT),
            0,
        ),
        // optN prints the final incumbent once more before the optimal ones.
        (
            "clingo, the optimal answer sets alone",
            read(Reads::ClingoJson, 30, CLINGO_OPTIMUM),
            1,
        ),
        (
            "zetesis, two answer sets",
            read(Reads::ZetesisJson, 0, ZETESIS_TWO),
            2,
        ),
        (
            "zetesis, unsatisfiable",
            read(Reads::ZetesisJson, 0, ZETESIS_UNSAT),
            0,
        ),
    ];
    assert_rows(rows.map(|(row, verdict, expected)| {
        let found = read_family(verdict).map(|family| family.answer_sets);
        (row, found, Ok(expected))
    }));
}

#[test]
fn clingo_counts_distinct_displays() {
    let verdict = read(Reads::ClingoJson, 30, CLINGO_TWO);
    assert_eq!(family(&verdict).distinct_displays, 2);
}

// clingo has no route to check; zetesis's route is recorded unverified.
#[test]
fn each_reader_records_its_route_as_tabled() {
    let rows = [
        (
            "clingo",
            read(Reads::ClingoJson, 30, CLINGO_TWO),
            Route::NotApplicable,
        ),
        (
            "zetesis",
            read(Reads::ZetesisJson, 0, ZETESIS_TWO),
            Route::NotVerified,
        ),
    ];
    assert_rows(rows.map(|(row, verdict, expected)| {
        (
            row,
            read_family(verdict).map(|family| family.route),
            Ok(expected),
        )
    }));
}

// An exit outside a reader's codes is unread for its status; a clingo exit
// that contradicts its complete document is unread for the contradiction.
#[test]
fn each_exit_a_reader_refuses_is_unread_as_tabled() {
    let contradicts = |code, status: &str| Unread::ExitContradicts {
        code,
        detail: format!("the document reports a complete {status} search"),
    };
    let rows = [
        (
            "clingo, outside a decided search",
            read(Reads::ClingoJson, 65, CLINGO_TWO),
            Unread::ExitStatus { code: 65 },
        ),
        (
            "clingo, unsatisfiable over answer sets",
            read(Reads::ClingoJson, 20, CLINGO_TWO),
            contradicts(20, "satisfiable"),
        ),
        (
            "clingo, satisfiable over no answer set",
            read(Reads::ClingoJson, 30, CLINGO_UNSAT),
            contradicts(30, "unsatisfiable"),
        ),
        (
            "clingo, unexhausted over a complete document",
            read(Reads::ClingoJson, 10, CLINGO_TWO),
            contradicts(10, "satisfiable"),
        ),
        (
            "zetesis, an error",
            read(Reads::ZetesisJson, 2, ZETESIS_TWO),
            Unread::ExitStatus { code: 2 },
        ),
    ];
    assert_rows(rows.map(|(row, found, reason)| (row, found, Verdict::Unread { reason })));
}

#[test]
fn one_family_printed_by_two_systems_has_one_digest() {
    // The fixtures are the two systems' output for one program.
    let zetesis = read(Reads::ZetesisJson, 0, ZETESIS_TWO);
    let clingo = read(Reads::ClingoJson, 30, CLINGO_TWO);
    assert_eq!(family(&zetesis).sha256, family(&clingo).sha256);
}

#[test]
fn different_families_have_different_digests() {
    let two = read(Reads::ZetesisJson, 0, ZETESIS_TWO);
    let none = read(Reads::ZetesisJson, 0, ZETESIS_UNSAT);
    assert_ne!(family(&two).sha256, family(&none).sha256);
}

/// `fixture` with its outcome's fields set as `fields` gives them.
fn with_outcome(fixture: &[u8], fields: &serde_json::Value) -> Vec<u8> {
    let mut document: serde_json::Value = serde_json::from_slice(fixture).unwrap();
    for (key, value) in fields.as_object().unwrap() {
        document["outcome"][key] = value.clone();
    }
    serde_json::to_vec(&document).unwrap()
}

/// The deadline fixture, its outcome's fields set as `fields` gives them.
fn stop_document(fields: &serde_json::Value) -> Vec<u8> {
    with_outcome(ZETESIS_DEADLINE, fields)
}

/// A search stopped for `code`.
fn interruption(code: &str) -> serde_json::Value {
    serde_json::json!({"kind": "constraint", "code": code, "detail": "d"})
}

// zetesis ends a run its own clock or another limit stopped with exit 3.
// The stop that ended it is the publication's when publication stopped,
// since checked answers drain after the search stops.
#[test]
fn zetesis_stops_are_read_as_tabled() {
    let deadline = Verdict::Stopped {
        reason: StopReason::SolverDeadline,
    };
    let drained = stop_document(&serde_json::json!({
        "interruption": interruption("work_limit"),
        "publication_stop": {"phase": "encoding", "code": "deadline"},
        "completion": null, "coverage": "unavailable"
    }));
    let prepared =
        serde_json::json!({"kind": "prepared_objective", "code": "deadline", "detail": "d"});
    let rows = [
        (
            "a search deadline",
            ZETESIS_DEADLINE.to_vec(),
            deadline.clone(),
        ),
        (
            "a tie pass's deadline after a proved optimum",
            stop_document(&serde_json::json!({"optimization": {"optimal": true}})),
            deadline.clone(),
        ),
        (
            "a prepared objective's deadline",
            stop_document(&serde_json::json!({ "interruption": prepared })),
            deadline.clone(),
        ),
        (
            "another search stop",
            stop_document(&serde_json::json!({"interruption": interruption("work_limit")})),
            Verdict::Unread {
                reason: Unread::Interrupted {
                    code: "work_limit".into(),
                },
            },
        ),
        (
            "a publication deadline after a work limit",
            drained,
            deadline,
        ),
    ];
    assert_rows(
        rows.into_iter()
            .map(|(row, stdout, expected)| (row, read(Reads::ZetesisJson, 3, &stdout), expected)),
    );
}

#[test]
fn stopped_zetesis_documents_that_are_not_coherent_are_unread_as_tabled() {
    let rows = [
        ("not JSON", b"stopped".to_vec(), DocumentIssue::Json),
        (
            "another schema",
            std::str::from_utf8(ZETESIS_DEADLINE)
                .unwrap()
                .replace("\"schema\":3", "\"schema\":9")
                .into_bytes(),
            DocumentIssue::MalformedField,
        ),
        (
            "a complete document",
            ZETESIS_TWO.to_vec(),
            DocumentIssue::Contradiction,
        ),
        (
            "a reported error",
            stop_document(&serde_json::json!({"error": {"kind": "io"}})),
            DocumentIssue::Contradiction,
        ),
    ];
    assert_rows(rows.map(|(row, stdout, expected)| {
        let found = issue(read(Reads::ZetesisJson, 3, &stdout));
        (row, found, Ok(expected))
    }));
}

/// `fixture` with the first `from` replaced by `to`.
fn edited(fixture: &[u8], from: &str, to: &str) -> Vec<u8> {
    let text = std::str::from_utf8(fixture).unwrap();
    assert!(text.contains(from), "the fixture holds {from}");
    text.replacen(from, to, 1).into_bytes()
}

// A complete run's document is refused, with the issue that refuses it,
// when it is not a coherent record of a complete search; a zetesis document
// of a stopped run is unfinished under exit 0.
#[test]
fn documents_of_complete_runs_are_refused_as_tabled() {
    let small = ReadLimits {
        capture_bytes: 16,
        answer_bytes: 1 << 20,
    };
    let published = serde_json::json!({
        "publication_stop": {"phase": "encoding", "code": "deadline"}
    });
    let rows = [
        (
            "clingo, not UTF-8",
            read(Reads::ClingoJson, 30, &[0xff]),
            DocumentIssue::Utf8,
        ),
        (
            "clingo, not JSON",
            read(Reads::ClingoJson, 30, b"SATISFIABLE"),
            DocumentIssue::Json,
        ),
        (
            "clingo, without its result",
            read(Reads::ClingoJson, 30, b"{}"),
            DocumentIssue::MissingField,
        ),
        (
            "clingo, an incomplete enumeration",
            read(
                Reads::ClingoJson,
                30,
                &edited(CLINGO_TWO, "\"More\": \"no\"", "\"More\": \"yes\""),
            ),
            DocumentIssue::Incomplete,
        ),
        (
            "clingo, counts that disagree",
            read(
                Reads::ClingoJson,
                30,
                &edited(CLINGO_TWO, "\"Number\": 2", "\"Number\": 3"),
            ),
            DocumentIssue::Contradiction,
        ),
        (
            "zetesis, another schema",
            read(
                Reads::ZetesisJson,
                0,
                &edited(ZETESIS_TWO, "\"schema\":3", "\"schema\":9"),
            ),
            DocumentIssue::MalformedField,
        ),
        (
            "zetesis, a malformed atom",
            read(
                Reads::ZetesisJson,
                0,
                &edited(ZETESIS_TWO, "\"predicate\":\"a\"", "\"predicate\":\"A\""),
            ),
            DocumentIssue::Value,
        ),
        (
            "zetesis, over the capture bounds",
            verdict(Reads::ZetesisJson, &ended(0, ZETESIS_TWO), small),
            DocumentIssue::Limit,
        ),
        (
            "zetesis, a stopped document",
            read(Reads::ZetesisJson, 0, ZETESIS_DEADLINE),
            DocumentIssue::Incomplete,
        ),
        (
            "zetesis, a publication stop",
            read(
                Reads::ZetesisJson,
                0,
                &with_outcome(ZETESIS_TWO, &published),
            ),
            DocumentIssue::Incomplete,
        ),
    ];
    assert_rows(rows.map(|(row, verdict, expected)| (row, issue(verdict), Ok(expected))));
}

fn charged(reads: Reads, code: i32, stdout: &[u8], answer_bytes: u64) -> Verdict {
    let limits = ReadLimits {
        capture_bytes: 1 << 20,
        answer_bytes,
    };
    verdict(reads, &ended(code, stdout), limits)
}

// The two displays `a(1)` and `a(2)` are charged 5 bytes each: the symbol
// and the newline. Within the allowance a family reads as it does without
// one; over it, the verdict says so. zetesis's spelled symbols alone, 8
// bytes, exceed an allowance of 7 before any separator is charged.
#[test]
fn answer_byte_allowances_are_applied_as_tabled() {
    let over = |answer_bytes| Verdict::OverAnswerBytes { answer_bytes };
    let rows = [
        (
            "clingo within",
            charged(Reads::ClingoJson, 30, CLINGO_TWO, 10),
            read(Reads::ClingoJson, 30, CLINGO_TWO),
        ),
        (
            "clingo over",
            charged(Reads::ClingoJson, 30, CLINGO_TWO, 9),
            over(9),
        ),
        (
            "zetesis within",
            charged(Reads::ZetesisJson, 0, ZETESIS_TWO, 10),
            read(Reads::ZetesisJson, 0, ZETESIS_TWO),
        ),
        (
            "zetesis over",
            charged(Reads::ZetesisJson, 0, ZETESIS_TWO, 9),
            over(9),
        ),
        (
            "zetesis spellings over",
            charged(Reads::ZetesisJson, 0, ZETESIS_TWO, 7),
            over(7),
        ),
    ];
    assert_rows(rows);
}

// A display is charged its symbols, one space between symbols and a
// newline; an empty display, its newline alone.
#[test]
fn displays_are_charged_as_tabled() {
    let reported = |bytes: &[u8]| answers::clingo_json(bytes, answers::Limits::default()).unwrap();
    let rows = [
        (
            "an empty display",
            display_bytes(&reported(CLINGO_OPTIMUM)),
            Some(1),
        ),
        (
            "\"a(2) b\" and \"a(1)\"",
            display_bytes(&reported(&edited(
                CLINGO_TWO,
                "\"a(2)\"",
                "\"a(2)\", \"b\"",
            ))),
            Some(12),
        ),
    ];
    assert_rows(rows);
}

// zetesis's document is schema 4 since its statistics report the parallel
// region walk's engagement by work. Its records and outcome are schema 3's,
// so the reader reads each kind of document under either number alike.
#[test]
fn schema_four_documents_are_read_as_schema_three_ones() {
    let rows = [
        ("two answer sets", ZETESIS_TWO, 0),
        ("unsatisfiable", ZETESIS_UNSAT, 0),
        ("a deadline", ZETESIS_DEADLINE, 3),
    ];
    assert_rows(rows.map(|(row, three, code)| {
        let four = edited(three, "\"schema\":3", "\"schema\":4");
        (
            row,
            read(Reads::ZetesisJson, code, &four),
            read(Reads::ZetesisJson, code, three),
        )
    }));
}
