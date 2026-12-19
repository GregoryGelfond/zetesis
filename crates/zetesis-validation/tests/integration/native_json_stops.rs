//! A native document's stop: a complete document reports none, and the
//! document of a stopped run is read through its checked outcome.

use serde_json::{Value as Json, json};
use zetesis_validation::answers::{Error, Issue, Limits, native_json};

/// A coherent document of a run whose search its deadline stopped, as
/// zetesis writes it: no answer set published, none verified.
fn stopped_document() -> Json {
    json!({"schema": 3, "format": "zetesis", "models": [], "outcome": {
        "status": "incomplete", "completion": "interrupted", "coverage": "partial",
        "published_models": 0, "verified_models": 0, "checked": 0, "projection": null,
        "interruption": {"kind": "countermodel", "code": "deadline", "detail": "d"},
        "publication_stop": null, "optimization": null, "error": null
    }, "statistics": null})
}

/// `document` with its outcome's `key` set to `value`.
fn outcome_with(mut document: Json, key: &str, value: Json) -> Json {
    document["outcome"][key] = value;
    document
}

/// `document` without its outcome's `key`.
fn outcome_without(mut document: Json, key: &str) -> Json {
    document["outcome"].as_object_mut().unwrap().remove(key);
    document
}

/// `document` with its top-level `key` set to `value`.
fn document_with(mut document: Json, key: &str, value: Json) -> Json {
    document[key] = value;
    document
}

/// `document` without its top-level `key`.
fn document_without(mut document: Json, key: &str) -> Json {
    document.as_object_mut().unwrap().remove(key);
    document
}

fn interruption(code: &str) -> Json {
    json!({"kind": "constraint", "code": code, "detail": "d"})
}

fn publication_stop(code: &str) -> Json {
    json!({"phase": "encoding", "code": code})
}

fn stopped(document: &Json) -> Result<native_json::Stopped, Error> {
    native_json::stopped(&serde_json::to_vec(document).unwrap(), Limits::default())
}

#[test]
fn a_complete_document_with_a_publication_stop_is_refused() {
    let document = json!({"schema": 3, "format": "zetesis", "models": [], "outcome": {
        "status": "unsatisfiable", "completion": "exhausted", "coverage": "exhausted",
        "published_models": 0, "verified_models": 0, "checked": 0,
        "interruption": null, "publication_stop": publication_stop("deadline"),
        "optimization": null, "error": null
    }, "statistics": null});
    let bytes = serde_json::to_vec(&document).unwrap();
    assert!(matches!(
        native_json::parse(&bytes, native_json::Limits::default()),
        Err(Error::Invalid {
            issue: Issue::Incomplete,
            ..
        })
    ));
}

/// A document whose search stopped for `search` while publication had
/// checked answers to drain, and whose publication then stopped for
/// `publication`.
fn drained(search: &str, publication: &str) -> Json {
    let document = outcome_with(stopped_document(), "interruption", interruption(search));
    let document = outcome_with(document, "publication_stop", publication_stop(publication));
    let document = outcome_with(document, "completion", Json::Null);
    outcome_with(document, "coverage", json!("unavailable"))
}

/// A document whose search ran to exhaustion and whose publication was
/// then cancelled.
fn published_all() -> Json {
    let document = outcome_with(stopped_document(), "interruption", Json::Null);
    let stop = json!({"phase": "observation", "code": "cancelled"});
    let document = outcome_with(document, "publication_stop", stop);
    let document = outcome_with(document, "completion", json!("exhausted"));
    outcome_with(document, "coverage", json!("exhausted"))
}

/// `document` reporting an optimization, its optimum proved when `optimal`.
fn optimizing(document: Json, optimal: bool) -> Json {
    outcome_with(document, "optimization", json!({"optimal": optimal}))
}

// The stop that ended a run is the publication's when publication stopped,
// since publication drains checked answers after the search stops. A
// strict search can prove the optimum before the tie pass that follows it
// is stopped.
#[test]
fn the_stop_that_ended_a_run_is_as_tabled() {
    let deadline = || native_json::Stopped::Deadline;
    let interrupted = |code: &str| native_json::Stopped::Interrupted { code: code.into() };
    let prepared = json!({"kind": "prepared_objective", "code": "deadline", "detail": "d"});
    let rows = [
        ("search deadline", stopped_document(), deadline()),
        (
            "search work limit",
            outcome_with(
                stopped_document(),
                "interruption",
                interruption("work_limit"),
            ),
            interrupted("work_limit"),
        ),
        (
            "publication deadline after a work limit",
            drained("work_limit", "deadline"),
            deadline(),
        ),
        (
            "publication cancelled after a deadline",
            drained("deadline", "cancelled"),
            interrupted("cancelled"),
        ),
        (
            "publication cancelled after an exhausted search",
            published_all(),
            interrupted("cancelled"),
        ),
        (
            "a tie pass's deadline after a proved optimum",
            optimizing(stopped_document(), true),
            deadline(),
        ),
        (
            "a search deadline before an optimum is proved",
            optimizing(stopped_document(), false),
            deadline(),
        ),
        (
            "publication cancelled after a tie pass with a proved optimum stopped",
            optimizing(drained("deadline", "cancelled"), true),
            interrupted("cancelled"),
        ),
        (
            "publication cancelled after an exhausted search proved its optimum",
            optimizing(published_all(), true),
            interrupted("cancelled"),
        ),
        (
            "a prepared objective's deadline",
            stopped_with("interruption", prepared),
            deadline(),
        ),
    ];
    for (row, document, expected) in rows {
        assert_eq!(stopped(&document).unwrap(), expected, "{row}");
    }
}

// Schema 4 changes only the statistics, so its stop is read as schema 3's.
#[test]
fn a_stopped_document_of_schema_four_is_read() {
    let document = document_with(stopped_document(), "schema", json!(4));
    assert_eq!(stopped(&document).unwrap(), native_json::Stopped::Deadline);
}

/// A row of the refusal table: what is wrong, the document, its issue.
type Refusal = (&'static str, Json, Issue);

/// The stopped document with its outcome's `key` set to `value`.
fn stopped_with(key: &str, value: Json) -> Json {
    outcome_with(stopped_document(), key, value)
}

/// The stopped document without its outcome's `key`.
fn stopped_without(key: &str) -> Json {
    outcome_without(stopped_document(), key)
}

/// `document` with neither a verified nor a checked count.
fn uncounted(document: Json) -> Json {
    let document = outcome_with(document, "verified_models", Json::Null);
    outcome_with(document, "checked", Json::Null)
}

fn envelope_refusals() -> Vec<Refusal> {
    use Issue::{Contradiction, MalformedField, MissingField};
    let schema = document_with(stopped_document(), "schema", json!(9));
    let no_statistics = document_without(stopped_document(), "statistics");
    let statistics = document_with(stopped_document(), "statistics", json!(7));
    vec![
        ("another schema", schema, MalformedField),
        (
            "a complete status",
            stopped_with("status", json!("satisfiable")),
            Contradiction,
        ),
        (
            "a failed status",
            stopped_with("status", json!("failed")),
            Contradiction,
        ),
        (
            "an unknown status",
            stopped_with("status", json!("done")),
            MalformedField,
        ),
        ("no error field", stopped_without("error"), MissingField),
        (
            "an error",
            stopped_with("error", json!({"kind": "io"})),
            Contradiction,
        ),
        ("no statistics field", no_statistics, MissingField),
        ("statistics of another shape", statistics, MalformedField),
    ]
}

fn stop_refusals() -> Vec<Refusal> {
    use Issue::{Contradiction, MalformedField, MissingField};
    let phase = json!({"phase": "p", "code": "deadline"});
    let code = publication_stop("work_limit");
    let kind = json!({"kind": "nap", "code": "c", "detail": "d"});
    let no_detail = json!({"kind": "oracle", "code": "c"});
    // Neither the search nor the publication reports a stop, and nothing
    // says the search completed.
    let unstopped = outcome_with(
        outcome_with(
            stopped_with("interruption", Json::Null),
            "completion",
            Json::Null,
        ),
        "coverage",
        json!("unavailable"),
    );
    // A search interruption agrees only with an interrupted completion,
    // or with a null one that a publication stop left undrained.
    let requested = outcome_with(
        stopped_with("completion", json!("requested_models")),
        "coverage",
        json!("partial"),
    );
    let published_unexplained = outcome_with(
        stopped_with("interruption", Json::Null),
        "publication_stop",
        publication_stop("deadline"),
    );
    vec![
        (
            "a publication stop of an unknown phase",
            stopped_with("publication_stop", phase),
            MalformedField,
        ),
        (
            "a publication stop of an unknown code",
            stopped_with("publication_stop", code),
            MalformedField,
        ),
        (
            "no completion field",
            stopped_without("completion"),
            MissingField,
        ),
        (
            "an unknown completion",
            stopped_with("completion", json!("half")),
            MalformedField,
        ),
        (
            "a coverage of another completion",
            stopped_with("coverage", json!("exhausted")),
            Contradiction,
        ),
        (
            "no interruption field",
            stopped_without("interruption"),
            MissingField,
        ),
        (
            "an interruption of an unknown kind",
            stopped_with("interruption", kind),
            MalformedField,
        ),
        (
            "an interruption without a code",
            stopped_with("interruption", interruption("")),
            MalformedField,
        ),
        (
            "an interruption without a detail",
            stopped_with("interruption", no_detail),
            MalformedField,
        ),
        (
            "an interrupted completion without its interruption",
            stopped_with("interruption", Json::Null),
            Contradiction,
        ),
        ("no stop at all", unstopped, Contradiction),
        (
            "an interruption under a completion of requested models",
            requested,
            Contradiction,
        ),
        (
            "an interrupted completion without its interruption under a publication stop",
            published_unexplained,
            Contradiction,
        ),
    ]
}

fn count_refusals() -> Vec<Refusal> {
    use Issue::{Contradiction, MalformedField, MissingField};
    let records = document_with(stopped_document(), "models", json!({}));
    let undrained = uncounted(drained("work_limit", "deadline"));
    // A search that stopped at its requested models was neither exhausted
    // nor interrupted, so it proved no optimum.
    let requested = outcome_with(
        outcome_with(
            stopped_with("interruption", Json::Null),
            "completion",
            json!("requested_models"),
        ),
        "publication_stop",
        publication_stop("deadline"),
    );
    vec![
        ("records not an array", records, MalformedField),
        (
            "no publication count",
            stopped_without("published_models"),
            MalformedField,
        ),
        (
            "a publication count over the records",
            stopped_with("published_models", json!(1)),
            Contradiction,
        ),
        (
            "no verified count field",
            stopped_without("verified_models"),
            MissingField,
        ),
        (
            "a malformed checked count",
            stopped_with("checked", json!("0")),
            MalformedField,
        ),
        (
            "more verified than checked",
            stopped_with("verified_models", json!(1)),
            Contradiction,
        ),
        (
            "no progress counts",
            uncounted(stopped_document()),
            Contradiction,
        ),
        (
            "publication stopped without a verified count",
            undrained,
            Contradiction,
        ),
        (
            "no optimization field",
            stopped_without("optimization"),
            MissingField,
        ),
        (
            "an exhausted search's unproved optimum",
            optimizing(published_all(), false),
            Contradiction,
        ),
        (
            "a proved optimum of a search stopped at its requested models",
            optimizing(requested, true),
            Contradiction,
        ),
    ]
}

#[test]
fn each_incoherent_stop_is_refused_with_its_issue() {
    let issue = |document: &Json| match stopped(document) {
        Err(Error::Invalid { issue, .. }) => Some(issue),
        _ => None,
    };
    let rows = envelope_refusals()
        .into_iter()
        .chain(stop_refusals())
        .chain(count_refusals());
    for (row, document, expected) in rows {
        assert_eq!(issue(&document), Some(expected), "{row}");
    }
}

#[test]
fn a_stopped_document_that_is_not_json_is_refused_as_such() {
    assert!(matches!(
        native_json::stopped(b"stopped", Limits::default()),
        Err(Error::Json(_))
    ));
}

#[test]
fn a_stopped_document_over_the_input_bytes_is_refused() {
    let bytes = serde_json::to_vec(&stopped_document()).unwrap();
    assert!(matches!(
        native_json::stopped(&bytes, Limits::for_bytes(16)),
        Err(Error::Limit { .. })
    ));
}
