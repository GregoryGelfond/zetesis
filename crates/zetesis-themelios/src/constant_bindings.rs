//! Constant values supplied from outside a program, as clingo's `-c`.
//!
//! A binding `NAME=VALUE` gives the program constant `NAME` the ground term
//! `VALUE`. It replaces the value of the program's own `#const NAME = ...`
//! statement and defines `NAME` when the program has none. Every other
//! constant keeps its program value, and a program constant that depends on
//! a bound one sees the bound value, because the binding is applied to the
//! program's statements before constants are resolved.

use std::collections::BTreeMap;
use std::fmt;

use themelios_base::source::{Source, SourceId};
use themelios_program::program::{Const, Statement};
use themelios_program::provenance::WithProvenance;
use themelios_program::raise::raise_occurrences;
use themelios_program::symbol::Name;
use themelios_program::term::Term;
use themelios_syntax::dialect::Dialect;
use themelios_syntax::parse::parse;

/// Checked constant bindings, at most one per name.
///
/// Each value is parsed once, as the right-hand side of a clingo `#const`
/// statement, and must be a single ground term. Binding nothing is the
/// default and leaves a program unchanged.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConstantBindings {
    values: BTreeMap<Name, Term>,
}

/// A refused constant definition, naming the definition as written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConstantBindingError {
    /// The definition has no `=` or nothing after it.
    MissingValue {
        /// The definition as written.
        definition: String,
    },
    /// The name is not a constant name (a lowercase identifier).
    InvalidName {
        /// The definition as written.
        definition: String,
    },
    /// The value is not a single ground term.
    InvalidValue {
        /// The definition as written.
        definition: String,
    },
    /// One name is bound more than once.
    Duplicate {
        /// The name bound twice.
        name: String,
    },
}

impl fmt::Display for ConstantBindingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingValue { definition } => write!(
                formatter,
                "constant definition `{definition}` has no value; write NAME=VALUE"
            ),
            Self::InvalidName { definition } => write!(
                formatter,
                "constant definition `{definition}` does not start with a constant name \
                 (a lowercase identifier)"
            ),
            Self::InvalidValue { definition } => write!(
                formatter,
                "constant definition `{definition}` does not have one ground term as its value"
            ),
            Self::Duplicate { name } => {
                write!(formatter, "constant `{name}` is defined more than once")
            }
        }
    }
}

impl std::error::Error for ConstantBindingError {}

impl ConstantBindings {
    /// Check definitions of the form `NAME=VALUE`. Spaces around the name and
    /// the value are ignored. O(total definition bytes).
    ///
    /// # Errors
    /// Refuses the first definition without a value, with a name that is not
    /// a constant name, or with a value that is not one ground term, and a
    /// name defined twice.
    pub fn parse<'a>(
        definitions: impl IntoIterator<Item = &'a str>,
    ) -> Result<Self, ConstantBindingError> {
        let mut values = BTreeMap::new();
        for definition in definitions {
            let (name, value) = binding(definition)?;
            if values.contains_key(&name) {
                return Err(ConstantBindingError::Duplicate {
                    name: name.as_str().to_owned(),
                });
            }
            values.insert(name, value);
        }
        Ok(Self { values })
    }

    /// Whether no constant is bound.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// The program's statements with the bindings applied: each `#const` of
    /// a bound name takes the bound value and keeps its provenance; each
    /// bound name without a `#const` is defined by a constructed statement
    /// after the program's own. O(statements + bindings · log bindings).
    pub(crate) fn bind(
        &self,
        statements: Vec<WithProvenance<Statement>>,
    ) -> Vec<WithProvenance<Statement>> {
        let mut unused = self.values.clone();
        let mut bound: Vec<_> = statements
            .into_iter()
            .map(|carrier| match carrier.get() {
                Statement::Const(constant) => match unused.remove(&constant.name) {
                    Some(value) => {
                        let provenance = carrier.provenance().clone();
                        let Statement::Const(constant) = carrier.into_value() else {
                            unreachable!("matched a constant statement")
                        };
                        WithProvenance::new(
                            Statement::Const(Const { value, ..constant }),
                            provenance,
                        )
                    }
                    None => carrier,
                },
                _ => carrier,
            })
            .collect();
        bound.extend(unused.into_iter().map(|(name, value)| {
            WithProvenance::constructed(Statement::Const(Const {
                name,
                value,
                policy: None,
            }))
        }));
        bound
    }
}

/// One checked definition: its name and its ground value.
fn binding(definition: &str) -> Result<(Name, Term), ConstantBindingError> {
    let owned = || definition.to_owned();
    let Some((name, value)) = definition.split_once('=') else {
        return Err(ConstantBindingError::MissingValue {
            definition: owned(),
        });
    };
    let (name, value) = (name.trim(), value.trim());
    if value.is_empty() {
        return Err(ConstantBindingError::MissingValue {
            definition: owned(),
        });
    }
    let name = Name::new(name).map_err(|_| ConstantBindingError::InvalidName {
        definition: owned(),
    })?;
    let value = value_term(&name, value).ok_or_else(|| ConstantBindingError::InvalidValue {
        definition: owned(),
    })?;
    Ok((name, value))
}

/// The value as the parser reads it on the right of `#const NAME = VALUE.`:
/// present only when that text is exactly one such statement whose value is
/// ground, so a value cannot end the statement early and add another.
fn value_term(name: &Name, value: &str) -> Option<Term> {
    let text = format!("#const {} = {value}.", name.as_str());
    let source = Source::new(SourceId::new(0), text).ok()?;
    let parsed = parse(&source, Dialect::Clingo);
    if !parsed.diagnostics().is_empty() {
        return None;
    }
    let occurrences = raise_occurrences(&parsed);
    if !occurrences.diagnostics().is_empty() {
        return None;
    }
    let program = occurrences.into_raised().into_program();
    let mut statements = program.statements();
    let (Some(Statement::Const(constant)), None) = (
        statements.next().map(WithProvenance::get),
        statements.next(),
    ) else {
        return None;
    };
    (constant.name == *name && constant.policy.is_none() && constant.value.is_ground())
        .then(|| constant.value.clone())
}

#[cfg(test)]
mod tests;
