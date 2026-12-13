//! A complete family of answer sets with each member's display, as a checker
//! of contracts reads it: full interpretations for questions about atoms, and
//! displays as multisets of shown values for claims about what clingo prints.
//!
//! Collection is a fold over one session. Completion is the session's own
//! evidence: the family is complete exactly when the outcome counts as many
//! answer sets of the selection as were collected
//! ([`SemanticOutcome::complete_answer_count`]), so an unretained tie, an
//! interruption or a requested-count stop is never a complete family.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use zetesis_algebra::Cancellation;
use zetesis_core::retention::{ModelRetention, RetentionError};
use zetesis_core::{Model, Value, ValueLimits};
use zetesis_themelios::SourceMetadata;
use zetesis_themelios::observation;

use crate::{AnswerSelection, PreparedInput, SemanticOutcome, Session, SolveConfig, SolveFailure};

/// Bounds of one collection, beside the session's own allowances.
#[derive(Clone, Copy, Debug)]
pub struct ShownLimits {
    /// Bytes charged to the displays of every answer set the search yields:
    /// each display's clingo text, its values separated by single spaces and
    /// ended by a newline. Exceeding it stops the collection.
    pub display_bytes: u64,
    /// Bytes of the retained full interpretations, as a
    /// [`ModelRetention`] ledger measures them: each distinct atom catalog
    /// once, hidden and unselected atoms included, and each selection. The
    /// ceiling is on the ledger's whole payload, so a ledger shared by
    /// several collections bounds them together.
    pub retained_bytes: usize,
    /// Bounds of evaluating each answer set's `#show` view.
    pub observations: observation::Limits,
    /// Bounds of each shown value.
    pub values: ValueLimits,
}

impl Default for ShownLimits {
    fn default() -> Self {
        Self {
            display_bytes: 64 * 1024 * 1024,
            retained_bytes: 64 * 1024 * 1024,
            observations: observation::Limits::default(),
            values: ValueLimits::default(),
        }
    }
}

/// Why no complete family was returned. Each carries no partial family.
#[derive(Debug)]
pub enum ShownError {
    /// The session could not be set up or failed while solving.
    Solve(Box<SolveFailure>),
    /// The search stopped without covering the selection; the outcome says
    /// why, when it knows.
    Incomplete(Box<SemanticOutcome>),
    /// The yielded displays exceeded [`ShownLimits::display_bytes`].
    DisplayBytes,
    /// The retained interpretations could not be charged: they exceeded
    /// [`ShownLimits::retained_bytes`], or the charge overflowed or could
    /// not be stored.
    Retained(RetentionError),
    /// An answer set's `#show` view could not be evaluated.
    View(observation::Error),
    /// A shown value could not be built within [`ShownLimits::values`].
    Value(zetesis_core::catalog::Error),
}

impl fmt::Display for ShownError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Solve(error) => error.fmt(f),
            Self::Incomplete(outcome) => match outcome.interruption() {
                Some(reason) => write!(f, "search not complete: {reason}"),
                None => f.write_str("search not complete"),
            },
            Self::DisplayBytes => f.write_str("display byte budget exceeded"),
            Self::Retained(error) => write!(f, "retained interpretations: {error}"),
            Self::View(error) => write!(f, "display not evaluated: {error}"),
            Self::Value(error) => write!(f, "shown value not built: {error:?}"),
        }
    }
}

impl std::error::Error for ShownError {}

/// The complete family of one selection, with each member's display.
#[derive(Debug)]
pub struct ShownFamily {
    selection: AnswerSelection,
    answer_sets: Vec<Model>,
    displays: BTreeMap<Vec<Value>, u64>,
    shown_sets: BTreeSet<BTreeSet<Value>>,
    cost: Option<Vec<i64>>,
    display_bytes: u64,
}

impl ShownFamily {
    /// Enumerate the selection of `input`'s answer sets and keep the complete
    /// family, each member's display evaluated once under `metadata`'s `#show`
    /// policy. Optimal selection without an objective is the session's: all
    /// answer sets.
    ///
    /// Work is the search plus one view evaluation per yielded answer set.
    /// Retained space is the family's interpretations, charged to
    /// `retention`, and its displays, both within `limits`. Pass one ledger
    /// to the collections whose families are held together, so that each
    /// catalog is charged once and their sum is bounded. On an error the
    /// ledger keeps the charges of the answer sets already admitted.
    ///
    /// # Errors
    /// [`ShownError`]: a solve failure, an incomplete search, an exceeded
    /// budget, or a display that cannot be evaluated.
    pub fn collect(
        input: PreparedInput<'_>,
        metadata: &SourceMetadata,
        selection: AnswerSelection,
        config: SolveConfig,
        limits: ShownLimits,
        retention: &mut ModelRetention,
        cancellation: &Cancellation,
    ) -> Result<Self, ShownError> {
        let mut session = Session::builder(input, config, cancellation.clone())
            .selection(selection)
            .start()
            .map_err(|error| ShownError::Solve(Box::new(error)))?;
        let mut collected = Collection::default();
        for answer in &mut session {
            let answer = answer.map_err(|error| ShownError::Solve(Box::new(error)))?;
            collected.admit(answer, metadata, limits, retention, cancellation)?;
        }
        let outcome = session.stop();
        let complete = outcome
            .complete_answer_count()
            .is_some_and(|count| u64::try_from(collected.answer_sets.len()) == Ok(count));
        let Some(selection) = outcome.selection().filter(|_| complete) else {
            return Err(ShownError::Incomplete(Box::new(outcome)));
        };
        let cost = match selection {
            AnswerSelection::Optimal => outcome
                .incumbent()
                .map(|best| best.score.costs().iter().map(|&(_, cost)| cost).collect()),
            AnswerSelection::All => None,
        };
        let shown_sets = collected
            .displays
            .keys()
            .map(|display| {
                display
                    .iter()
                    .filter(|value| literal(value))
                    .cloned()
                    .collect()
            })
            .collect();
        Ok(Self {
            selection,
            answer_sets: collected.answer_sets,
            displays: collected.displays,
            shown_sets,
            cost,
            display_bytes: collected.display_bytes,
        })
    }

    /// The selection the family covers: [`AnswerSelection::All`] when optimal
    /// selection was asked of a program without an objective.
    #[must_use]
    pub const fn selection(&self) -> AnswerSelection {
        self.selection
    }

    /// Every member's full interpretation, hidden atoms included.
    #[must_use]
    pub fn answer_sets(&self) -> &[Model] {
        &self.answer_sets
    }

    /// Each distinct display, its values sorted with repetitions kept, and the
    /// number of answer sets that show it.
    #[must_use]
    pub const fn displays(&self) -> &BTreeMap<Vec<Value>, u64> {
        &self.displays
    }

    /// Each display's classical literals, as a set: the shown sets a contract
    /// reads (elenctic's), which drop shown numbers, strings and tuples and
    /// forget repetition. Built once, from this family's own displays.
    #[must_use]
    pub const fn shown_sets(&self) -> &BTreeSet<BTreeSet<Value>> {
        &self.shown_sets
    }

    /// Whether some answer set shows exactly `set`. Logarithmic in the
    /// shown sets.
    #[must_use]
    pub fn shows(&self, set: &BTreeSet<Value>) -> bool {
        self.shown_sets.contains(set)
    }

    /// The literals every answer set shows; `None` without an answer set.
    /// Linear in the shown sets' literals.
    #[must_use]
    pub fn cautious(&self) -> Option<BTreeSet<Value>> {
        self.shown_sets
            .iter()
            .cloned()
            .reduce(|every, set| every.intersection(&set).cloned().collect())
    }

    /// The literals some answer set shows; `None` without an answer set.
    /// Linear in the shown sets' literals.
    #[must_use]
    pub fn brave(&self) -> Option<BTreeSet<Value>> {
        (!self.shown_sets.is_empty()).then(|| self.shown_sets.iter().flatten().cloned().collect())
    }

    /// The display bytes charged to the answer sets the search yielded.
    #[must_use]
    pub const fn display_bytes(&self) -> u64 {
        self.display_bytes
    }

    /// The optimum's cost at descending priorities, for an optimal family of a
    /// program with an objective; `None` otherwise.
    #[must_use]
    pub fn cost(&self) -> Option<&[i64]> {
        self.cost.as_deref()
    }
}

#[derive(Default)]
struct Collection {
    answer_sets: Vec<Model>,
    displays: BTreeMap<Vec<Value>, u64>,
    display_bytes: u64,
}

impl Collection {
    /// Charge one yielded answer set to `retention`, record its display
    /// and retain its interpretation. Every fallible step precedes the
    /// ledger's commit, so a refused answer set is not charged.
    fn admit(
        &mut self,
        answer: crate::AnswerSet,
        metadata: &SourceMetadata,
        limits: ShownLimits,
        retention: &mut ModelRetention,
        cancellation: &Cancellation,
    ) -> Result<(), ShownError> {
        let model = answer.interpretation();
        let admission = retention
            .admit(model, 0, limits.retained_bytes)
            .map_err(ShownError::Retained)?;
        let view = metadata
            .observations()
            .view(
                model,
                metadata.output(),
                answer.score(),
                limits.observations,
                cancellation,
            )
            .map_err(ShownError::View)?;
        let mut display = view
            .shown_values(limits.values)
            .map_err(ShownError::Value)?;
        self.display_bytes = self
            .display_bytes
            .checked_add(text_bytes(&display))
            .filter(|&bytes| bytes <= limits.display_bytes)
            .ok_or(ShownError::DisplayBytes)?;
        display.sort_unstable();
        self.answer_sets
            .try_reserve(1)
            .map_err(|_| ShownError::Retained(RetentionError::Allocation))?;
        admission.commit();
        *self.displays.entry(display).or_default() += 1;
        self.answer_sets.push(answer.into_interpretation());
        Ok(())
    }
}

/// The bytes of a display's line: each value's text, one space between
/// values, and the newline.
fn text_bytes(display: &[Value]) -> u64 {
    let text: usize = display.iter().map(|value| value.to_string().len()).sum();
    (text + display.len().max(1)) as u64
}

/// Whether `value` is a classical literal: a named constant or function, of
/// either sign (elenctic's `Literal.of`).
fn literal(value: &Value) -> bool {
    matches!(
        value.preorder().first(),
        Some(zetesis_core::ValueNode::Symbol(_) | zetesis_core::ValueNode::Function { .. })
    )
}
