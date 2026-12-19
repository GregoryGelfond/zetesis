//! A program's contract, read as elenctic 1.1.0 reads it: its reference's
//! "Contract syntax" and "Preconditions", and its explanation's "Semantics".
//!
//! A claim is a comment line `% @tag …` anywhere in the program; a brace
//! group may continue over the comment lines that follow, and a brace inside
//! a string does not count. A group of literals is read as clingo reads a
//! rule body, by themelios's parser, and each ground term is evaluated as
//! elenctic 1.1.0 evaluates one: as admission does
//! ([`zetesis_themelios::closed_value`]), but with clingo's wrapping 32-bit
//! arithmetic, a negative exponent giving 0, and no value for a remainder of
//! the least integer by -1, which admission gives 0. A contract
//! that elenctic would refuse as misread is refused here too: it is an error,
//! never a verdict.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use themelios_program::program::Rule;
use themelios_program::program::{
    Arguments, BodyElement, DefaultNegation, LiteralInner, Relation, Statement,
};
use themelios_program::raise::raise;
use themelios_program::symbol::Symbol;
use themelios_program::term::{BinaryOp, TermParts, UnaryOp};
use themelios_program::{Sign as AtomSign, Term, Variable};
use themelios_syntax::{Dialect, SyntaxKind, parse_str};
use zetesis_core::{Atom, Predicate, Sign, Value, ValueLimits, ValueNode};
use zetesis_solve::QueryAnswer;
use zetesis_solve::query::{Literal, Part, Pattern, PatternNode};
use zetesis_themelios::closed_value;

/// The answer sets a claim is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Range {
    /// Every answer set, AS(P), whatever the program optimizes.
    All,
    /// The optimal answer sets, Opt(P) ⊆ AS(P).
    Optimal,
}

/// Which consequences a claim states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Shown in every answer set of the range.
    Cautious,
    /// Shown in some answer set of the range.
    Brave,
}

/// The solver a contract is checked with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Solver {
    /// clingo, the default.
    #[default]
    Clingo,
    /// clingcon, declared with `% @elenctic solver clingcon`.
    Clingcon,
}

/// One assumption of a claim's scenario: the atom holds, or does not.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Assumption {
    atom: Atom,
    holds: bool,
}
impl Assumption {
    /// The assumption that `atom` holds, or with `holds` false, that it does not.
    #[must_use]
    pub const fn new(atom: Atom, holds: bool) -> Self {
        Self { atom, holds }
    }
    /// The atom assumed.
    #[must_use]
    pub const fn atom(&self) -> &Atom {
        &self.atom
    }
    /// Whether the atom is assumed to hold.
    #[must_use]
    pub const fn holds(&self) -> bool {
        self.holds
    }
}

/// What one claim states.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// `@expect sat` or `@expect unsat`.
    Expect {
        /// Whether some answer set exists.
        satisfiable: bool,
    },
    /// `@count [optimal] n`: exactly `n` distinct shown answer sets.
    Count {
        /// The number of distinct displays.
        count: u64,
        /// The answer sets counted.
        range: Range,
    },
    /// `@cost { c1 c2 … }`: the optimum's cost, highest priority first.
    Cost(Vec<i64>),
    /// `@answer-set [optimal] { L } [where { A }]` or `@optimal { L } [where
    /// { A }]`: some answer set of the range shows exactly `L`, and assigns
    /// as `A` says (clingcon).
    Witness {
        /// The shown values.
        display: BTreeSet<Value>,
        /// The answer sets one of which shows them.
        range: Range,
        /// The `where` group; empty when there is none.
        assignment: Assignment,
    },
    /// `@cautious [optimal] { L }` or `@brave [optimal] { L }`.
    Consequences {
        /// Every answer set, or some answer set.
        mode: Mode,
        /// The shown values.
        display: BTreeSet<Value>,
        /// The answer sets read.
        range: Range,
    },
    /// `@query [optimal] A { L, … }`: the three-valued answer to a ground
    /// conjunction over the full answer sets of the range.
    Query {
        /// The answer claimed.
        answer: QueryAnswer,
        /// The conjunction's literals; their order carries no meaning.
        literals: Vec<Literal>,
        /// The answer sets read.
        range: Range,
    },
    /// `@query [optimal] A { … } = { … }`: the bindings with answer `A` are
    /// exactly these.
    Bindings {
        /// The answer claimed of each binding.
        answer: QueryAnswer,
        /// The query's parts, variables numbered by first occurrence.
        parts: Vec<Part>,
        /// Each binding lists the variables' values in that order.
        bindings: BTreeSet<Vec<Value>>,
        /// The answer sets read.
        range: Range,
    },
    /// `@assign [optimal] { A }`: some answer set of the range assigns as `A`
    /// says (clingcon).
    Assigns {
        /// The assignment claimed.
        assignment: Assignment,
        /// The answer sets one of which assigns it.
        range: Range,
    },
}

/// A clingcon assignment, `{ term = integer, … }`: each term's integer. Read
/// whole, though zetesis does not compute assignments.
pub type Assignment = BTreeMap<Value, i32>;

impl Reading {
    /// The answer sets the claim reads: AS(P) unless it says `optimal`, and
    /// Opt(P) for `@cost`.
    #[must_use]
    pub const fn range(&self) -> Range {
        match self {
            Self::Expect { .. } => Range::All,
            Self::Cost(_) => Range::Optimal,
            Self::Count { range, .. }
            | Self::Witness { range, .. }
            | Self::Consequences { range, .. }
            | Self::Query { range, .. }
            | Self::Bindings { range, .. }
            | Self::Assigns { range, .. } => *range,
        }
    }

    /// Whether the claim states clingcon assignments: `@assign`, or a
    /// witness with `where`. Only `% @elenctic solver clingcon` admits one,
    /// and zetesis, which computes no assignment, cannot judge it.
    #[must_use]
    pub fn assigns(&self) -> bool {
        match self {
            Self::Assigns { .. } => true,
            Self::Witness { assignment, .. } => !assignment.is_empty(),
            _ => false,
        }
    }
}

/// One claim: what it states, under which assumptions, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    reading: Reading,
    scenario: Vec<Assumption>,
    line: usize,
}
impl Claim {
    /// What the claim states.
    #[must_use]
    pub const fn reading(&self) -> &Reading {
        &self.reading
    }
    /// Its assumptions, in ascending order; empty without `assuming`.
    #[must_use]
    pub fn scenario(&self) -> &[Assumption] {
        &self.scenario
    }
    /// The line, counted from 1, where its tag stands.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.line
    }
}

/// A program's contract: its claims in the order written, and its solver.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contract {
    claims: Vec<Claim>,
    solver: Solver,
}
impl Contract {
    /// The claims, in the order written; `@note` is none.
    #[must_use]
    pub fn claims(&self) -> &[Claim] {
        &self.claims
    }
    /// The solver the contract is checked with.
    #[must_use]
    pub const fn solver(&self) -> Solver {
        self.solver
    }
}

/// A contract that would be misread, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContractError {
    line: usize,
    message: String,
}
impl ContractError {
    /// The line, counted from 1, of the claim at fault; 0 for the contract
    /// as a whole.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.line
    }
    /// What is wrong.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}
impl fmt::Display for ContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            f.write_str(&self.message)
        } else {
            write!(f, "line {}: {}", self.line, self.message)
        }
    }
}
impl std::error::Error for ContractError {}

/// Each block's claim, in written order, and the declared solver, clingo
/// when none is; notes are skipped.
fn claims_and_solver(blocks: &[Block]) -> Result<(Vec<Claim>, Solver), ContractError> {
    let mut claims = Vec::new();
    let mut solver = None;
    for block in blocks {
        match block.tag.as_str() {
            "note" => {}
            "elenctic" => {
                let declared = directive(block)?;
                if solver.replace(declared).is_some() {
                    return Err(fault(block.line, "solver declared more than once"));
                }
            }
            _ => claims.push(claim(block)?),
        }
    }
    Ok((claims, solver.unwrap_or_default()))
}

/// The contract of the program `text`; `None` when it has no contract tag,
/// as elenctic reads a file without one as a library, not a case.
///
/// Work is linear in the text, plus one parse of each brace group.
///
/// # Errors
/// [`ContractError`] for an unknown tag, a claim that does not read, or
/// claims that contradict one another (elenctic's "Preconditions").
pub fn read(text: &str) -> Result<Option<Contract>, ContractError> {
    let blocks = blocks(text);
    if !blocks
        .iter()
        .any(|block| KNOWN.contains(&block.tag.as_str()))
    {
        return Ok(None);
    }
    let (claims, solver) = claims_and_solver(&blocks)?;
    if solver == Solver::Clingo
        && let Some(claim) = claims.iter().find(|claim| claim.reading.assigns())
    {
        return Err(fault(
            claim.line,
            "`@assign` and `where` need `% @elenctic solver clingcon`",
        ));
    }
    wellformed(&claims)?;
    Ok(Some(Contract { claims, solver }))
}

const KNOWN: [&str; 11] = [
    "expect",
    "count",
    "answer-set",
    "optimal",
    "assign",
    "cautious",
    "brave",
    "cost",
    "query",
    "elenctic",
    "note",
];

fn fault(line: usize, message: impl Into<String>) -> ContractError {
    ContractError {
        line,
        message: message.into(),
    }
}

/// One tag and its payload, continued over comment lines while a brace is open.
struct Block {
    tag: String,
    line: usize,
    payload: String,
}

/// Where a scan of tag text stands: brace depth, and whether in a string.
#[derive(Clone, Copy, Default)]
struct Scan {
    depth: i64,
    quoted: bool,
    escaped: bool,
}
impl Scan {
    fn step(self, character: char) -> Self {
        if self.quoted {
            return Self {
                depth: self.depth,
                quoted: character != '"' || self.escaped,
                escaped: character == '\\' && !self.escaped,
            };
        }
        match character {
            '"' => Self {
                quoted: true,
                ..self
            },
            '{' => Self {
                depth: self.depth + 1,
                ..self
            },
            '}' => Self {
                depth: self.depth - 1,
                ..self
            },
            _ => self,
        }
    }
    fn over(self, text: &str) -> Self {
        text.chars().fold(self, Self::step)
    }
}

fn blocks(text: &str) -> Vec<Block> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let Some((tag, rest)) = zetesis_validation::tags::tag_line(lines[index]) else {
            index += 1;
            continue;
        };
        let line = index + 1;
        let mut payload = rest.to_owned();
        let mut scan = Scan::default().over(rest);
        index += 1;
        while scan.depth > 0 && index < lines.len() {
            let Some(more) = continuation(lines[index]) else {
                break;
            };
            payload.push('\n');
            payload.push_str(more);
            scan = scan.over(more);
            index += 1;
        }
        found.push(Block {
            tag: tag.to_owned(),
            line,
            payload,
        });
    }
    found
}

fn continuation(line: &str) -> Option<&str> {
    line.trim_start().strip_prefix('%').map(str::trim)
}

/// A word of a payload, or a brace group without its braces.
#[derive(Clone, Debug)]
struct Element {
    text: String,
    braced: bool,
}
impl Element {
    fn is(&self, word: &str) -> bool {
        !self.braced && self.text == word
    }
}

/// Split a payload into words and brace groups; `None` if a brace never closes.
fn elements(payload: &str) -> Option<Vec<Element>> {
    let mut found = Vec::new();
    let mut rest = payload;
    loop {
        rest = rest.trim_start();
        let Some(first) = rest.chars().next() else {
            return Some(found);
        };
        if first == '{' {
            let mut scan = Scan::default();
            let close = rest
                .char_indices()
                .find(|&(_, character)| {
                    scan = scan.step(character);
                    scan.depth == 0
                })
                .map(|(at, _)| at)?;
            found.push(Element {
                text: rest[1..close].to_owned(),
                braced: true,
            });
            rest = &rest[close + 1..];
        } else if first == '=' {
            found.push(Element {
                text: "=".into(),
                braced: false,
            });
            rest = &rest[1..];
        } else {
            let end = rest
                .find(|c: char| c.is_whitespace() || c == '{' || c == '=')
                .unwrap_or(rest.len());
            found.push(Element {
                text: rest[..end].to_owned(),
                braced: false,
            });
            rest = &rest[end..];
        }
    }
}

fn shown(elements: &[Element]) -> String {
    elements
        .iter()
        .map(|element| {
            if element.braced {
                format!("{{ {} }}", element.text.trim())
            } else {
                element.text.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn directive(block: &Block) -> Result<Solver, ContractError> {
    let words: Vec<String> = elements(&block.payload)
        .unwrap_or_default()
        .into_iter()
        .filter(|element| !element.braced)
        .map(|element| element.text)
        .collect();
    match words
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["solver", "clingo"] => Ok(Solver::Clingo),
        ["solver", "clingcon"] => Ok(Solver::Clingcon),
        ["solver", name] => Err(fault(block.line, format!("unknown solver `{name}`"))),
        _ => Err(fault(
            block.line,
            "the only `@elenctic` directive is `solver NAME`",
        )),
    }
}

fn claim(block: &Block) -> Result<Claim, ContractError> {
    let line = block.line;
    known_tag(&block.tag, line)?;
    let words = elements(&block.payload).ok_or_else(|| fault(line, "unclosed brace"))?;
    let (head, scenario) = scenario(&words, line)?;
    Ok(Claim {
        reading: reading(&block.tag, head, line)?,
        scenario,
        line,
    })
}

/// Refuse a tag elenctic does not know, before anything else of its line.
fn known_tag(tag: &str, line: usize) -> Result<(), ContractError> {
    if KNOWN.contains(&tag) {
        return Ok(());
    }
    let hint = if tag == "model" {
        "; the tag is spelled `@answer-set`"
    } else {
        ""
    };
    Err(fault(line, format!("unknown tag `@{tag}`{hint}")))
}

/// A claim's elements before `assuming`, and its scenario: the assumptions,
/// sorted and without repetition.
fn scenario(
    words: &[Element],
    line: usize,
) -> Result<(&[Element], Vec<Assumption>), ContractError> {
    let (head, assumed) = after(words, "assuming", line)?;
    let mut scenario = match assumed {
        Some(group) => assumptions(&group.text, line)?,
        None => Vec::new(),
    };
    scenario.sort();
    scenario.dedup();
    Ok((head, scenario))
}

/// The reading of a known tag's head.
fn reading(tag: &str, head: &[Element], line: usize) -> Result<Reading, ContractError> {
    match tag {
        "expect" => expect(head, line),
        "count" => count(head, line),
        "cost" => cost(head, line),
        "query" => query(head, line),
        "assign" => assign(head, line),
        _ => shown_reading(tag, head, line),
    }
}

/// The reading of a tag that names shown sets: a witness or consequences.
fn shown_reading(tag: &str, head: &[Element], line: usize) -> Result<Reading, ContractError> {
    match tag {
        "answer-set" => witness(head, None, line),
        "optimal" => witness(head, Some(Range::Optimal), line),
        "cautious" => consequences(Mode::Cautious, head, line),
        "brave" => consequences(Mode::Brave, head, line),
        other => Err(fault(line, format!("unknown tag `@{other}`"))),
    }
}

/// Split a trailing `word { … }` off a claim's elements.
fn after<'a>(
    elements: &'a [Element],
    word: &str,
    line: usize,
) -> Result<(&'a [Element], Option<&'a Element>), ContractError> {
    let Some(cut) = elements.iter().position(|element| element.is(word)) else {
        return Ok((elements, None));
    };
    match &elements[cut + 1..] {
        [group] if group.braced => Ok((&elements[..cut], Some(group))),
        _ => Err(fault(
            line,
            format!(
                "expected `{word} {{ … }}`, found `{}`",
                shown(&elements[cut..])
            ),
        )),
    }
}

/// Split a leading `optimal` off a claim's elements.
fn range(head: &[Element]) -> (Range, &[Element]) {
    match head.split_first() {
        Some((first, rest)) if first.is("optimal") => (Range::Optimal, rest),
        _ => (Range::All, head),
    }
}

fn expect(head: &[Element], line: usize) -> Result<Reading, ContractError> {
    match head {
        [word] if word.is("sat") => Ok(Reading::Expect { satisfiable: true }),
        [word] if word.is("unsat") => Ok(Reading::Expect { satisfiable: false }),
        _ => Err(fault(
            line,
            format!("expected `sat` or `unsat`, found `{}`", shown(head)),
        )),
    }
}

fn count(head: &[Element], line: usize) -> Result<Reading, ContractError> {
    let (range, rest) = range(head);
    match rest {
        [word] if !word.braced && word.text.bytes().all(|b| b.is_ascii_digit()) => {
            let count = word
                .text
                .parse()
                .map_err(|_| fault(line, "count out of range"))?;
            Ok(Reading::Count { count, range })
        }
        _ => Err(fault(
            line,
            format!("expected a non-negative integer, found `{}`", shown(rest)),
        )),
    }
}

fn cost(head: &[Element], line: usize) -> Result<Reading, ContractError> {
    let levels: Option<Vec<i64>> = match head {
        [group] if group.braced => group
            .text
            .split_whitespace()
            .map(|level| {
                let digits = level.strip_prefix('-').unwrap_or(level);
                (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
                    .then(|| level.parse().ok())
                    .flatten()
            })
            .collect(),
        _ => None,
    };
    match levels {
        Some(levels) if !levels.is_empty() => Ok(Reading::Cost(levels)),
        _ => Err(fault(
            line,
            format!("expected `{{ c1 c2 … }}`, found `{}`", shown(head)),
        )),
    }
}

fn witness(head: &[Element], fixed: Option<Range>, line: usize) -> Result<Reading, ContractError> {
    let (head, condition) = after(head, "where", line)?;
    let (range, rest) = fixed.map_or_else(|| range(head), |fixed| (fixed, head));
    // The witness is read first, so that `where` cannot hide a missing one.
    let display = ground_display(rest, line)?;
    let assignment = match condition {
        Some(group) => valuations(&group.text, line)?,
        None => Assignment::new(),
    };
    Ok(Reading::Witness {
        display,
        range,
        assignment,
    })
}

/// `@assign [optimal] { term = integer, … }`: checked, then left to clingcon.
fn assign(head: &[Element], line: usize) -> Result<Reading, ContractError> {
    let (range, rest) = range(head);
    match rest {
        [group] if group.braced => Ok(Reading::Assigns {
            assignment: valuations(&group.text, line)?,
            range,
        }),
        rest => Err(fault(
            line,
            format!(
                "expected `{{ term = integer, … }}`, found `{}`",
                shown(rest)
            ),
        )),
    }
}

/// Check `term = integer, …` as elenctic reads it: at least one, each side
/// closed, the right side an integer, and no term given two integers.
fn valuations(text: &str, line: usize) -> Result<Assignment, ContractError> {
    let unreadable = || {
        fault(
            line,
            format!("expected `term = integer`, found `{}`", text.trim()),
        )
    };
    if text.trim().is_empty() {
        return Err(fault(
            line,
            "expected at least one `term = integer`, found `{ }`",
        ));
    }
    Group::parse(text)
        .and_then(|group| group.lowered(|rule| assignments(rule, line)).flatten())
        .ok_or_else(unreadable)?
}

/// The assignments of a lowered `term = integer, …` body; `None` when it is
/// not one.
fn assignments(rule: &Rule, line: usize) -> Option<Result<Assignment, ContractError>> {
    let mut assigned = BTreeMap::new();
    for element in rule.body().get().elements() {
        let BodyElement::Literal(literal) = element.get() else {
            return None;
        };
        let LiteralInner::Comparison(comparison) = &literal.inner else {
            return None;
        };
        let comparison = comparison.get();
        let mut steps = comparison.steps();
        let (DefaultNegation::None, Some((Relation::Eq, right)), None) =
            (literal.negation, steps.next(), steps.next())
        else {
            return None;
        };
        let term = contract_value(comparison.first()).ok()?;
        let Ok(Value::Number(value)) = contract_value(right) else {
            return None;
        };
        if *assigned.entry(term).or_insert(value) != value {
            return Some(Err(fault(line, "a term is assigned more than once")));
        }
    }
    Some(Ok(assigned))
}

fn consequences(mode: Mode, head: &[Element], line: usize) -> Result<Reading, ContractError> {
    let (range, rest) = range(head);
    Ok(Reading::Consequences {
        mode,
        display: ground_display(rest, line)?,
        range,
    })
}

/// `{ L }` of ground literals without `not`, as the values they are shown as.
fn ground_display(rest: &[Element], line: usize) -> Result<BTreeSet<Value>, ContractError> {
    let [group] = rest else {
        return Err(fault(
            line,
            format!("expected `{{ literals }}`, found `{}`", shown(rest)),
        ));
    };
    if !group.braced {
        return Err(fault(
            line,
            format!("expected `{{ literals }}`, found `{}`", shown(rest)),
        ));
    }
    let items = items(&group.text, line)?;
    if items.is_empty() {
        return Err(fault(line, "expected at least one literal, found `{ }`"));
    }
    items
        .iter()
        .map(|item| {
            if item.negated {
                return Err(fault(line, "`not` is not allowed here"));
            }
            let atom = ground_atom(item, line)?;
            atom.shown_value(ValueLimits::default())
                .map_err(|error| fault(line, error.to_string()))
        })
        .collect()
}

fn assumptions(text: &str, line: usize) -> Result<Vec<Assumption>, ContractError> {
    items(text, line)?
        .iter()
        .map(|item| Ok(Assumption::new(ground_atom(item, line)?, !item.negated)))
        .collect()
}

fn query(head: &[Element], line: usize) -> Result<Reading, ContractError> {
    let (range, rest) = range(head);
    let (word, group, stated) = query_shape(without_stop(rest), line)?;
    let answer = answer_word(&word.text, line)?;
    let (parsed, items) = query_items(&group.text, line)?;
    query_reading(answer, range, &parsed, &items, stated, line)
}

/// A ground query without bindings, or a query with variables and the
/// bindings it states; any other pairing is refused.
fn query_reading(
    answer: QueryAnswer,
    range: Range,
    parsed: &Group,
    items: &[Item],
    stated: Option<&Element>,
    line: usize,
) -> Result<Reading, ContractError> {
    let ground = items
        .iter()
        .all(|item| item.arguments.iter().all(Term::is_ground));
    match (ground, stated) {
        (true, None) => Ok(Reading::Query {
            answer,
            literals: ground_literals(items, line)?,
            range,
        }),
        (true, Some(_)) => Err(fault(
            line,
            "query with bindings has no variables; ask it without `= { … }`",
        )),
        (false, None) => Err(fault(line, "query with variables states no bindings")),
        (false, Some(stated)) => {
            let order = parsed.variable_order(line)?;
            Ok(Reading::Bindings {
                answer,
                parts: parts(items, &order, line)?,
                bindings: read_bindings(&stated.text, order.len(), line)?,
                range,
            })
        }
    }
}

/// A query's elements without a final `.` after its last group.
fn without_stop(rest: &[Element]) -> &[Element] {
    match rest {
        [claim @ .., braced, stop] if braced.braced && stop.is(".") => &rest[..=claim.len()],
        _ => rest,
    }
}

/// A query's answer word, its literal group and its stated bindings, if any:
/// `ANSWER { query }` or `ANSWER { query } = { bindings }`.
fn query_shape(
    rest: &[Element],
    line: usize,
) -> Result<(&Element, &Element, Option<&Element>), ContractError> {
    match rest {
        [word, group] if !word.braced && group.braced => Ok((word, group, None)),
        [word, group, equals, stated]
            if !word.braced && group.braced && equals.is("=") && stated.braced =>
        {
            Ok((word, group, Some(stated)))
        }
        _ => Err(fault(
            line,
            format!(
                "expected `ANSWER {{ query }}` or `ANSWER {{ query }} = {{ bindings }}`, found `{}`",
                shown(rest)
            ),
        )),
    }
}

fn answer_word(word: &str, line: usize) -> Result<QueryAnswer, ContractError> {
    match word {
        "yes" => Ok(QueryAnswer::Yes),
        "no" => Ok(QueryAnswer::No),
        "unknown" => Ok(QueryAnswer::Unknown),
        other => Err(fault(
            line,
            format!("expected `yes`, `no`, or `unknown`, found `{other}`"),
        )),
    }
}

/// A query group read once: its syntax and its literals, at least one, with
/// no `;` token.
fn query_items(text: &str, line: usize) -> Result<(Group, Vec<Item>), ContractError> {
    let parsed = Group::parse(text)
        .ok_or_else(|| fault(line, format!("expected literals, found `{}`", text.trim())))?;
    if parsed.separated_by_semicolon() {
        return Err(fault(
            line,
            "query uses a semicolon; separate literals with `,`",
        ));
    }
    let items = parsed.items(text, line)?;
    if items.is_empty() {
        return Err(fault(line, "expected at least one atom, found `{ }`"));
    }
    Ok((parsed, items))
}

fn ground_literals(items: &[Item], line: usize) -> Result<Vec<Literal>, ContractError> {
    items
        .iter()
        .map(|item| {
            let atom = ground_atom(item, line)?;
            Ok(if item.negated {
                Literal::not(atom)
            } else {
                Literal::holds(atom)
            })
        })
        .collect()
}

/// One braced group of a claim, parsed once as the body of a constraint:
/// `:- text`, its terminator on a line of its own so that a trailing comment
/// cannot swallow it. Its syntax must be exactly one statement, read before
/// lowering, since lowering merges equal statements: `a. :- a` is two.
struct Group {
    parse: themelios_syntax::parse::Parse<themelios_syntax::ast::Program>,
}

impl Group {
    /// The group of `text`; `None` when clingo would not read it as one body.
    fn parse(text: &str) -> Option<Self> {
        let parse = parse_str(&format!(":- {text}\n."), Dialect::Clingo).ok()?;
        (!parse.has_errors() && parse.tree().statements().count() == 1).then_some(Self { parse })
    }

    /// `read` applied to the lowered rule; `None` when lowering refuses it.
    fn lowered<T>(&self, read: impl FnOnce(&Rule) -> T) -> Option<T> {
        let raised = raise(&self.parse);
        if !raised.diagnostics().is_empty() {
            return None;
        }
        let mut statements = raised.program().statements();
        let (Some(statement), None) = (statements.next(), statements.next()) else {
            return None;
        };
        let Statement::Rule(rule) = statement.get() else {
            return None;
        };
        Some(read(rule))
    }

    /// The literals of the group, read as clingo reads a body.
    fn items(&self, text: &str, line: usize) -> Result<Vec<Item>, ContractError> {
        self.lowered(|rule| literals(rule, line))
            .ok_or_else(|| fault(line, format!("expected literals, found `{}`", text.trim())))?
    }

    /// Whether the group holds a `;` token. One in a string or a comment is
    /// no token; one in parentheses is a pool, which no query admits either
    /// (elenctic: "not one literal"), so every `;` token is refused here.
    fn separated_by_semicolon(&self) -> bool {
        self.tokens()
            .any(|token| token.kind() == SyntaxKind::SEMICOLON)
    }

    /// The named variables in order of first occurrence; `_` is refused.
    fn variable_order(&self, line: usize) -> Result<BTreeMap<String, usize>, ContractError> {
        let mut order = BTreeMap::new();
        for token in self.tokens() {
            match token.kind() {
                SyntaxKind::ANONYMOUS => {
                    return Err(fault(
                        line,
                        "anonymous variable in a query: name the variable",
                    ));
                }
                SyntaxKind::VARIABLE => {
                    let next = order.len();
                    order.entry(token.text().to_owned()).or_insert(next);
                }
                _ => {}
            }
        }
        Ok(order)
    }

    fn tokens(&self) -> impl Iterator<Item = themelios_syntax::tree::SyntaxToken> {
        self.parse
            .syntax()
            .descendants_with_tokens()
            .filter_map(themelios_syntax::tree::NodeOrToken::into_token)
    }
}

/// One literal of a group: `not` or none, the atom's sign, name and terms.
struct Item {
    negated: bool,
    sign: AtomSign,
    name: String,
    arguments: Vec<Term>,
}

/// The literals of a comma-separated group, read as clingo reads a body;
/// none for an empty group.
fn items(text: &str, line: usize) -> Result<Vec<Item>, ContractError> {
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    Group::parse(text)
        .ok_or_else(|| fault(line, format!("expected literals, found `{}`", text.trim())))?
        .items(text, line)
}

/// The literals of a lowered body.
fn literals(rule: &Rule, line: usize) -> Result<Vec<Item>, ContractError> {
    rule.body()
        .get()
        .elements()
        .map(|element| {
            let BodyElement::Literal(literal) = element.get() else {
                return Err(fault(line, "expected a literal"));
            };
            let negated = match literal.negation {
                DefaultNegation::None => false,
                DefaultNegation::Not => true,
                DefaultNegation::NotNot => return Err(fault(line, "`not not` is no literal")),
            };
            let LiteralInner::Atom(atom) = &literal.inner else {
                return Err(fault(line, "expected a literal"));
            };
            let atom = atom.get();
            let Arguments::Single(arguments) = &atom.arguments else {
                return Err(fault(line, "a pool is not one literal"));
            };
            Ok(Item {
                negated,
                sign: atom.sign,
                name: atom.name.as_str().to_owned(),
                arguments: arguments.clone(),
            })
        })
        .collect()
}

fn predicate(item: &Item, line: usize) -> Result<Predicate, ContractError> {
    let sign = match item.sign {
        AtomSign::Positive => Sign::Positive,
        AtomSign::Negative => Sign::Negative,
    };
    Predicate::with_sign(item.name.clone(), item.arguments.len(), sign)
        .map_err(|error| fault(line, format!("{error:?}")))
}

fn ground_atom(item: &Item, line: usize) -> Result<Atom, ContractError> {
    let values = item
        .arguments
        .iter()
        .map(|term| contract_value(term).map_err(|error| fault(line, error.to_string())))
        .collect::<Result<Vec<_>, _>>()?;
    Atom::new(predicate(item, line)?, values).map_err(|error| fault(line, format!("{error:?}")))
}

/// One literal of a query with variables, as a pattern part.
fn part(item: &Item, order: &BTreeMap<String, usize>, line: usize) -> Result<Part, ContractError> {
    let arguments = item
        .arguments
        .iter()
        .map(|term| {
            let mut nodes = Vec::new();
            pattern_nodes(term, order, &mut nodes, line)?;
            Ok(nodes)
        })
        .collect::<Result<Vec<_>, ContractError>>()?;
    let pattern = Pattern::new(predicate(item, line)?, arguments)
        .map_err(|error| fault(line, error.to_string()))?;
    Ok(if item.negated {
        Part::not(pattern)
    } else {
        Part::holds(pattern)
    })
}

/// The parts of a query with variables, refusing a variable bound by no
/// part without `not`.
fn parts(
    items: &[Item],
    order: &BTreeMap<String, usize>,
    line: usize,
) -> Result<Vec<Part>, ContractError> {
    let parts = items
        .iter()
        .map(|item| part(item, order, line))
        .collect::<Result<Vec<_>, ContractError>>()?;
    let bound: BTreeSet<&String> = items
        .iter()
        .filter(|item| !item.negated)
        .flat_map(|item| item.arguments.iter())
        .flat_map(Term::subterms)
        .filter_map(|term| match term {
            Term::Variable(Variable::Named(name)) => {
                order.keys().find(|known| known.as_str() == name.as_str())
            }
            _ => None,
        })
        .collect();
    if let Some(unbound) = order.keys().find(|name| !bound.contains(name)) {
        return Err(fault(
            line,
            format!("variable `{unbound}` occurs only under `not`"),
        ));
    }
    Ok(parts)
}

/// The refusal of a non-ground term that is no function, tuple or variable.
fn no_one_value(line: usize) -> ContractError {
    fault(
        line,
        "arithmetic with a variable, a pool, an interval or an external call has no one value",
    )
}

/// A term's preorder pattern nodes: ground subterms evaluated, variables
/// numbered, functions and tuples kept. Recursion is bounded by the parser's
/// nesting limit.
fn pattern_nodes(
    term: &Term,
    order: &BTreeMap<String, usize>,
    nodes: &mut Vec<PatternNode>,
    line: usize,
) -> Result<(), ContractError> {
    if term.is_ground() {
        let value = contract_value(term).map_err(|error| fault(line, error.to_string()))?;
        nodes.extend(value.preorder().iter().cloned().map(PatternNode::Value));
        return Ok(());
    }
    let (head, arguments) = match term {
        Term::Variable(Variable::Named(name)) => {
            let number = order
                .get(name.as_str())
                .ok_or_else(|| fault(line, format!("unread variable `{}`", name.as_str())))?;
            nodes.push(PatternNode::Variable(*number));
            return Ok(());
        }
        Term::Tuple(items) => (ValueNode::Tuple { arity: items.len() }, items.as_slice()),
        _ => function_head(term).ok_or_else(|| no_one_value(line))?,
    };
    nodes.push(PatternNode::Value(head));
    arguments
        .iter()
        .try_for_each(|argument| pattern_nodes(argument, order, nodes, line))
}

/// The function node and arguments of a function, or of `-` before one.
fn function_head(term: &Term) -> Option<(ValueNode, &[Term])> {
    let (sign, function) = match term {
        Term::UnaryOperation {
            operator: UnaryOp::Negate,
            argument,
        } => (Sign::Negative, argument.as_ref()),
        _ => (Sign::Positive, term),
    };
    let Term::Function { name, arguments } = function else {
        return None;
    };
    let head = ValueNode::Function {
        name: name.as_str().to_owned(),
        sign,
        arity: arguments.len(),
    };
    Some((head, arguments.as_slice()))
}

/// `{ t, … }` for one variable, `{ (t1, t2), … }` for several.
fn read_bindings(
    text: &str,
    width: usize,
    line: usize,
) -> Result<BTreeSet<Vec<Value>>, ContractError> {
    if text.trim().is_empty() {
        return Ok(BTreeSet::new());
    }
    let unreadable = || {
        fault(
            line,
            format!("expected a set of terms, found `{}`", text.trim()),
        )
    };
    // `(t,)` is a one-element tuple even when `t` is itself a tuple.
    let items = items(&format!("bindings(({text},))"), line).map_err(|_| unreadable())?;
    let [item] = items.as_slice() else {
        return Err(unreadable());
    };
    let [term] = item.arguments.as_slice() else {
        return Err(unreadable());
    };
    let tuple = contract_value(term).map_err(|_| unreadable())?;
    children(&tuple)
        .ok_or_else(unreadable)?
        .into_iter()
        .map(|binding| {
            if width == 1 {
                return Ok(vec![binding]);
            }
            match children(&binding) {
                Some(values) if values.len() == width => Ok(values),
                _ => Err(fault(
                    line,
                    format!(
                        "expected bindings of {width} terms, found `{}`",
                        text.trim()
                    ),
                )),
            }
        })
        .collect()
}

/// The elements of a tuple value; `None` for any other value.
fn children(value: &Value) -> Option<Vec<Value>> {
    let nodes = value.preorder();
    let (ValueNode::Tuple { arity }, mut rest) = nodes.split_first()? else {
        return None;
    };
    let mut found = Vec::with_capacity(*arity);
    for _ in 0..*arity {
        let length = extent(rest)?;
        found.push(Value::from_nodes(rest[..length].to_vec(), ValueLimits::default()).ok()?);
        rest = &rest[length..];
    }
    Some(found)
}

/// The number of nodes of the first whole term in a preorder.
fn extent(nodes: &[ValueNode]) -> Option<usize> {
    let mut open = 1usize;
    for (index, node) in nodes.iter().enumerate() {
        let arity = match node {
            ValueNode::Function { arity, .. } | ValueNode::Tuple { arity } => *arity,
            _ => 0,
        };
        open = open - 1 + arity;
        if open == 0 {
            return Some(index + 1);
        }
    }
    None
}

/// elenctic's preconditions on the claims together.
fn wellformed(claims: &[Claim]) -> Result<(), ContractError> {
    one_expectation(claims)?;
    let counts = consistent_claims(claims)?;
    optimal_within_all(claims, &counts)
}

/// elenctic requires some `@expect`, of any scenario, and at most one
/// without assumptions.
fn one_expectation(claims: &[Claim]) -> Result<(), ContractError> {
    let expects = |claim: &&Claim| matches!(claim.reading, Reading::Expect { .. });
    if !claims.iter().any(|claim| expects(&claim)) {
        return Err(fault(0, "missing `@expect`"));
    }
    let unassumed: Vec<&Claim> = claims
        .iter()
        .filter(|claim| claim.scenario.is_empty())
        .filter(expects)
        .collect();
    if let [_, again, ..] = unassumed.as_slice() {
        return Err(fault(again.line, "`@expect` given more than once"));
    }
    Ok(())
}

/// Each claim agrees with its scenario's `@expect`, and each scenario and
/// range has at most one `@count`; the counts, by scenario and range.
fn consistent_claims(
    claims: &[Claim],
) -> Result<BTreeMap<(&[Assumption], Range), u64>, ContractError> {
    let expecting = |satisfiable: bool| -> BTreeSet<&[Assumption]> {
        claims
            .iter()
            .filter(|claim| claim.reading == Reading::Expect { satisfiable })
            .map(|claim| claim.scenario.as_slice())
            .collect()
    };
    let (unsat, sat) = (expecting(false), expecting(true));
    let mut counts = BTreeMap::new();
    for claim in claims {
        let scenario = claim.scenario.as_slice();
        agrees_with_expectation(claim, unsat.contains(scenario), sat.contains(scenario))?;
        if let Reading::Count { count, range } = claim.reading
            && counts.insert((scenario, range), count).is_some()
        {
            return Err(fault(claim.line, "`@count` given more than once"));
        }
    }
    Ok(counts)
}

/// Under `@expect unsat` only `@expect` and `@count 0` are admitted; under
/// `@expect sat`, `@count 0` is refused.
fn agrees_with_expectation(claim: &Claim, unsat: bool, sat: bool) -> Result<(), ContractError> {
    let denies = matches!(claim.reading, Reading::Count { count: 0, .. });
    let admitted = denies || matches!(claim.reading, Reading::Expect { .. });
    if unsat && !admitted {
        return Err(fault(claim.line, "answer-set claim under `@expect unsat`"));
    }
    if sat && denies {
        return Err(fault(claim.line, "`@count 0` contradicts `@expect sat`"));
    }
    Ok(())
}

/// No `@count optimal` exceeds its scenario's `@count`.
fn optimal_within_all(
    claims: &[Claim],
    counts: &BTreeMap<(&[Assumption], Range), u64>,
) -> Result<(), ContractError> {
    for claim in claims {
        if let Reading::Count {
            count,
            range: Range::Optimal,
        } = claim.reading
            && let Some(all) = counts.get(&(claim.scenario.as_slice(), Range::All))
            && count > *all
        {
            return Err(fault(
                claim.line,
                format!("`@count optimal {count}` exceeds `@count {all}`"),
            ));
        }
    }
    Ok(())
}

/// The value of a closed contract term, as elenctic 1.1.0 reads one: integer
/// arithmetic is clingo's, on 32 bits and wrapping on overflow, where program
/// admission refuses overflow. A negative exponent gives 0; division or
/// modulo by zero, or of the least integer by -1, has no value. Everything
/// else is [`closed_value`]'s, which also refuses what this leaves unfolded.
///
/// Work and space are linear in the term's nodes.
fn contract_value(term: &Term) -> Result<Value, zetesis_themelios::ClosedTermError> {
    let folded = term.clone().fold(|parts| {
        wrapped(&parts).map_or_else(
            || Term::from(parts),
            |value| Term::Symbolic(Symbol::Number(value)),
        )
    });
    closed_value(&folded)
}

fn number(term: &Term) -> Option<i32> {
    match term {
        Term::Symbolic(Symbol::Number(number)) => Some(*number),
        _ => None,
    }
}

/// The number an operation on numbers folds to, with clingo's 32-bit
/// arithmetic; `None` for any other part or an operation without a value.
fn wrapped(parts: &TermParts<Term>) -> Option<i32> {
    match parts {
        TermParts::UnaryOperation { operator, argument } => {
            number(argument).map(|operand| unary(*operator, operand))
        }
        TermParts::Absolute(inner) => number(inner).map(i32::wrapping_abs),
        TermParts::BinaryOperation {
            operator,
            left,
            right,
        } => wrapping(*operator, number(left)?, number(right)?),
        _ => None,
    }
}

/// clingo's 32-bit result of a unary operation.
fn unary(operator: UnaryOp, operand: i32) -> i32 {
    match operator {
        UnaryOp::Negate => operand.wrapping_neg(),
        UnaryOp::BitwiseNot => !operand,
    }
}

/// clingo's 32-bit result of an integer operation, `None` where it has none.
fn wrapping(operator: BinaryOp, left: i32, right: i32) -> Option<i32> {
    match operator {
        BinaryOp::Add => Some(left.wrapping_add(right)),
        BinaryOp::Sub => Some(left.wrapping_sub(right)),
        BinaryOp::Mul => Some(left.wrapping_mul(right)),
        BinaryOp::Div => left.checked_div(right),
        BinaryOp::Mod => left.checked_rem(right),
        BinaryOp::Pow => {
            Some(u32::try_from(right).map_or(0, |exponent| left.wrapping_pow(exponent)))
        }
        BinaryOp::BitAnd => Some(left & right),
        BinaryOp::BitOr => Some(left | right),
        BinaryOp::BitXor => Some(left ^ right),
    }
}
