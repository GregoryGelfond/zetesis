//! Readers: how a process's end, exit status and standard output become a
//! verdict (`docs/0.10.0/bench.md`, sections 4 and 5).
//!
//! [`verdict`] applies section 5's order. A process that did not end on its
//! own with an exit status is stopped: the bench's deadline, the capture
//! allowance, cancellation, a signal or a capture failure. Otherwise the
//! system's reader takes the exit status and the document together:
//!
//! - `zetesis-json`: exit 0 must carry a complete document, read by
//!   [`native_json::parse`]. Exit 3 is a stopped run, whose document
//!   [`native_json::stopped`] checks and reads for the stop that ended the
//!   run: the publication's when publication stopped, since checked answers
//!   drain after the search stops, and the search's otherwise. A `deadline`
//!   is the solver's own deadline, a stop and not an unread document; any
//!   other code is an interrupted enumeration; an incoherent document is
//!   unread. Every other exit status is refused.
//!   The route the document reports is not checked: zetesis's JSON does not
//!   yet print its backend and workers, so every family it reads records
//!   [`Route::NotVerified`].
//! - `clingo-json`: the exit status must be clingo's for a complete search,
//!   30 for a satisfiable program and 20 for an unsatisfiable one, and agree
//!   with the document, read by [`answers::clingo_json`]. A clingo deadline
//!   (`--time-limit`) is not told from a signal by its document, so it is an
//!   unread exit status.
//! - `none`: nothing is read; the process is [`Verdict::Unchecked`].
//!
//! A read family is then charged against the batch profile's answer bytes
//! as the corpus runner charges it, by [`display_bytes`], and sealed by
//! [`family_sha256`].

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use zetesis_validation::answers::{
    self, CLINGO_DECIDED_EXITS, Issue, ReportedAnswers, Resource, native_json,
};
use zetesis_validation::process::{Exit, Stop};
use zetesis_validation::selected::{self, Named};

use crate::config::Reads;
use crate::report::{DocumentIssue, Family, Route, StopReason, Unread, Verdict};

/// zetesis's exit status for a complete run.
const ZETESIS_COMPLETE: i32 = 0;

/// zetesis's exit status for a run stopped before it completed.
const ZETESIS_STOPPED: i32 = 3;

/// clingo's exit status for a satisfiable program whose search is exhausted.
const CLINGO_SATISFIABLE: i32 = 30;

/// clingo's exit status for an unsatisfiable program.
const CLINGO_UNSATISFIABLE: i32 = 20;

/// The limits a reader works under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadLimits {
    /// Raw bytes the process could write; bounds every count of the reader.
    pub capture_bytes: usize,
    /// The batch profile's answer bytes.
    pub answer_bytes: u64,
}

/// How a process ended, as the process layer reports it.
#[derive(Clone, Copy, Debug)]
pub struct Ending<'output> {
    /// Why capture ended.
    pub stop: Stop,
    /// The exit, when the process was reaped.
    pub exit: Option<Exit>,
    /// The capture failure's description, when capture failed.
    pub failure: Option<&'output str>,
    /// The captured standard output.
    pub stdout: &'output [u8],
}

/// The verdict on one process of a system that `reads` its output so.
#[must_use]
pub fn verdict(reads: Reads, ending: &Ending<'_>, limits: ReadLimits) -> Verdict {
    let code = match exit_code(ending) {
        Ok(code) => code,
        Err(reason) => return Verdict::Stopped { reason },
    };
    match reads {
        Reads::ZetesisJson => zetesis(code, ending.stdout, limits),
        Reads::ClingoJson => clingo(code, ending.stdout, limits),
        Reads::None => Verdict::Unchecked,
    }
}

/// The exit code of a process that ended on its own, or why it did not.
fn exit_code(ending: &Ending<'_>) -> Result<i32, StopReason> {
    match ending.stop {
        Stop::Deadline => Err(StopReason::BenchDeadline),
        Stop::Cancelled => Err(StopReason::Cancelled),
        Stop::OutputLimit => Err(StopReason::CaptureAllowance),
        Stop::Failure => Err(StopReason::CaptureFailure {
            detail: ending.failure.unwrap_or("capture failed").to_owned(),
        }),
        Stop::Completed => match ending.exit {
            Some(Exit {
                signal: Some(signal),
                ..
            }) => Err(StopReason::Signal { signal }),
            Some(Exit {
                code: Some(code), ..
            }) => Ok(code),
            _ => Err(StopReason::CaptureFailure {
                detail: "the process ended without an exit status".to_owned(),
            }),
        },
    }
}

fn zetesis(code: i32, stdout: &[u8], limits: ReadLimits) -> Verdict {
    match code {
        ZETESIS_COMPLETE => zetesis_family(stdout, limits),
        ZETESIS_STOPPED => zetesis_stop(stdout, limits),
        code => unread(Unread::ExitStatus { code }),
    }
}

fn zetesis_family(stdout: &[u8], limits: ReadLimits) -> Verdict {
    let bounds = native_json::Limits {
        report: answers::Limits::for_bytes(limits.capture_bytes),
        max_atoms: limits.capture_bytes,
        max_value_nodes: limits.capture_bytes,
        ..native_json::Limits::default()
    };
    let spelled = native_json::parse(stdout, bounds).and_then(|answers| {
        answers.reported_displays(usize::try_from(limits.answer_bytes).unwrap_or(usize::MAX))
    });
    match spelled {
        Ok(reported) => family(&reported, limits.answer_bytes, Route::NotVerified),
        Err(answers::Error::Limit {
            resource: Resource::SpellingBytes,
            ..
        }) => Verdict::OverAnswerBytes {
            answer_bytes: limits.answer_bytes,
        },
        Err(error) => unread_document(&error),
    }
}

/// The verdict on a zetesis document of a stopped run.
fn zetesis_stop(stdout: &[u8], limits: ReadLimits) -> Verdict {
    match native_json::stopped(stdout, answers::Limits::for_bytes(limits.capture_bytes)) {
        Ok(native_json::Stopped::Deadline) => Verdict::Stopped {
            reason: StopReason::SolverDeadline,
        },
        Ok(native_json::Stopped::Interrupted { code }) => unread(Unread::Interrupted { code }),
        Err(error) => unread_document(&error),
    }
}

/// The absolute path a zetesis document's statistics name as the
/// executable that solved, by [`selected::named`]'s rule; `None` for every
/// other reader, for output that is not such a document, and for one that
/// names no absolute path. Only the `statistics` field is decoded; the rest
/// of the document is skipped.
pub(crate) fn named_executable(reads: Reads, stdout: &[u8]) -> Option<PathBuf> {
    #[derive(Deserialize)]
    struct Document {
        #[serde(default)]
        statistics: serde_json::Value,
    }
    if reads != Reads::ZetesisJson {
        return None;
    }
    let document: Document = serde_json::from_slice(stdout).ok()?;
    match selected::named(&document.statistics) {
        Named::Path(path) => Some(path),
        Named::NoStatistics | Named::Omitted | Named::Unresolved => None,
    }
}

fn clingo(code: i32, stdout: &[u8], limits: ReadLimits) -> Verdict {
    if !CLINGO_DECIDED_EXITS.contains(&code) {
        return unread(Unread::ExitStatus { code });
    }
    let reported =
        match answers::clingo_json(stdout, answers::Limits::for_bytes(limits.capture_bytes)) {
            Ok(reported) => reported,
            Err(error) => return unread_document(&error),
        };
    let (expected, status) = if reported.satisfiable() {
        (CLINGO_SATISFIABLE, "satisfiable")
    } else {
        (CLINGO_UNSATISFIABLE, "unsatisfiable")
    };
    if code != expected {
        return unread(Unread::ExitContradicts {
            code,
            detail: format!("the document reports a complete {status} search"),
        });
    }
    family(&reported, limits.answer_bytes, Route::NotApplicable)
}

/// A read family, or over the answer bytes when its displays exceed them.
fn family(reported: &ReportedAnswers, answer_bytes: u64, route: Route) -> Verdict {
    if display_bytes(reported).is_none_or(|bytes| bytes > answer_bytes) {
        return Verdict::OverAnswerBytes { answer_bytes };
    }
    Verdict::Read {
        family: Family {
            sha256: family_sha256(reported),
            answer_sets: reported.model_count(),
            distinct_displays: u64::try_from(reported.displays().len()).unwrap_or(u64::MAX),
            route,
        },
    }
}

/// The answer bytes a family's displays are charged, as the corpus runner
/// charges them: for each printed answer set, its display's symbols, one
/// space between symbols and a newline; `None` when the sum overflows.
#[must_use]
pub fn display_bytes(reported: &ReportedAnswers) -> Option<u64> {
    reported
        .displays()
        .iter()
        .try_fold(0u64, |total, (display, occurrences)| {
            let symbols: usize = display.iter().map(String::len).sum();
            let line = symbols.checked_add(display.len().max(1))?;
            let charge = u64::try_from(line).ok()?.checked_mul(*occurrences)?;
            total.checked_add(charge)
        })
}

/// The canonical form of a family: the fields in this order, each display's
/// symbols sorted, the displays sorted, each with its occurrences.
#[derive(Serialize)]
struct Canonical<'family> {
    satisfiable: bool,
    cost: Option<&'family [i64]>,
    displays: &'family [(Vec<String>, u64)],
}

/// SHA-256 of a family's canonical form: the compact JSON
/// `{"satisfiable":S,"cost":C,"displays":[[[SYMBOL,...],OCCURRENCES],...]}`,
/// with each display's symbols sorted and the displays sorted, so that two
/// systems that print one family in different orders give one digest.
///
/// # Panics
/// Never: strings and integers serialize into a hasher without failure.
#[must_use]
pub fn family_sha256(reported: &ReportedAnswers) -> String {
    let mut hasher = Sha256::new();
    let canonical = Canonical {
        satisfiable: reported.satisfiable(),
        cost: reported.cost(),
        displays: reported.displays(),
    };
    serde_json::to_writer(&mut hasher, &canonical)
        .expect("strings and integers serialize into a hasher without failure");
    format!("{:x}", hasher.finalize())
}

const fn unread(reason: Unread) -> Verdict {
    Verdict::Unread { reason }
}

fn unread_document(error: &answers::Error) -> Verdict {
    let issue = match error {
        answers::Error::Invalid { issue, .. } => invalid(*issue),
        answers::Error::Utf8(_) => DocumentIssue::Utf8,
        answers::Error::Json(_) => DocumentIssue::Json,
        answers::Error::Value(_) | answers::Error::Atom(_) | answers::Error::Identifier(_) => {
            DocumentIssue::Value
        }
        answers::Error::Limit { .. } | answers::Error::Allocation => DocumentIssue::Limit,
    };
    unread(Unread::Document {
        issue,
        detail: error.to_string(),
    })
}

/// The class of a document a reader found inconsistent.
const fn invalid(issue: Issue) -> DocumentIssue {
    match issue {
        Issue::MissingField => DocumentIssue::MissingField,
        Issue::MalformedField => DocumentIssue::MalformedField,
        Issue::Incomplete => DocumentIssue::Incomplete,
        Issue::Contradiction => DocumentIssue::Contradiction,
        Issue::CountOverflow => DocumentIssue::CountOverflow,
    }
}
