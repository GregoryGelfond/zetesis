//! The outcome of a native document whose run stopped, checked for coherence.
//!
//! Only the outcome and its counts are checked. The records a stopped run
//! published are not a complete answer family and are not decoded.

use serde_json::Value as Json;

use super::{Stopped, values};
use crate::answers::{Error, Issue, invalid};

/// The phases in which a cooperative publication stop occurs.
const PUBLICATION_PHASES: [&str; 3] = ["observation", "encoding", "record_preparation"];

/// The codes of a cooperative publication stop.
const PUBLICATION_CODES: [&str; 2] = ["cancelled", "deadline"];

/// The stages of the search an interruption names, as zetesis spells them.
const INTERRUPTION_KINDS: [&str; 9] = [
    "preparation",
    "oracle",
    "countermodel",
    "constraint",
    "answer_reconstruction",
    "model_construction",
    "objective",
    "prepared_objective",
    "incumbent",
];

pub(super) fn stopped(text: &str) -> Result<Stopped, Error> {
    let document: Json = serde_json::from_str(text).map_err(Error::Json)?;
    Ok(match ending_stop(&document)? {
        "deadline" => Stopped::Deadline,
        code => Stopped::Interrupted { code: code.into() },
    })
}

/// The code of the stop that ended the run `document` reports, when the
/// document is a coherent record of a stopped run.
fn ending_stop(document: &Json) -> Result<&str, Error> {
    let outcome = super::native_outcome(document)?;
    status(outcome)?;
    let publication = publication_stop(outcome)?;
    let completion = completion(outcome)?;
    let search = interruption(outcome, completion, publication.is_some())?;
    counts(document)?;
    optimization(outcome, completion, search.is_some())?;
    statistics(document)?;
    // Publication drains checked answers after the search stops, so a
    // publication stop is the one that ended the run.
    publication.or(search).ok_or_else(|| {
        invalid(
            Issue::Contradiction,
            "incomplete native outcome reports no stop",
        )
    })
}

/// A stopped run's status is `incomplete` and it reports no error.
fn status(outcome: &Json) -> Result<(), Error> {
    match outcome["status"].as_str() {
        Some("incomplete") => {}
        Some("satisfiable" | "unsatisfiable" | "failed") => {
            return Err(invalid(
                Issue::Contradiction,
                "native status of a stopped run is not incomplete",
            ));
        }
        _ => {
            return Err(invalid(
                Issue::MalformedField,
                "unknown native outcome status",
            ));
        }
    }
    let error = outcome
        .get("error")
        .ok_or_else(|| invalid(Issue::MissingField, "native error field"))?;
    if error.is_null() {
        Ok(())
    } else {
        Err(invalid(
            Issue::Contradiction,
            "incomplete native outcome reports an error",
        ))
    }
}

/// The code of the publication stop, if publication stopped.
fn publication_stop(outcome: &Json) -> Result<Option<&str>, Error> {
    let stop = &outcome["publication_stop"];
    if stop.is_null() {
        return Ok(None);
    }
    let phase = stop["phase"].as_str();
    let code = stop["code"].as_str();
    match (phase, code) {
        (Some(phase), Some(code))
            if PUBLICATION_PHASES.contains(&phase) && PUBLICATION_CODES.contains(&code) =>
        {
            Ok(Some(code))
        }
        _ => Err(invalid(
            Issue::MalformedField,
            "malformed native publication stop",
        )),
    }
}

/// The completion, which agrees with the coverage it implies; null while a
/// stopped publication leaves checked answers undrained.
fn completion(outcome: &Json) -> Result<&Json, Error> {
    let completion = outcome
        .get("completion")
        .ok_or_else(|| invalid(Issue::MissingField, "native completion field"))?;
    let coverage = match completion.as_str() {
        Some("exhausted") => "exhausted",
        Some("requested_models" | "interrupted") => "partial",
        None if completion.is_null() => "unavailable",
        _ => {
            return Err(invalid(Issue::MalformedField, "unknown native completion"));
        }
    };
    if outcome["coverage"] == coverage {
        Ok(completion)
    } else {
        Err(invalid(
            Issue::Contradiction,
            "native completion contradicts coverage",
        ))
    }
}

/// The code of the search's interruption, if the search was interrupted.
/// An interrupted search has interrupted completion, unless a publication
/// stop left its checked answers undrained, when the completion is null.
fn interruption<'a>(
    outcome: &'a Json,
    completion: &Json,
    publication_stopped: bool,
) -> Result<Option<&'a str>, Error> {
    let interruption = outcome
        .get("interruption")
        .ok_or_else(|| invalid(Issue::MissingField, "native interruption field"))?;
    let code = if interruption.is_null() {
        None
    } else {
        Some(search_stop(interruption)?)
    };
    let undrained = publication_stopped && completion.is_null() && code.is_some();
    if !undrained && code.is_some() != (completion == "interrupted") {
        return Err(invalid(
            Issue::Contradiction,
            "native completion contradicts interruption",
        ));
    }
    Ok(code)
}

/// The code of a well-formed interruption.
fn search_stop(interruption: &Json) -> Result<&str, Error> {
    let kind = interruption["kind"].as_str();
    let code = interruption["code"].as_str();
    match (kind, code, interruption["detail"].as_str()) {
        (Some(kind), Some(code), Some(_))
            if INTERRUPTION_KINDS.contains(&kind) && !code.is_empty() =>
        {
            Ok(code)
        }
        _ => Err(invalid(
            Issue::MalformedField,
            "malformed native interruption",
        )),
    }
}

/// The published records number as the document counts them, and the
/// counts grow from published to verified to checked answers.
fn counts(document: &Json) -> Result<(), Error> {
    let outcome = &document["outcome"];
    let records = values::array(&document["models"], "native model records")?;
    let published = values::unsigned(&outcome["published_models"], "native published models")?;
    if usize::try_from(published).ok() != Some(records.len()) {
        return Err(invalid(
            Issue::Contradiction,
            "native publication count contradicts records",
        ));
    }
    let verified = progress(outcome, "verified_models")?;
    let checked = progress(outcome, "checked")?;
    match (verified, checked) {
        (Some(verified), Some(checked)) if published <= verified && verified <= checked => Ok(()),
        _ => Err(invalid(
            Issue::Contradiction,
            "native progress counts of a stopped run disagree",
        )),
    }
}

/// A progress count, null when the run did not count it.
fn progress(outcome: &Json, field: &'static str) -> Result<Option<u64>, Error> {
    let count = outcome
        .get(field)
        .ok_or_else(|| invalid(Issue::MissingField, field))?;
    if count.is_null() {
        Ok(None)
    } else {
        values::unsigned(count, field).map(Some)
    }
}

/// An exhausted search proved its optimum. An interrupted one may have: a
/// strict search can prove it before the tie pass that follows is stopped.
/// Any other search proved none.
fn optimization(outcome: &Json, completion: &Json, interrupted: bool) -> Result<(), Error> {
    let optimization = outcome
        .get("optimization")
        .ok_or_else(|| invalid(Issue::MissingField, "native optimization field"))?;
    if optimization.is_null() {
        return Ok(());
    }
    let exhausted = completion == "exhausted";
    match optimization["optimal"].as_bool() {
        Some(true) if exhausted || interrupted => Ok(()),
        Some(false) if !exhausted => Ok(()),
        _ => Err(invalid(
            Issue::Contradiction,
            "native optimization contradicts completion",
        )),
    }
}

/// The statistics are null or an object.
fn statistics(document: &Json) -> Result<(), Error> {
    let statistics = document
        .get("statistics")
        .ok_or_else(|| invalid(Issue::MissingField, "native statistics field"))?;
    if statistics.is_null() || statistics.is_object() {
        Ok(())
    } else {
        Err(invalid(
            Issue::MalformedField,
            "malformed native statistics",
        ))
    }
}
