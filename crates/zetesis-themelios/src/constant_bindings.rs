//! Constant values supplied from outside a program, as clingo's `-c`.
//!
//! A binding `NAME=VALUE` gives the program constant `NAME` the term `VALUE`.
//! It replaces every `#const NAME = ...` statement of the program, in any
//! source, and defines `NAME` when the program has none. The value may name
//! other constants, bound or defined in the program, and they are resolved
//! as in a program definition; a program constant that depends on a bound
//! one sees the bound value. The identity binding `NAME=NAME` leaves `NAME`
//! an ordinary symbol. Any other value that reaches its own name is a cyclic
//! definition and is refused when constants are resolved.

use std::collections::BTreeMap;
use std::fmt;

use themelios_base::source::{Source, SourceId};
use themelios_program::program::{Const, Statement};
use themelios_program::provenance::WithProvenance;
use themelios_program::raise::{LowerErrorKind, raise_occurrences};
use themelios_program::symbol::Name;
use themelios_program::term::Term;
use themelios_syntax::ast;
use themelios_syntax::dialect::Dialect;
use themelios_syntax::parse::parse;

use crate::{AdmissionFailure, AdmissionOptions, InputLimit, ProgramSite, profile};

/// Checked constant bindings, at most one per name.
///
/// Each value is parsed once, as the right-hand side of a clingo `#const`
/// statement, under the same syntax limits as a source. Binding nothing is
/// the default and leaves a program unchanged.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConstantBindings {
    values: BTreeMap<Name, Term>,
    usage: Usage,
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
    /// The value is not exactly one term without variables.
    InvalidValue {
        /// The definition as written.
        definition: String,
    },
    /// The value is a numeral outside the representable range.
    NumberOutOfRange {
        /// The definition as written.
        definition: String,
    },
    /// The definitions exceed a source syntax limit; bytes and syntax nodes
    /// are counted over all definitions together, depth over each one.
    Limit {
        /// The definition at which the limit was exceeded, cut to a bounded
        /// excerpt when it is longer.
        definition: String,
        /// The limited resource.
        resource: InputLimit,
        /// The configured ceiling.
        limit: usize,
        /// The observed amount, beyond the ceiling.
        observed: usize,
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
                "constant definition `{definition}` does not have exactly one term without \
                 variables as its value"
            ),
            Self::NumberOutOfRange { definition } => write!(
                formatter,
                "constant definition `{definition}` has a numeral outside the representable range"
            ),
            Self::Limit {
                definition,
                resource,
                limit,
                observed,
            } => write!(
                formatter,
                "constant definition `{definition}` exceeds the {resource} limit \
                 ({observed} > {limit})"
            ),
            Self::Duplicate { name } => {
                write!(formatter, "constant `{name}` is defined more than once")
            }
        }
    }
}

impl std::error::Error for ConstantBindingError {}

impl ConstantBindings {
    /// Check definitions of the form `NAME=VALUE` under the source limits of
    /// `options`. Spaces around the name and the value are ignored.
    ///
    /// Cost: one parse and syntax walk per definition, linear in its bytes
    /// and syntax nodes, which the limits bound; and O(n log n) name
    /// comparisons for n definitions, each comparison at most the shorter
    /// name's length.
    ///
    /// # Errors
    /// Refuses the first definition without a value, with a name that is not
    /// a constant name, with a value that is not exactly one term without
    /// variables, or beyond a source limit; and a name defined twice.
    pub fn parse<'a>(
        definitions: impl IntoIterator<Item = &'a str>,
        options: AdmissionOptions,
    ) -> Result<Self, ConstantBindingError> {
        let mut values = BTreeMap::new();
        let mut usage = Usage::default();
        for definition in definitions {
            let (name, value) = binding(definition, options, &mut usage)?;
            if values.contains_key(&name) {
                return Err(ConstantBindingError::Duplicate {
                    name: name.as_str().to_owned(),
                });
            }
            values.insert(name, value);
        }
        Ok(Self { values, usage })
    }

    /// Both sets of bindings together. Their bytes and syntax nodes add up
    /// and their depth is the greater; preparation checks the totals against
    /// the receiving source's limits.
    ///
    /// # Errors
    /// Refuses a name that both sets bind, whatever the values.
    pub fn merge(mut self, other: Self) -> Result<Self, ConstantBindingError> {
        self.usage = self.usage.with(other.usage);
        for (name, value) in other.values {
            if self.values.contains_key(&name) {
                return Err(ConstantBindingError::Duplicate {
                    name: name.as_str().to_owned(),
                });
            }
            self.values.insert(name, value);
        }
        Ok(self)
    }

    /// Whether no constant is bound.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Refuses bindings beyond the syntax limits of the source they are
    /// applied to; bindings parsed under looser limits, or merged, are held
    /// to the receiving policy here. The refusal names no source location:
    /// the definitions came from outside every source.
    pub(crate) fn check_limits(&self, options: AdmissionOptions) -> Result<(), AdmissionFailure> {
        for (resource, observed, limit) in [
            (
                InputLimit::SourceBytes,
                self.usage.bytes,
                options.max_source_bytes,
            ),
            (
                InputLimit::SyntaxNodes,
                self.usage.nodes,
                options.max_syntax_nodes,
            ),
            (
                InputLimit::SyntaxDepth,
                self.usage.depth,
                options.max_syntax_depth,
            ),
        ] {
            if observed > limit {
                return Err(AdmissionFailure::Limit {
                    resource,
                    limit,
                    observed,
                    location: ProgramSite::program(),
                });
            }
        }
        Ok(())
    }

    /// The bound names.
    pub(crate) fn names(&self) -> impl Iterator<Item = &str> {
        self.values.keys().map(Name::as_str)
    }

    /// Whether `name` is bound; its program definitions are then replaced.
    pub(crate) fn binds(&self, name: &str) -> bool {
        Name::new(name).is_ok_and(|name| self.values.contains_key(&name))
    }

    /// The program's statements with the bindings applied: every `#const` of
    /// a bound name is removed, and each binding other than an identity adds
    /// one constructed `#const` after the program's own statements.
    /// O(statements · log bindings) lookups, plus a copy of each bound term.
    pub(crate) fn bind(
        &self,
        statements: Vec<WithProvenance<Statement>>,
    ) -> Vec<WithProvenance<Statement>> {
        if self.values.is_empty() {
            return statements;
        }
        let mut bound: Vec<_> = statements
            .into_iter()
            .filter(|carrier| {
                !matches!(carrier.get(), Statement::Const(constant)
                    if self.values.contains_key(&constant.name))
            })
            .collect();
        bound.extend(
            self.values
                .iter()
                .filter(|(name, value)| !is_identity(name, value))
                .map(|(name, value)| {
                    WithProvenance::constructed(Statement::Const(Const {
                        name: name.clone(),
                        value: value.clone(),
                        policy: None,
                    }))
                }),
        );
        bound
    }
}

/// `NAME=NAME`: the value is the bare name itself.
fn is_identity(name: &Name, value: &Term) -> bool {
    matches!(value, Term::Symbolic(symbol)
        if crate::extended::constant_name(symbol) == Some(name.as_str()))
}

/// Bytes and syntax nodes used by a set of definitions, and the deepest
/// nesting of any one of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Usage {
    bytes: usize,
    nodes: usize,
    depth: usize,
}

impl Usage {
    fn with(self, other: Self) -> Self {
        Self {
            bytes: self.bytes.saturating_add(other.bytes),
            nodes: self.nodes.saturating_add(other.nodes),
            depth: self.depth.max(other.depth),
        }
    }
}

/// Longest excerpt of a definition kept in a limit refusal, in bytes.
const EXCERPT_BYTES: usize = 64;

/// The definition, cut at a character boundary to at most
/// [`EXCERPT_BYTES`] bytes and marked when cut, so a refusal of oversized
/// input does not copy it whole.
fn excerpt(definition: &str) -> String {
    if definition.len() <= EXCERPT_BYTES {
        return definition.to_owned();
    }
    let mut end = EXCERPT_BYTES;
    while !definition.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &definition[..end])
}

/// One checked definition: its name and its value.
fn binding(
    definition: &str,
    options: AdmissionOptions,
    usage: &mut Usage,
) -> Result<(Name, Term), ConstantBindingError> {
    let owned = || definition.to_owned();
    let limit = |resource, limit, observed| ConstantBindingError::Limit {
        definition: excerpt(definition),
        resource,
        limit,
        observed,
    };
    usage.bytes = usage.bytes.saturating_add(definition.len());
    if usage.bytes > options.max_source_bytes {
        return Err(limit(
            InputLimit::SourceBytes,
            options.max_source_bytes,
            usage.bytes,
        ));
    }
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
    let value = match value_term(&name, value, options) {
        Ok((value, extent)) => {
            usage.nodes = usage.nodes.saturating_add(extent.nodes);
            usage.depth = usage.depth.max(extent.depth);
            if usage.nodes > options.max_syntax_nodes {
                return Err(limit(
                    InputLimit::SyntaxNodes,
                    options.max_syntax_nodes,
                    usage.nodes,
                ));
            }
            value
        }
        Err(Refusal::Limit {
            resource,
            limit: ceiling,
            observed,
        }) => return Err(limit(resource, ceiling, observed)),
        Err(Refusal::NumberOutOfRange) => {
            return Err(ConstantBindingError::NumberOutOfRange {
                definition: owned(),
            });
        }
        Err(Refusal::Invalid) => {
            return Err(ConstantBindingError::InvalidValue {
                definition: owned(),
            });
        }
    };
    Ok((name, value))
}

/// Why a value was refused before it became a term.
enum Refusal {
    /// Not exactly one `#const` statement whose value has no variables.
    Invalid,
    /// A numeral the raiser cannot represent.
    NumberOutOfRange,
    /// Beyond a source syntax limit.
    Limit {
        resource: InputLimit,
        limit: usize,
        observed: usize,
    },
}

/// The value as the parser reads it on the right of `#const NAME = VALUE`,
/// with the extent of its syntax. The closing period stands on a line of its
/// own, so a line comment in the value cannot swallow it. The text must parse
/// as exactly that one statement, checked on the syntax tree before raising,
/// so a value cannot end the statement early and add another; it must pass
/// the source syntax limits and have no variables.
fn value_term(
    name: &Name,
    value: &str,
    options: AdmissionOptions,
) -> Result<(Term, profile::Extent), Refusal> {
    let text = format!("#const {} = {value}\n.", name.as_str());
    let source = Source::new(SourceId::new(0), text).map_err(|_| Refusal::Invalid)?;
    let parsed = parse(&source, Dialect::Clingo);
    if !parsed.diagnostics().is_empty() {
        return Err(Refusal::Invalid);
    }
    let mut statements = parsed.tree().statements();
    let (Some(ast::Statement::Const(_)), None) = (statements.next(), statements.next()) else {
        return Err(Refusal::Invalid);
    };
    let extent =
        profile::check_formula_extent(&parsed, options, false).map_err(
            |failure| match failure {
                AdmissionFailure::Limit {
                    resource,
                    limit,
                    observed,
                    ..
                } => Refusal::Limit {
                    resource,
                    limit,
                    observed,
                },
                _ => Refusal::Invalid,
            },
        )?;
    let occurrences = raise_occurrences(&parsed);
    if let Some(error) = occurrences.diagnostics().first() {
        return Err(match error.kind() {
            LowerErrorKind::NumberOutOfRange => Refusal::NumberOutOfRange,
            _ => Refusal::Invalid,
        });
    }
    let program = occurrences.into_raised().into_program();
    let mut statements = program.statements();
    let (Some(Statement::Const(constant)), None) = (
        statements.next().map(WithProvenance::get),
        statements.next(),
    ) else {
        return Err(Refusal::Invalid);
    };
    if constant.name == *name && constant.policy.is_none() && constant.value.is_ground() {
        Ok((constant.value.clone(), extent))
    } else {
        Err(Refusal::Invalid)
    }
}

#[cfg(test)]
mod tests;
