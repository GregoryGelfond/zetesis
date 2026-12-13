//! A claim judged against the complete family it reads, as elenctic 1.1.0
//! judges it (its explanation's "Semantics", its reference's contract table).
//!
//! The family must be complete: [`ShownFamily`] is built only from a search
//! that covered its selection, so a judgement here is never drawn from a
//! prefix. Shown claims read each display as elenctic does: the set of its
//! classical literals, the named constants and functions `#show` selects,
//! without the numbers, strings and tuples it may also select. elenctic
//! counts distinct such sets and compares a witness with them.

use std::collections::BTreeSet;
use std::fmt;

use zetesis_algebra::Cancellation;
use zetesis_core::Value;
use zetesis_solve::query::{BindingLimits, Literal, Part, QueryError, answer, bindings};
use zetesis_solve::shown_family::ShownFamily;
use zetesis_solve::{AnswerSelection, QueryAnswer};

use crate::contract::{Mode, Range, Reading};

/// Whether a claim holds of its family.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Judgement {
    /// The claim holds.
    Holds,
    /// The claim does not hold: what it states, and what the family shows.
    Fails {
        /// The claim's statement.
        expected: String,
        /// What the family shows instead.
        found: String,
    },
}

/// A claim that cannot be judged: a contract misread, never a verdict.
#[derive(Debug)]
pub enum CheckError {
    /// An `optimal` or `@cost` claim about a program with no objective
    /// (elenctic's preconditions).
    NoObjective,
    /// A clingcon claim, which zetesis does not judge.
    Clingcon,
    /// A query that could not be answered.
    Query(QueryError),
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoObjective => {
                f.write_str("an optimal claim about a program without an objective")
            }
            Self::Clingcon => f.write_str("a claim about clingcon assignments"),
            Self::Query(error) => write!(f, "query not answered: {error}"),
        }
    }
}

impl std::error::Error for CheckError {}

/// Judge `reading` against `family`, the complete family of its range under
/// its scenario. Shown claims read the family's own shown sets
/// ([`ShownFamily::shown_sets`]).
///
/// Work is a lookup in the shown sets for a witness, linear in them for a
/// count or consequences, plus [`answer`] or [`bindings`] for a query.
///
/// A binding query holds its rows to [`BindingLimits::default`] and polls
/// `token`.
///
/// # Errors
/// [`CheckError`] for a clingcon claim, an optimal claim about a family of a
/// program without an objective, or a query that cannot be answered, whether
/// for its shape, its allowance or `token`'s stop.
pub fn judge(
    reading: &Reading,
    family: &ShownFamily,
    token: &Cancellation,
) -> Result<Judgement, CheckError> {
    precondition(reading, family)?;
    judged(reading, family, token)
}

/// A claim whose preconditions hold, judged by its kind.
fn judged(
    reading: &Reading,
    family: &ShownFamily,
    token: &Cancellation,
) -> Result<Judgement, CheckError> {
    match reading {
        Reading::Assigns { .. } => Err(CheckError::Clingcon),
        Reading::Expect { satisfiable } => Ok(expectation(*satisfiable, family)),
        Reading::Count { count, .. } => Ok(compare(
            count.to_string(),
            family.shown_sets().len().to_string(),
        )),
        Reading::Cost(levels) => Ok(cost(levels, family)),
        Reading::Witness { display, .. } => Ok(witness(display, family)),
        Reading::Consequences { mode, display, .. } => Ok(consequences(*mode, display, family)),
        Reading::Query {
            answer: claimed,
            literals,
            ..
        } => Ok(query(*claimed, literals, family)),
        Reading::Bindings {
            answer: claimed,
            parts,
            bindings: stated,
            ..
        } => binding_rows(*claimed, parts, stated, family, token),
    }
}

/// What a claim needs before it can be judged: no clingcon assignment, and
/// an objective for an optimal claim.
fn precondition(reading: &Reading, family: &ShownFamily) -> Result<(), CheckError> {
    if reading.assigns() {
        return Err(CheckError::Clingcon);
    }
    if reading.range() == Range::Optimal && family.selection() == AnswerSelection::All {
        return Err(CheckError::NoObjective);
    }
    Ok(())
}

fn expectation(satisfiable: bool, family: &ShownFamily) -> Judgement {
    let word = |sat: bool| (if sat { "sat" } else { "unsat" }).to_owned();
    compare(word(satisfiable), word(!family.answer_sets().is_empty()))
}

fn cost(levels: &[i64], family: &ShownFamily) -> Judgement {
    match family.cost() {
        Some(cost) => compare(spell(levels), spell(cost)),
        None => fails(spell(levels), "no answer set"),
    }
}

fn witness(display: &BTreeSet<Value>, family: &ShownFamily) -> Judgement {
    if family.shows(display) {
        Judgement::Holds
    } else {
        fails(values(display), "no answer set shows exactly this")
    }
}

fn consequences(mode: Mode, display: &BTreeSet<Value>, family: &ShownFamily) -> Judgement {
    let consequences = match mode {
        Mode::Cautious => family.cautious(),
        Mode::Brave => family.brave(),
    };
    match consequences {
        Some(consequences) if display.is_subset(&consequences) => Judgement::Holds,
        Some(consequences) => compare(values(display), values(&consequences)),
        None => fails(values(display), "no answer set"),
    }
}

fn query(claimed: QueryAnswer, literals: &[Literal], family: &ShownFamily) -> Judgement {
    match answer(family.answer_sets(), literals) {
        Some(found) => compare(word(claimed).to_owned(), word(found).to_owned()),
        None => fails(word(claimed).to_owned(), "no answer set"),
    }
}

fn binding_rows(
    claimed: QueryAnswer,
    parts: &[Part],
    stated: &BTreeSet<Vec<Value>>,
    family: &ShownFamily,
    token: &Cancellation,
) -> Result<Judgement, CheckError> {
    let found = bindings(family.answer_sets(), parts, BindingLimits::default(), token)
        .map_err(CheckError::Query)?;
    Ok(match found {
        Some(found) => {
            let found: BTreeSet<Vec<Value>> = match claimed {
                QueryAnswer::Yes => found.yes(),
                QueryAnswer::No => found.no(),
                QueryAnswer::Unknown => found.unknown(),
            }
            .iter()
            .cloned()
            .collect();
            compare(tuples(stated), tuples(&found))
        }
        None => fails(tuples(stated), "no answer set"),
    })
}

fn compare(expected: String, found: String) -> Judgement {
    if expected == found {
        Judgement::Holds
    } else {
        Judgement::Fails { expected, found }
    }
}

fn fails(expected: String, found: &str) -> Judgement {
    Judgement::Fails {
        expected,
        found: found.to_owned(),
    }
}

fn spell(levels: &[i64]) -> String {
    let levels: Vec<String> = levels.iter().map(ToString::to_string).collect();
    format!("{{ {} }}", levels.join(" "))
}

fn values(set: &BTreeSet<Value>) -> String {
    let set: Vec<String> = set.iter().map(ToString::to_string).collect();
    format!("{{ {} }}", set.join(", "))
}

fn tuples(set: &BTreeSet<Vec<Value>>) -> String {
    let set: Vec<String> = set
        .iter()
        .map(|tuple| match tuple.as_slice() {
            [one] => one.to_string(),
            many => {
                let many: Vec<String> = many.iter().map(ToString::to_string).collect();
                format!("({})", many.join(","))
            }
        })
        .collect();
    format!("{{ {} }}", set.join(", "))
}

const fn word(answer: QueryAnswer) -> &'static str {
    match answer {
        QueryAnswer::Yes => "yes",
        QueryAnswer::No => "no",
        QueryAnswer::Unknown => "unknown",
    }
}
