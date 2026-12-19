//! The value of a closed term, for readers of terms outside a program, such
//! as contract claims.

use std::fmt;

use themelios_program::symbol::{Sign, Symbol};
use themelios_program::term::{EvalError, Term, TermParts, UnaryOp, evaluate};
use zetesis_core::{Value, ValueError};

/// Why a term has no closed value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClosedTermError {
    /// The term has a variable, an external call, a pool or an interval, or
    /// its arithmetic is undefined or overflows.
    Evaluation(EvalError),
    /// The value exceeds the default value limits.
    Value(ValueError),
}
impl fmt::Display for ClosedTermError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Evaluation(error) => write!(f, "term has no closed value: {error:?}"),
            Self::Value(error) => write!(f, "closed value exceeds its limits: {error:?}"),
        }
    }
}
impl std::error::Error for ClosedTermError {}

/// The value a closed term denotes: arithmetic is folded by the pinned
/// evaluator ([`Term::evaluate`]), and `-` before a function or constant
/// gives it the opposite sign, at any depth. Constants of the program are
/// not substituted: the term is read alone.
///
/// Admission gives a closed term the same value but for one remainder: that
/// of `i32::MIN` by -1 is 0 in a program and has no value here. A contract
/// claim keeps this reading, which is that of elenctic 1.1.0, the contract
/// oracle.
///
/// Work is linear in the term's nodes for each enclosing `-`, since the
/// operand of each is evaluated where it stands; space is linear.
///
/// # Errors
/// [`ClosedTermError::Evaluation`] for a variable, an external call, a pool,
/// an interval, or undefined or overflowing arithmetic, the remainder of
/// `i32::MIN` by -1 included; [`ClosedTermError::Value`] for a value beyond
/// the default limits.
pub fn closed_value(term: &Term) -> Result<Value, ClosedTermError> {
    let signed = term.clone().fold(|parts| match parts {
        TermParts::UnaryOperation {
            operator: UnaryOp::Negate,
            argument,
        } => {
            // The argument is evaluated first: `-f(1+1)` negates `f(2)`. One
            // that does not evaluate is left for `evaluate` below to refuse.
            match evaluate(&argument) {
                Ok(Symbol::Function {
                    ref name,
                    ref arguments,
                    sign,
                }) => Term::Symbolic(Symbol::Function {
                    name: name.clone(),
                    arguments: arguments.clone(),
                    sign: match sign {
                        Sign::Positive => Sign::Negative,
                        Sign::Negative => Sign::Positive,
                    },
                }),
                _ => Term::UnaryOperation {
                    operator: UnaryOp::Negate,
                    argument: Box::new(argument),
                },
            }
        }
        other => Term::from(other),
    });
    let symbol = evaluate(&signed).map_err(ClosedTermError::Evaluation)?;
    crate::structural_value::from_symbol(&symbol).map_err(ClosedTermError::Value)
}
