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

fn reason(verdict: Verdict) -> Unread {
    match verdict {
        Verdict::Unread { reason } => reason,
        other => panic!("expected an unread document, got {other:?}"),
    }
}

fn stop(verdict: Verdict) -> StopReason {
    match verdict {
        Verdict::Stopped { reason } => reason,
        other => panic!("expected a stop, got {other:?}"),
    }
}

fn stopped_by(stop_kind: Stop, exit: Option<Exit>) -> StopReason {
    let ending = Ending {
        stop: stop_kind,
        exit,
        failure: Some("ReadStdout: broken"),
        stdout: b"",
    };
    stop(verdict(Reads::None, &ending, LIMITS))
}

#[test]
fn the_bench_deadline_is_a_stop() {
    assert_eq!(stopped_by(Stop::Deadline, None), StopReason::BenchDeadline);
}

#[test]
fn cancellation_is_a_stop() {
    assert_eq!(stopped_by(Stop::Cancelled, None), StopReason::Cancelled);
}

#[test]
fn the_capture_allowance_is_a_stop() {
    assert_eq!(
        stopped_by(Stop::OutputLimit, None),
        StopReason::CaptureAllowance
    );
}

#[test]
fn a_capture_failure_keeps_its_description() {
    assert_eq!(
        stopped_by(Stop::Failure, None),
        StopReason::CaptureFailure {
            detail: "ReadStdout: broken".into()
        }
    );
}

#[test]
fn a_signal_is_a_stop() {
    let exit = Exit {
        code: None,
        signal: Some(9),
    };
    assert_eq!(
        stopped_by(Stop::Completed, Some(exit)),
        StopReason::Signal { signal: 9 }
    );
}

#[test]
fn a_completed_process_without_an_exit_is_a_capture_failure() {
    assert!(matches!(
        stopped_by(Stop::Completed, None),
        StopReason::CaptureFailure { .. }
    ));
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
        stop(verdict(Reads::ClingoJson, &ending, LIMITS)),
        StopReason::BenchDeadline
    );
}

#[test]
fn an_unread_system_is_unchecked_whatever_its_exit() {
    assert_eq!(read(Reads::None, 1, b"anything"), Verdict::Unchecked);
}

#[test]
fn clingo_reads_every_answer_set() {
    assert_eq!(
        family(&read(Reads::ClingoJson, 30, CLINGO_TWO)).answer_sets,
        2
    );
}

#[test]
fn clingo_counts_distinct_displays() {
    let verdict = read(Reads::ClingoJson, 30, CLINGO_TWO);
    assert_eq!(family(&verdict).distinct_displays, 2);
}

#[test]
fn clingo_has_no_route_to_check() {
    let verdict = read(Reads::ClingoJson, 30, CLINGO_TWO);
    assert_eq!(family(&verdict).route, Route::NotApplicable);
}

#[test]
fn clingo_reads_an_unsatisfiable_program() {
    let verdict = read(Reads::ClingoJson, 20, CLINGO_UNSAT);
    assert_eq!(family(&verdict).answer_sets, 0);
}

#[test]
fn clingo_reads_the_optimal_answer_sets_alone() {
    // optN prints the final incumbent once more before the optimal ones.
    let verdict = read(Reads::ClingoJson, 30, CLINGO_OPTIMUM);
    assert_eq!(family(&verdict).answer_sets, 1);
}

#[test]
fn a_clingo_exit_outside_a_decided_search_is_unread() {
    assert_eq!(
        reason(read(Reads::ClingoJson, 65, CLINGO_TWO)),
        Unread::ExitStatus { code: 65 }
    );
}

#[test]
fn an_unsatisfiable_exit_contradicts_answer_sets() {
    assert!(matches!(
        reason(read(Reads::ClingoJson, 20, CLINGO_TWO)),
        Unread::ExitContradicts { code: 20, .. }
    ));
}

#[test]
fn a_satisfiable_exit_contradicts_no_answer_set() {
    assert!(matches!(
        reason(read(Reads::ClingoJson, 30, CLINGO_UNSAT)),
        Unread::ExitContradicts { code: 30, .. }
    ));
}

#[test]
fn an_unexhausted_clingo_exit_contradicts_a_complete_document() {
    assert!(matches!(
        reason(read(Reads::ClingoJson, 10, CLINGO_TWO)),
        Unread::ExitContradicts { code: 10, .. }
    ));
}

#[test]
fn a_clingo_document_that_is_not_json_is_unread() {
    assert!(matches!(
        reason(read(Reads::ClingoJson, 30, b"SATISFIABLE")),
        Unread::Document {
            issue: DocumentIssue::Json,
            ..
        }
    ));
}

#[test]
fn an_incomplete_clingo_enumeration_is_unread() {
    let text = std::str::from_utf8(CLINGO_TWO)
        .unwrap()
        .replace("\"More\": \"no\"", "\"More\": \"yes\"");
    assert!(matches!(
        reason(read(Reads::ClingoJson, 30, text.as_bytes())),
        Unread::Document {
            issue: DocumentIssue::Incomplete,
            ..
        }
    ));
}

#[test]
fn zetesis_reads_every_answer_set() {
    assert_eq!(
        family(&read(Reads::ZetesisJson, 0, ZETESIS_TWO)).answer_sets,
        2
    );
}

#[test]
fn zetesis_reads_an_unsatisfiable_program() {
    let verdict = read(Reads::ZetesisJson, 0, ZETESIS_UNSAT);
    assert_eq!(family(&verdict).answer_sets, 0);
}

#[test]
fn a_zetesis_route_is_recorded_as_not_verified() {
    let verdict = read(Reads::ZetesisJson, 0, ZETESIS_TWO);
    assert_eq!(family(&verdict).route, Route::NotVerified);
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
    let rows = [
        (
            "a search deadline",
            ZETESIS_DEADLINE.to_vec(),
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
    assert_rows(rows.into_iter().map(|(row, stdout, expected)| {
        (
            row,
            document_issue(Reads::ZetesisJson, 3, &stdout),
            expected,
        )
    }));
}

#[test]
fn complete_zetesis_exits_refuse_unfinished_documents_as_tabled() {
    let rows = [
        (
            "a stopped document",
            ZETESIS_DEADLINE.to_vec(),
            DocumentIssue::Incomplete,
        ),
        (
            "a publication stop",
            with_outcome(
                ZETESIS_TWO,
                &serde_json::json!({
                    "publication_stop": {"phase": "encoding", "code": "deadline"}
                }),
            ),
            DocumentIssue::Incomplete,
        ),
    ];
    assert_rows(rows.into_iter().map(|(row, stdout, expected)| {
        (
            row,
            document_issue(Reads::ZetesisJson, 0, &stdout),
            expected,
        )
    }));
}

#[test]
fn a_zetesis_error_exit_is_unread() {
    assert_eq!(
        reason(read(Reads::ZetesisJson, 2, ZETESIS_TWO)),
        Unread::ExitStatus { code: 2 }
    );
}

#[test]
fn output_over_the_capture_bounds_is_a_limit_refusal() {
    let limits = ReadLimits {
        capture_bytes: 16,
        answer_bytes: 1 << 20,
    };
    let verdict = verdict(Reads::ZetesisJson, &ended(0, ZETESIS_TWO), limits);
    assert!(matches!(
        reason(verdict),
        Unread::Document {
            issue: DocumentIssue::Limit,
            ..
        }
    ));
}

fn charged(reads: Reads, code: i32, stdout: &[u8], answer_bytes: u64) -> Verdict {
    let limits = ReadLimits {
        capture_bytes: 1 << 20,
        answer_bytes,
    };
    verdict(reads, &ended(code, stdout), limits)
}

// The two displays `a(1)` and `a(2)` are charged 5 bytes each: the symbol
// and the newline.
#[test]
fn clingo_displays_within_the_answer_bytes_are_read() {
    let verdict = charged(Reads::ClingoJson, 30, CLINGO_TWO, 10);
    assert!(matches!(verdict, Verdict::Read { .. }));
}

#[test]
fn clingo_displays_over_the_answer_bytes_are_unavailable() {
    let verdict = charged(Reads::ClingoJson, 30, CLINGO_TWO, 9);
    assert_eq!(verdict, Verdict::OverAnswerBytes { answer_bytes: 9 });
}

#[test]
fn zetesis_displays_within_the_answer_bytes_are_read() {
    let verdict = charged(Reads::ZetesisJson, 0, ZETESIS_TWO, 10);
    assert!(matches!(verdict, Verdict::Read { .. }));
}

#[test]
fn zetesis_displays_over_the_answer_bytes_are_unavailable() {
    let verdict = charged(Reads::ZetesisJson, 0, ZETESIS_TWO, 9);
    assert_eq!(verdict, Verdict::OverAnswerBytes { answer_bytes: 9 });
}

#[test]
fn zetesis_spellings_over_the_answer_bytes_are_unavailable() {
    // The spelled symbols alone, 8 bytes, exceed the limit before any
    // separator is charged.
    let verdict = charged(Reads::ZetesisJson, 0, ZETESIS_TWO, 7);
    assert_eq!(verdict, Verdict::OverAnswerBytes { answer_bytes: 7 });
}

#[test]
fn an_empty_display_is_charged_its_newline() {
    let reported = answers::clingo_json(CLINGO_OPTIMUM, answers::Limits::default()).unwrap();
    assert_eq!(display_bytes(&reported), Some(1));
}

#[test]
fn a_display_is_charged_one_space_between_symbols() {
    let text = std::str::from_utf8(CLINGO_TWO)
        .unwrap()
        .replacen("\"a(2)\"", "\"a(2)\", \"b\"", 1);
    let reported = answers::clingo_json(text.as_bytes(), answers::Limits::default()).unwrap();
    // "a(2) b\n" and "a(1)\n".
    assert_eq!(display_bytes(&reported), Some(12));
}

fn document_issue(reads: Reads, code: i32, stdout: &[u8]) -> DocumentIssue {
    match reason(read(reads, code, stdout)) {
        Unread::Document { issue, .. } => issue,
        other => panic!("expected a refused document, got {other:?}"),
    }
}

#[test]
fn output_that_is_not_utf8_is_refused_as_such() {
    assert_eq!(
        document_issue(Reads::ClingoJson, 30, &[0xff]),
        DocumentIssue::Utf8
    );
}

#[test]
fn a_clingo_document_without_its_result_misses_a_field() {
    assert_eq!(
        document_issue(Reads::ClingoJson, 30, b"{}"),
        DocumentIssue::MissingField
    );
}

#[test]
fn a_document_of_another_schema_is_malformed() {
    let text = std::str::from_utf8(ZETESIS_TWO)
        .unwrap()
        .replace("\"schema\":3", "\"schema\":9");
    assert_eq!(
        document_issue(Reads::ZetesisJson, 0, text.as_bytes()),
        DocumentIssue::MalformedField
    );
}

#[test]
fn a_document_whose_counts_disagree_is_a_contradiction() {
    let text = std::str::from_utf8(CLINGO_TWO)
        .unwrap()
        .replace("\"Number\": 2", "\"Number\": 3");
    assert_eq!(
        document_issue(Reads::ClingoJson, 30, text.as_bytes()),
        DocumentIssue::Contradiction
    );
}

#[test]
fn a_malformed_atom_is_a_value_refusal() {
    let text = std::str::from_utf8(ZETESIS_TWO).unwrap().replacen(
        "\"predicate\":\"a\"",
        "\"predicate\":\"A\"",
        1,
    );
    assert_eq!(
        document_issue(Reads::ZetesisJson, 0, text.as_bytes()),
        DocumentIssue::Value
    );
}
