//! Questions put to a complete family of answer sets: three-valued ground
//! queries and the bindings of queries with variables, as elenctic 1.1.0
//! defines them ("Semantics").
//!
//! Within one answer set a literal `l` is true if present, false if its
//! contrary (the same atom with the opposite classical sign) is present, and
//! unknown otherwise; `not l` is true without `l` and false with it, never
//! unknown. A conjunction is false if some part is false, true if every part
//! is true, and unknown otherwise (Gelfond and Kahl, Definition 2.2.2, with
//! the errata extending it to every ground query). Over a family, a query is
//! [`QueryAnswer::Yes`] if true in every answer set, [`QueryAnswer::No`] if
//! false in every one, and [`QueryAnswer::Unknown`] otherwise.
//!
//! These are pure functions over answer sets already enumerated: the caller
//! establishes that the family is the complete one it claims to be. They take
//! only `zetesis-core` types, so they do not depend on how the family was
//! produced.

use std::collections::BTreeSet;
use std::fmt;

use zetesis_core::{
    Atom, ConstructionError, Model, ModelError, Predicate, Sign, Value, ValueError, ValueLimits,
    ValueNode,
};

use crate::QueryAnswer;

/// A ground literal of a query: an atom, or `not` before one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Literal {
    atom: Atom,
    negated: bool,
}
impl Literal {
    /// The literal `atom`: true where it holds, false where its contrary holds.
    #[must_use]
    pub const fn holds(atom: Atom) -> Self {
        Self {
            atom,
            negated: false,
        }
    }
    /// The literal `not atom`: true where `atom` does not hold.
    #[must_use]
    pub const fn not(atom: Atom) -> Self {
        Self {
            atom,
            negated: true,
        }
    }
}

/// One preorder node of a pattern's argument: a node of a closed term, or a
/// variable standing for a whole subterm. Variables are numbered from zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatternNode {
    /// A node of a closed term; a function or tuple node is followed by its
    /// arguments' nodes.
    Value(ValueNode),
    /// A variable, by its number.
    Variable(usize),
}

/// An atom whose arguments may contain variables at any depth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern {
    predicate: Predicate,
    arguments: Vec<Vec<PatternNode>>,
}
impl Pattern {
    /// The pattern of `predicate` with these arguments, each one term in
    /// preorder. A positive function of no arguments is normalized to a
    /// constant, as [`Value::from_nodes`] normalizes it.
    ///
    /// # Errors
    /// [`QueryError::Shape`] when the number of arguments is not the
    /// predicate's arity, an argument is not exactly one term, or a function
    /// has an empty name.
    pub fn new(
        predicate: Predicate,
        mut arguments: Vec<Vec<PatternNode>>,
    ) -> Result<Self, QueryError> {
        if arguments.len() != predicate.arity() {
            return Err(QueryError::Shape);
        }
        for argument in &mut arguments {
            if extent(argument.iter().map(pattern_arity)) != Some(argument.len()) {
                return Err(QueryError::Shape);
            }
            for node in argument.iter_mut() {
                if let PatternNode::Value(ValueNode::Function { name, sign, arity }) = node {
                    if name.is_empty() {
                        return Err(QueryError::Shape);
                    }
                    if *arity == 0 && *sign == Sign::Positive {
                        *node = PatternNode::Value(ValueNode::Symbol(std::mem::take(name)));
                    }
                }
            }
        }
        Ok(Self {
            predicate,
            arguments,
        })
    }
    fn variables(&self) -> impl Iterator<Item = usize> + '_ {
        self.arguments
            .iter()
            .flatten()
            .filter_map(|node| match node {
                PatternNode::Variable(variable) => Some(*variable),
                PatternNode::Value(_) => None,
            })
    }
}

/// A part of a binding query: a pattern, or `not` before one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pattern: Pattern,
    negated: bool,
}
impl Part {
    /// The part `pattern`, which also proposes candidate bindings.
    #[must_use]
    pub const fn holds(pattern: Pattern) -> Self {
        Self {
            pattern,
            negated: false,
        }
    }
    /// The part `not pattern`, which answers candidates and proposes none.
    #[must_use]
    pub const fn not(pattern: Pattern) -> Self {
        Self {
            pattern,
            negated: true,
        }
    }
}

/// The candidate bindings of a query, by their answer over the family. A
/// binding lists the variables' values in variable order; each list is in
/// ascending order of bindings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bindings {
    yes: Vec<Vec<Value>>,
    no: Vec<Vec<Value>>,
    unknown: Vec<Vec<Value>>,
}
impl Bindings {
    /// Bindings under which the query is true in every answer set.
    #[must_use]
    pub fn yes(&self) -> &[Vec<Value>] {
        &self.yes
    }
    /// Bindings under which the query is false in every answer set.
    #[must_use]
    pub fn no(&self) -> &[Vec<Value>] {
        &self.no
    }
    /// Bindings under which the query is neither.
    #[must_use]
    pub fn unknown(&self) -> &[Vec<Value>] {
        &self.unknown
    }
}

/// Why a query could not be answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QueryError {
    /// A pattern's arguments do not match its predicate or are not terms.
    Shape,
    /// A variable occurs in no part without `not`, so no part binds it.
    Unbound {
        /// The variable's number.
        variable: usize,
    },
    /// A contrary or an instance could not be constructed.
    Construction(ConstructionError),
    /// A bound value or an instance's argument exceeded its limits.
    Value(ValueError),
    /// An atom of an answer set could not be read.
    Model(ModelError),
}
impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shape => f.write_str("a pattern's arguments are not its predicate's terms"),
            Self::Unbound { variable } => {
                write!(f, "variable {variable} occurs only under `not`")
            }
            Self::Construction(error) => write!(f, "{error:?}"),
            Self::Value(error) => write!(f, "{error:?}"),
            Self::Model(error) => write!(f, "{error:?}"),
        }
    }
}
impl std::error::Error for QueryError {}

/// The three-valued answer to the conjunction `query` over `family`; `None`
/// for an empty family, of which no answer is given.
///
/// Work is two logarithmic membership tests per literal per answer set.
///
/// # Errors
/// [`QueryError::Construction`] when a literal's contrary cannot be built.
pub fn answer(family: &[Model], query: &[Literal]) -> Result<Option<QueryAnswer>, QueryError> {
    let judged = query
        .iter()
        .map(|literal| Ok((literal, contrary(&literal.atom)?)))
        .collect::<Result<Vec<_>, QueryError>>()?;
    Ok(over(family, |model| {
        judged
            .iter()
            .map(|(literal, contrary)| truth(model, literal, contrary))
            .min()
            .unwrap_or(Truth::True)
    }))
}

/// The bindings of the query whose parts are `parts`, by their answer over
/// `family`; `None` for an empty family.
///
/// A candidate is a binding of every variable under which each part without
/// `not` has an instance that some answer set holds, or whose contrary some
/// answer set holds; the parts' bindings are joined on shared variables. Each
/// candidate's instance is answered as a ground query. Other bindings are not
/// listed: none of them is `yes`.
///
/// Work is one unification per atom of each answer set with the predicate of
/// a part without `not`, either sign, plus the join of the parts' bindings
/// (their product in the worst case) and one ground answer per candidate.
///
/// # Errors
/// [`QueryError::Unbound`] for a variable no part without `not` contains,
/// and construction, value or model failures while reading atoms and
/// building instances under `limits`.
pub fn bindings(
    family: &[Model],
    parts: &[Part],
    limits: ValueLimits,
) -> Result<Option<Bindings>, QueryError> {
    let count = parts
        .iter()
        .flat_map(|part| part.pattern.variables())
        .max()
        .map_or(0, |last| last + 1);
    let bound: BTreeSet<usize> = parts
        .iter()
        .filter(|part| !part.negated)
        .flat_map(|part| part.pattern.variables())
        .collect();
    if let Some(variable) = (0..count).find(|variable| !bound.contains(variable)) {
        return Err(QueryError::Unbound { variable });
    }
    if family.is_empty() {
        return Ok(None);
    }
    let mut candidates = BTreeSet::from([vec![None; count]]);
    for part in parts.iter().filter(|part| !part.negated) {
        let entertained = entertained(family, &part.pattern, count, limits)?;
        candidates = join(&candidates, &entertained);
    }
    let mut found = Bindings::default();
    for candidate in candidates {
        let binding: Vec<Value> = candidate.into_iter().flatten().collect();
        let query = parts
            .iter()
            .map(|part| {
                let atom = instance(&part.pattern, &binding, limits)?;
                Ok(if part.negated {
                    Literal::not(atom)
                } else {
                    Literal::holds(atom)
                })
            })
            .collect::<Result<Vec<_>, QueryError>>()?;
        match answer(family, &query)? {
            Some(QueryAnswer::Yes) => found.yes.push(binding),
            Some(QueryAnswer::No) => found.no.push(binding),
            Some(QueryAnswer::Unknown) => found.unknown.push(binding),
            None => {}
        }
    }
    Ok(Some(found))
}

/// The value an atom is shown as in an answer set's display: its predicate
/// applied to its arguments, negative when the predicate is classically
/// negated, so `-q` and `-p(1)` are shown as negative constructors.
///
/// # Errors
/// [`QueryError::Value`] when the value exceeds `limits`.
pub fn shown_value(atom: &Atom, limits: ValueLimits) -> Result<Value, QueryError> {
    let predicate = atom.predicate();
    let mut nodes = vec![ValueNode::Function {
        name: predicate.name().to_owned(),
        sign: predicate.sign(),
        arity: predicate.arity(),
    }];
    for value in atom.values() {
        nodes.extend(value.preorder().iter().cloned());
    }
    Value::from_nodes(nodes, limits).map_err(QueryError::Value)
}

/// A truth value in one answer set, ordered so that a conjunction is the
/// least of its parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Truth {
    False,
    Unknown,
    True,
}

/// Fold the per-answer-set truth of a query into its answer over `family`.
fn over(family: &[Model], truth: impl Fn(&Model) -> Truth) -> Option<QueryAnswer> {
    let (mut every_true, mut every_false) = (true, true);
    for model in family {
        let value = truth(model);
        every_true &= value == Truth::True;
        every_false &= value == Truth::False;
    }
    (!family.is_empty()).then_some(match (every_true, every_false) {
        (true, _) => QueryAnswer::Yes,
        (_, true) => QueryAnswer::No,
        _ => QueryAnswer::Unknown,
    })
}

fn truth(model: &Model, literal: &Literal, contrary: &Atom) -> Truth {
    let present = model.contains(&literal.atom);
    if literal.negated {
        if present { Truth::False } else { Truth::True }
    } else if present {
        Truth::True
    } else if model.contains(contrary) {
        Truth::False
    } else {
        Truth::Unknown
    }
}

fn contrary(atom: &Atom) -> Result<Atom, QueryError> {
    let predicate = atom.predicate();
    let sign = match predicate.sign() {
        Sign::Positive => Sign::Negative,
        Sign::Negative => Sign::Positive,
    };
    let opposite = Predicate::with_sign(predicate.name(), predicate.arity(), sign)
        .map_err(QueryError::Construction)?;
    Atom::new(opposite, atom.values().to_vec()).map_err(QueryError::Construction)
}

/// The bindings of `pattern`'s variables under which some answer set holds
/// its instance or the instance's contrary.
fn entertained(
    family: &[Model],
    pattern: &Pattern,
    count: usize,
    limits: ValueLimits,
) -> Result<BTreeSet<Vec<Option<Value>>>, QueryError> {
    let opposite = match pattern.predicate.sign() {
        Sign::Positive => Sign::Negative,
        Sign::Negative => Sign::Positive,
    };
    let contrary = Predicate::with_sign(
        pattern.predicate.name(),
        pattern.predicate.arity(),
        opposite,
    )
    .map_err(QueryError::Construction)?;
    let mut found = BTreeSet::new();
    for model in family {
        for predicate in [&pattern.predicate, &contrary] {
            for atom in model.atoms().of_predicate(predicate) {
                let atom = atom
                    .to_atom(limits)
                    .map_err(|fault| QueryError::Model(ModelError::Catalog(fault)))?;
                let mut binding = vec![None; count];
                if unify_atom(pattern, &atom, &mut binding, limits)? {
                    found.insert(binding);
                }
            }
        }
    }
    Ok(found)
}

fn unify_atom(
    pattern: &Pattern,
    atom: &Atom,
    binding: &mut [Option<Value>],
    limits: ValueLimits,
) -> Result<bool, QueryError> {
    for (argument, value) in pattern.arguments.iter().zip(atom.values()) {
        if !unify(argument, &value.preorder(), binding, limits)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Match one argument's preorder nodes against a closed term's, binding each
/// variable to the subterm at its place. Equal heads have equal arities, so
/// the two preorders stay aligned.
fn unify(
    pattern: &[PatternNode],
    value: &[ValueNode],
    binding: &mut [Option<Value>],
    limits: ValueLimits,
) -> Result<bool, QueryError> {
    let mut at = 0;
    for node in pattern {
        match node {
            PatternNode::Value(expected) => {
                if value.get(at) != Some(expected) {
                    return Ok(false);
                }
                at += 1;
            }
            PatternNode::Variable(variable) => {
                let Some(length) = extent(value[at..].iter().map(value_arity)) else {
                    return Ok(false);
                };
                let subterm = Value::from_nodes(value[at..at + length].to_vec(), limits)
                    .map_err(QueryError::Value)?;
                match &binding[*variable] {
                    Some(bound) if *bound != subterm => return Ok(false),
                    Some(_) => {}
                    None => binding[*variable] = Some(subterm),
                }
                at += length;
            }
        }
    }
    Ok(at == value.len())
}

/// Every merge of a binding from `left` with a compatible one from `right`.
fn join(
    left: &BTreeSet<Vec<Option<Value>>>,
    right: &BTreeSet<Vec<Option<Value>>>,
) -> BTreeSet<Vec<Option<Value>>> {
    let mut joined = BTreeSet::new();
    for first in left {
        for second in right {
            let merged: Option<Vec<Option<Value>>> = first
                .iter()
                .zip(second)
                .map(|(a, b)| match (a, b) {
                    (Some(a), Some(b)) if a != b => None,
                    (Some(value), _) | (None, Some(value)) => Some(Some(value.clone())),
                    (None, None) => Some(None),
                })
                .collect();
            if let Some(merged) = merged {
                joined.insert(merged);
            }
        }
    }
    joined
}

/// The ground instance of `pattern` under a binding of every variable.
fn instance(pattern: &Pattern, binding: &[Value], limits: ValueLimits) -> Result<Atom, QueryError> {
    let values = pattern
        .arguments
        .iter()
        .map(|argument| {
            let mut ground = Vec::new();
            for node in argument {
                match node {
                    PatternNode::Value(node) => ground.push(node.clone()),
                    PatternNode::Variable(variable) => {
                        ground.extend(binding[*variable].preorder().iter().cloned());
                    }
                }
            }
            Value::from_nodes(ground, limits).map_err(QueryError::Value)
        })
        .collect::<Result<Vec<_>, QueryError>>()?;
    Atom::new(pattern.predicate.clone(), values).map_err(QueryError::Construction)
}

const fn value_arity(node: &ValueNode) -> usize {
    match node {
        ValueNode::Function { arity, .. } | ValueNode::Tuple { arity } => *arity,
        _ => 0,
    }
}

const fn pattern_arity(node: &PatternNode) -> usize {
    match node {
        PatternNode::Value(node) => value_arity(node),
        PatternNode::Variable(_) => 0,
    }
}

/// The number of nodes of the first whole term in a preorder of arities;
/// `None` if the sequence ends inside it.
fn extent(arities: impl Iterator<Item = usize>) -> Option<usize> {
    let mut open = 1usize;
    for (index, arity) in arities.enumerate() {
        open = open - 1 + arity;
        if open == 0 {
            return Some(index + 1);
        }
    }
    None
}
