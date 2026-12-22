//! The families of interpretations that the solver's searches seek, as sealed
//! kinds.
//!
//! These markers distinguish answer-set search from the search for a
//! counterexample of a candidate. A concrete theory, restriction family and
//! candidate remain in their semantic owners; a marker does not authenticate
//! those runtime identities.

mod sealed {
    pub trait Sealed {}
}

/// A family of interpretations given by a property, by its name of record in
/// ruling 0020: a built-in kind, not a membership extension point.
pub trait Family: sealed::Sealed {}

/// The answer sets of the original theory that meet the active restrictions,
/// by the name of record of ruling 0020.
#[derive(Clone, Copy, Debug)]
pub enum AnswerSets {}

/// The counterexamples of a candidate, by the name of record of ruling 0020:
/// the models of its reduct strictly inside it.
#[derive(Clone, Copy, Debug)]
pub enum Counterexamples {}

impl sealed::Sealed for AnswerSets {}
impl sealed::Sealed for Counterexamples {}
impl Family for AnswerSets {}
impl Family for Counterexamples {}
