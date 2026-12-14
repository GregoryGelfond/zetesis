//! Explicit scope checks for finite aggregate equality binders and consumers.
//!
//! The central question is whether a compiled literal *reads* an outer slot:
//! names it as a term, as an expression input or as a binder's target. Each
//! literal kind answers it in its own small function below. Every answer is
//! charged to the term-work budget as its parts are inspected, and a scan over
//! a sequence stops at its first read unless its documentation says that it
//! visits every item.

use crate::formula_conditional_ir::{
    Alternative, ConditionalIr, Consequent, ConsequentOperand, GuardAlternative,
};
use crate::formula_guard::Guard;
use crate::formula_pattern::PatternAtom;
use crate::formula_support::components::{Pattern as AtomPattern, Term};
use themelios_program::program::{
    Aggregate, AggregateFunction, Arguments, Body, BodyElement, DefaultNegation, FunctionAggregate,
    Literal, LiteralInner, Relation,
};
use themelios_program::term::{Term as SourceTerm, Variable};
use zetesis_core::TemplateTerm;

use crate::diagnostic::unsupported;
use crate::formula_ir::{
    AggregateElementIr, AggregateGuard, AggregateIr, AggregateKey, AnonymousWitnesses, Compiler,
    Expression, LiteralIr, Operation, Variables,
};
use crate::{ExpansionResource, FormulaFailure, ProfileFeature};

/// The terms of `literal`: an atom's arguments, of every pooled alternative,
/// or a comparison's operands.
fn literal_terms(literal: &Literal) -> Vec<&SourceTerm> {
    match &literal.inner {
        LiteralInner::Atom(atom) => match &atom.get().arguments {
            Arguments::Single(terms) => terms.iter().collect(),
            Arguments::Pooled(tuples) => tuples.iter().flatten().collect(),
        },
        LiteralInner::Comparison(comparison) => {
            let comparison = comparison.get();
            std::iter::once(comparison.first())
                .chain(comparison.steps().map(|(_, term)| term))
                .collect()
        }
        LiteralInner::True | LiteralInner::False => Vec::new(),
    }
}

/// Whether `reads` holds of some item of `items`. Items are tried in order
/// and the first that holds ends the scan: later items are neither read nor
/// charged. A refusal from `reads` ends the scan with that refusal.
fn any<T>(
    items: impl IntoIterator<Item = T>,
    mut reads: impl FnMut(T) -> Result<bool, FormulaFailure>,
) -> Result<bool, FormulaFailure> {
    for item in items {
        if reads(item)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether `reads` holds of some item of `items`, after trying it on every
/// item: unlike [`any`], a hit does not end the scan, so every item is read
/// and charged. A refusal from `reads` ends the scan with that refusal.
fn any_of_all<T>(
    items: impl IntoIterator<Item = T>,
    mut reads: impl FnMut(T) -> Result<bool, FormulaFailure>,
) -> Result<bool, FormulaFailure> {
    let mut found = false;
    for item in items {
        found |= reads(item)?;
    }
    Ok(found)
}

/// The slot that `literal` names as a value target, and the two runs of
/// expressions it reads as value operands, in the order they are read.
///
/// Only comparisons, scalar bindings and ranges have value operands. Every
/// other kind has none: atoms read through their patterns or witnesses, a
/// guard through its comparisons, and conditionals and aggregates through
/// their local scopes, each by its own function.
fn value_operands(literal: &LiteralIr) -> (Option<usize>, &[Expression], &[Expression]) {
    use std::slice::from_ref;
    match literal {
        LiteralIr::Compare(comparison) | LiteralIr::ArgumentCheck(comparison) => (
            None,
            from_ref(comparison.left()),
            from_ref(comparison.right()),
        ),
        LiteralIr::TupleCompare(left, _, right) => (None, left, right),
        LiteralIr::Bind { target, value } => (Some(*target), from_ref(value), &[]),
        LiteralIr::Range {
            target,
            lower,
            upper,
            ..
        } => (Some(*target), from_ref(lower), from_ref(upper)),
        LiteralIr::Atom(..)
        | LiteralIr::PatternAtom(_)
        | LiteralIr::AnonymousAtom(..)
        | LiteralIr::Guard(_)
        | LiteralIr::HeadGuard(_)
        | LiteralIr::Conditional(_)
        | LiteralIr::Aggregate(_) => (None, &[], &[]),
    }
}

/// Whether an outer literal consumes the completed values of an aggregate
/// proposal when it reads them, rather than being refused for the read.
///
/// Negative gates read completed values without binding or pruning possible
/// rows in the join; one that support completion decides omits its row after
/// it. Grounding retains the original polarity of the others, including the
/// existential witnesses formula. Range generators follow the checked plan; a
/// previously bound range target remains a completed-row membership test.
/// Universal conditions seed their local joins with this complete outer
/// frame. Their implications and consequent alternatives remain formulas,
/// never support-row filters.
///
/// Another aggregate may read a target only after the checked plan completes
/// its inputs. Such a dependency is still a value consumer for the
/// objective-observer admission contract. A nonbinding aggregate reads guards,
/// element keys and element conditions from the complete proposal row, with
/// independently scoped local witnesses. Its comparison and default negation
/// remain original formula operations; the guard neither generates values nor
/// filters support.
///
/// Positive atoms and patterns keep their established restriction: they are
/// refused if they read a proposal value.
fn consumes_completed_values(literal: &LiteralIr) -> bool {
    match literal {
        LiteralIr::Atom(DefaultNegation::Not | DefaultNegation::NotNot, _)
        | LiteralIr::AnonymousAtom(DefaultNegation::Not | DefaultNegation::NotNot, _)
        | LiteralIr::Compare(_)
        | LiteralIr::ArgumentCheck(_)
        | LiteralIr::TupleCompare(..)
        | LiteralIr::Guard(_)
        | LiteralIr::HeadGuard(_)
        | LiteralIr::Bind { .. }
        | LiteralIr::Range { .. }
        | LiteralIr::Conditional(_)
        | LiteralIr::Aggregate(_) => true,
        LiteralIr::Atom(DefaultNegation::None, _)
        | LiteralIr::AnonymousAtom(DefaultNegation::None, _)
        | LiteralIr::PatternAtom(_) => false,
    }
}

/// Whether `literal` is a positive witness pattern of the join: it matches
/// rows rather than reading values from them.
fn is_witness_pattern(literal: &LiteralIr) -> bool {
    match literal {
        LiteralIr::Atom(DefaultNegation::None, _) | LiteralIr::PatternAtom(_) => true,
        LiteralIr::Atom(DefaultNegation::Not | DefaultNegation::NotNot, _)
        | LiteralIr::AnonymousAtom(..)
        | LiteralIr::Compare(_)
        | LiteralIr::ArgumentCheck(_)
        | LiteralIr::TupleCompare(..)
        | LiteralIr::Guard(_)
        | LiteralIr::HeadGuard(_)
        | LiteralIr::Bind { .. }
        | LiteralIr::Range { .. }
        | LiteralIr::Conditional(_)
        | LiteralIr::Aggregate(_) => false,
    }
}

impl Compiler<'_> {
    /// Whether an element of `aggregate`, in its tuple or its condition,
    /// names the variable `name`.
    ///
    /// Cost: one unit of term work for each subterm visited, charged before
    /// it is read.
    fn aggregate_reads(
        &mut self,
        aggregate: &FunctionAggregate,
        name: &str,
    ) -> Result<bool, FormulaFailure> {
        for element in aggregate.elements() {
            let element = element.get();
            let condition = element
                .condition()
                .literals()
                .flat_map(|literal| literal_terms(literal.get()));
            for subterm in element
                .terms()
                .chain(condition)
                .flat_map(SourceTerm::subterms)
            {
                self.budget
                    .charge(ExpansionResource::TermWork, 1, self.location)?;
                if matches!(subterm, SourceTerm::Variable(Variable::Named(named)) if named.as_str() == name)
                {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// For each aggregate element of `source`, in order, the slot that its
    /// equality assigns, or `None` when it assigns none; each assigned slot
    /// becomes safe in `variables`. `guards` holds one guard list per
    /// aggregate element.
    ///
    /// Refuses an assignment by a function outside the profile or to an
    /// anonymous variable. Cost: that of [`Self::aggregate_reads`] for each
    /// candidate assignment.
    pub(super) fn assignment_targets(
        &mut self,
        source: &Body,
        guards: &[Vec<AggregateGuard>],
        variables: &mut Variables,
    ) -> Result<Vec<Option<usize>>, FormulaFailure> {
        let mut result = Vec::new();
        for (element, guards) in source
            .elements()
            .filter(|element| matches!(element.get(), BodyElement::Aggregate { .. }))
            .zip(guards)
        {
            result.push(self.assignment_target(element.get(), guards, variables)?);
        }
        Ok(result)
    }

    /// The slot that the aggregate `element` assigns: the variable of its
    /// one equality guard, when that variable is not yet safe, the aggregate
    /// is positive and its elements do not read the variable. The slot is
    /// marked safe in `variables`.
    fn assignment_target(
        &mut self,
        element: &BodyElement,
        guards: &[AggregateGuard],
        variables: &mut Variables,
    ) -> Result<Option<usize>, FormulaFailure> {
        let [guard] = guards else {
            return Ok(None);
        };
        let [Operation::Variable(target)] = guard.bound.nodes.as_slice() else {
            return Ok(None);
        };
        if guard.relation != Relation::Eq || variables.safe.contains(target) {
            return Ok(None);
        }
        let BodyElement::Aggregate {
            negation: DefaultNegation::None,
            aggregate: Aggregate::Function(aggregate),
        } = element
        else {
            return Ok(None);
        };
        let name = variables.name_of(*target);
        if !matches!(
            aggregate.function(),
            AggregateFunction::Count
                | AggregateFunction::Sum
                | AggregateFunction::SumPlus
                | AggregateFunction::Min
                | AggregateFunction::Max
        ) || name.is_none()
        {
            return Err(unsupported(ProfileFeature::AggregateAssignment, self.location).into());
        }
        // An aggregate cannot give a variable the value that its own
        // elements read. Such an equality is a test, and another element
        // of the body must bind the variable; which element is written
        // first does not matter.
        if let Some(name) = name
            && self.aggregate_reads(aggregate, name)?
        {
            return Ok(None);
        }
        variables.safe.insert(*target);
        Ok(Some(*target))
    }

    /// Refuses an aggregate whose element reads the slot it assigns: the
    /// value would depend on itself. Cost: that of [`Self::elements_use`].
    pub(super) fn assignment_scope(
        &mut self,
        aggregate: &AggregateIr,
    ) -> Result<(), FormulaFailure> {
        let Some(target) = aggregate.binding else {
            return Ok(());
        };
        if self.elements_use(&aggregate.elements, target)? {
            return Err(FormulaFailure::UnsafeVariable {
                variable: target,
                location: self.location,
            });
        }
        Ok(())
    }

    /// Whether some outer literal or head bound consumes the value of an
    /// aggregate proposal. `aggregate_values` marks, for each body slot,
    /// whether it holds such a value or one derived from it.
    ///
    /// Refuses a read by an outer literal that may not consume completed
    /// values. Cost: one unit per slot, and for each marked slot that of
    /// [`Self::target_consumed`].
    pub(super) fn assignment_context(
        &mut self,
        body: &[LiteralIr],
        choice_guards: &[AggregateGuard],
        aggregate_values: &[bool],
    ) -> Result<bool, FormulaFailure> {
        let mut consumed = false;
        for (target, dependent) in aggregate_values.iter().enumerate() {
            self.scope_work(1)?;
            if *dependent {
                consumed |= self.target_consumed(body, choice_guards, target)?;
            }
        }
        Ok(consumed)
    }

    /// Whether a head bound or an outer literal consumes the proposal value
    /// in `target`. Every bound and every literal is visited, so a forbidden
    /// read is refused even when a consuming read precedes it.
    ///
    /// A head bound consumes the completed proposal row. The original
    /// aggregate equality still guards the entire choice; neither a proposal
    /// nor its cardinality establishes support. Outer body consumers share one
    /// contract across all heads: consume completed proposal values while
    /// retaining the original equality and body activation. Local element
    /// scopes are compiled separately from this completed outer frame.
    fn target_consumed(
        &mut self,
        body: &[LiteralIr],
        choice_guards: &[AggregateGuard],
        target: usize,
    ) -> Result<bool, FormulaFailure> {
        let bound = any_of_all(choice_guards, |guard| {
            self.expression_uses(&guard.bound, target)
        })?;
        let read = any_of_all(body, |literal| self.outer_consumes(literal, target))?;
        Ok(bound || read)
    }

    /// Whether the outer `literal` consumes the proposal value in `target`.
    /// The aggregate that supplies `target` is skipped: its own equality
    /// guard supplies the value, and scope checks forbid reading it inside
    /// its own elements. Other consumers keep their established restrictions:
    /// such a literal is refused if it reads `target`.
    ///
    /// Cost: one unit, and that of [`Self::literal_uses`] unless skipped.
    fn outer_consumes(
        &mut self,
        literal: &LiteralIr,
        target: usize,
    ) -> Result<bool, FormulaFailure> {
        self.scope_work(1)?;
        if let LiteralIr::Aggregate(own) = literal
            && own.binding == Some(target)
        {
            return Ok(false);
        }
        if consumes_completed_values(literal) {
            self.literal_uses(literal, target)
        } else {
            self.refuse_read(literal, target)
        }
    }

    /// Refuses `literal` if it reads `target`; otherwise it consumes nothing.
    /// Cost: that of [`Self::literal_uses`].
    fn refuse_read(&mut self, literal: &LiteralIr, target: usize) -> Result<bool, FormulaFailure> {
        if self.literal_uses(literal, target)? {
            return Err(unsupported(ProfileFeature::AggregateAssignment, self.location).into());
        }
        Ok(false)
    }

    /// Summarize the normal rule after its complete body and head plan.
    /// Every non-generated outer read outside the positive witness patterns
    /// participates. This includes all generator expressions, so transitive
    /// scalar/aggregate inputs are covered without a second dependency graph.
    /// Positive matching and prefix errors still run for every base row.
    /// Rich heads and unplanned scopes retain their existing traversal.
    ///
    /// Cost: that of [`Self::inputs_where`] over [`Self::continuation_uses`].
    pub(super) fn continuation_inputs(
        &mut self,
        body: &[LiteralIr],
        head: &crate::formula_ir::HeadIr,
        variables: usize,
        plan: &crate::formula_assignment_plan::Plan,
    ) -> Result<Option<Vec<usize>>, FormulaFailure> {
        let crate::formula_ir::HeadIr::Normal(Some(head)) = head else {
            return Ok(None);
        };
        self.inputs_where(variables, |compiler, variable| {
            compiler.continuation_uses(body, *head, plan, variable)
        })
        .map(Some)
    }

    /// Whether the continuation of a normal rule reads `variable`: its head
    /// or a body literal other than a positive witness pattern does, and no
    /// plan step produces it.
    ///
    /// Cost: one unit per plan step, that of [`Self::pattern_uses`] for the
    /// head, and that of [`Self::continuation_literal_uses`] for each body
    /// literal scanned.
    fn continuation_uses(
        &mut self,
        body: &[LiteralIr],
        head: AtomPattern,
        plan: &crate::formula_assignment_plan::Plan,
        variable: usize,
    ) -> Result<bool, FormulaFailure> {
        self.scope_work(plan.steps.len())?;
        if plan.steps.iter().any(|step| step.produced == variable) {
            return Ok(false);
        }
        if self.pattern_uses(head, variable)? {
            return Ok(true);
        }
        any(body, |literal| {
            self.continuation_literal_uses(literal, variable)
        })
    }

    /// Whether the body `literal` of a continuation reads `variable`. A
    /// positive atom is a witness pattern that matches rows, not a read.
    ///
    /// Cost: one unit, and that of [`Self::literal_uses`] for a read.
    fn continuation_literal_uses(
        &mut self,
        literal: &LiteralIr,
        variable: usize,
    ) -> Result<bool, FormulaFailure> {
        self.scope_work(1)?;
        if is_witness_pattern(literal) {
            return Ok(false);
        }
        self.literal_uses(literal, variable)
    }

    /// Retain only inherited reads that determine an assignment's complete
    /// tuple and eligibility family. This uses the same scope analysis as the
    /// proposal scheduler, before synthetic head slots exist. Two charged
    /// scans reserve the exact summary size, once per source aggregate.
    ///
    /// Cost: that of [`Self::inputs_where`] over [`Self::family_uses`]; none
    /// for an aggregate that assigns nothing.
    pub(super) fn assignment_family_inputs(
        &mut self,
        aggregate: &AggregateIr,
        variables: usize,
    ) -> Result<Vec<usize>, FormulaFailure> {
        if aggregate.binding.is_none() {
            return Ok(Vec::new());
        }
        self.inputs_where(variables, |compiler, variable| {
            compiler.family_uses(aggregate, variable)
        })
    }

    /// The slots below `variables` for which `uses` holds, in increasing
    /// order. A first scan counts them and charges their storage,
    /// `size_of::<usize>()` scalar bytes each; a second scan collects them.
    /// Each scan pays the work that `uses` charges for every slot.
    fn inputs_where(
        &mut self,
        variables: usize,
        mut uses: impl FnMut(&mut Self, usize) -> Result<bool, FormulaFailure>,
    ) -> Result<Vec<usize>, FormulaFailure> {
        let mut count = 0;
        for variable in 0..variables {
            count += usize::from(uses(self, variable)?);
        }
        self.budget.charge(
            ExpansionResource::ScalarBytes,
            count as u128 * std::mem::size_of::<usize>() as u128,
            self.location,
        )?;
        let mut inputs = Vec::with_capacity(count);
        for variable in 0..variables {
            if uses(self, variable)? {
                inputs.push(variable);
            }
        }
        Ok(inputs)
    }

    /// Whether an element of `aggregate` reads `variable`.
    ///
    /// Cost: one unit, and that of [`Self::elements_use`].
    fn family_uses(
        &mut self,
        aggregate: &AggregateIr,
        variable: usize,
    ) -> Result<bool, FormulaFailure> {
        self.scope_work(1)?;
        self.elements_use(&aggregate.elements, variable)
    }

    /// Charges `count` units of term work.
    pub(super) fn scope_work(&mut self, count: usize) -> Result<(), FormulaFailure> {
        self.budget
            .charge(ExpansionResource::TermWork, count as u128, self.location)?;
        Ok(())
    }

    /// Whether `expression` reads `variable`. Cost: one unit per node.
    pub(super) fn expression_uses(
        &mut self,
        expression: &Expression,
        variable: usize,
    ) -> Result<bool, FormulaFailure> {
        self.scope_work(expression.nodes.len())?;
        Ok(expression.inputs().any(|input| input == variable))
    }

    /// Whether some expression of `expressions` reads `variable`; the scan
    /// stops at the first that does. Cost: that of [`Self::expression_uses`]
    /// for each expression scanned.
    fn any_expression_uses<'e>(
        &mut self,
        expressions: impl IntoIterator<Item = &'e Expression>,
        variable: usize,
    ) -> Result<bool, FormulaFailure> {
        any(expressions, |expression| {
            self.expression_uses(expression, variable)
        })
    }

    /// Whether some literal of `literals` reads `variable`; the scan stops at
    /// the first that does. Cost: that of [`Self::literal_uses`] for each
    /// literal scanned.
    fn any_literal_uses(
        &mut self,
        literals: &[LiteralIr],
        variable: usize,
    ) -> Result<bool, FormulaFailure> {
        any(literals, |literal| self.literal_uses(literal, variable))
    }

    /// Whether the atom pattern `atom` names `variable` as an argument.
    /// Cost: one unit per argument.
    fn pattern_uses(&mut self, atom: AtomPattern, variable: usize) -> Result<bool, FormulaFailure> {
        let atom = self
            .source
            .pattern_ref(atom, self.limits, self.counters, self.location)?;
        self.budget.charge(
            ExpansionResource::TermWork,
            atom.terms().len() as u128,
            self.location,
        )?;
        Ok(atom
            .terms()
            .iter()
            .any(|term| matches!(term, TemplateTerm::Variable(slot) if slot == variable)))
    }

    /// Whether the structural pattern `pattern` names `variable` in a slot.
    /// Cost: one unit per pattern node.
    fn pattern_atom_uses(
        &mut self,
        pattern: &PatternAtom,
        variable: usize,
    ) -> Result<bool, FormulaFailure> {
        let flat =
            self.source
                .pattern_ref(pattern.atom, self.limits, self.counters, self.location)?;
        let pattern = pattern.bind(flat);
        self.budget.charge(
            ExpansionResource::TermWork,
            pattern.node_count() as u128,
            self.location,
        )?;
        Ok(pattern.slots().any(|slot| slot == variable))
    }

    /// Whether the anonymous witnesses of a negated literal read the outer
    /// `variable`. Slots from `inputs` on are the literal's private witness
    /// captures or belong to a later outer scope, and are never its reads.
    ///
    /// Cost: one unit per argument for plain arguments; for structured
    /// witnesses, that of [`Self::any_literal_uses`] over their bindings.
    fn anonymous_uses(
        &mut self,
        witnesses: &AnonymousWitnesses,
        variable: usize,
    ) -> Result<bool, FormulaFailure> {
        match witnesses {
            AnonymousWitnesses::Arguments { terms, .. } => {
                self.scope_work(terms.len())?;
                Ok(terms.contains(&Some(Term::Variable(variable))))
            }
            AnonymousWitnesses::Witnesses {
                bindings, inputs, ..
            } => Ok(variable < *inputs && self.any_literal_uses(bindings, variable)?),
        }
    }

    /// Whether some element of `elements` reads `variable`; the scan stops
    /// at the first that does. Cost: that of [`Self::element_uses`] for each
    /// element scanned.
    fn elements_use(
        &mut self,
        elements: &[AggregateElementIr],
        variable: usize,
    ) -> Result<bool, FormulaFailure> {
        any(elements, |element| self.element_uses(element, variable))
    }

    /// Whether the aggregate `element` reads the outer slot `variable` in
    /// its key or its condition.
    ///
    /// Callers supply an outer-frame slot. Element-local slots extend that
    /// frame, so matching an inherited index retains correlation without
    /// treating local witnesses or later synthetic head slots as inputs.
    ///
    /// Cost: one unit, that of [`Self::key_uses`], and that of
    /// [`Self::any_literal_uses`] over the condition unless the key reads it.
    pub(super) fn element_uses(
        &mut self,
        element: &AggregateElementIr,
        variable: usize,
    ) -> Result<bool, FormulaFailure> {
        self.scope_work(1)?;
        Ok(self.key_uses(&element.key, variable)?
            || self.any_literal_uses(&element.condition, variable)?)
    }

    /// Whether the element key `key` names `variable`. Cost: one unit per
    /// tuple term, or that of [`Self::pattern_uses`] for an atom key.
    fn key_uses(&mut self, key: &AggregateKey, variable: usize) -> Result<bool, FormulaFailure> {
        match key {
            AggregateKey::Tuple(terms) => {
                self.scope_work(terms.len())?;
                Ok(terms.contains(&Term::Variable(variable)))
            }
            AggregateKey::Atom(atom) => self.pattern_uses(*atom, variable),
        }
    }

    /// Whether the compiled `literal` reads the outer slot `variable`.
    ///
    /// Cost: one unit, and that of the reading function of its kind.
    fn literal_uses(
        &mut self,
        literal: &LiteralIr,
        variable: usize,
    ) -> Result<bool, FormulaFailure> {
        self.scope_work(1)?;
        match literal {
            LiteralIr::Atom(_, atom) => self.pattern_uses(*atom, variable),
            LiteralIr::PatternAtom(pattern) => self.pattern_atom_uses(pattern, variable),
            LiteralIr::AnonymousAtom(_, witnesses) => self.anonymous_uses(witnesses, variable),
            LiteralIr::Guard(guard) | LiteralIr::HeadGuard(guard) => {
                self.guard_uses(guard, variable)
            }
            LiteralIr::Conditional(conditional) => self.conditional_uses(conditional, variable),
            LiteralIr::Aggregate(aggregate) => self.aggregate_uses(aggregate, variable),
            LiteralIr::Compare(_)
            | LiteralIr::ArgumentCheck(_)
            | LiteralIr::TupleCompare(..)
            | LiteralIr::Bind { .. }
            | LiteralIr::Range { .. } => self.value_uses(literal, variable),
        }
    }

    /// Whether `literal` names `variable` as its value target or reads it in
    /// a value operand (see [`value_operands`]); operands are read in order
    /// up to the first that reads it. Cost: that of [`Self::any_expression_uses`].
    fn value_uses(&mut self, literal: &LiteralIr, variable: usize) -> Result<bool, FormulaFailure> {
        let (target, first, second) = value_operands(literal);
        Ok(target == Some(variable)
            || self.any_expression_uses(first.iter().chain(second), variable)?)
    }

    /// Whether a comparison of `guard` reads `variable`. Cost: that of
    /// [`Self::any_expression_uses`].
    fn guard_uses(&mut self, guard: &Guard, variable: usize) -> Result<bool, FormulaFailure> {
        self.any_expression_uses(guard.expressions(), variable)
    }

    /// Whether the conditional literal reads `variable` in its consequent or
    /// its condition. Cost: that of [`Self::consequent_uses`], and that of
    /// [`Self::any_literal_uses`] over the condition unless the consequent
    /// reads it.
    fn conditional_uses(
        &mut self,
        conditional: &ConditionalIr,
        variable: usize,
    ) -> Result<bool, FormulaFailure> {
        Ok(self.consequent_uses(&conditional.consequent, variable)?
            || self.any_literal_uses(&conditional.condition, variable)?)
    }

    /// Whether an aggregate literal reads `variable` in a guard bound or an
    /// element. Whether the aggregate supplies an output does not change its
    /// element reads. In particular, a comparison aggregate can consume
    /// another aggregate's completed proposal.
    ///
    /// Cost: that of [`Self::any_expression_uses`] over the bounds, and that
    /// of [`Self::elements_use`] unless a bound reads it.
    fn aggregate_uses(
        &mut self,
        aggregate: &AggregateIr,
        variable: usize,
    ) -> Result<bool, FormulaFailure> {
        Ok(
            self.any_expression_uses(aggregate.guards.iter().map(|guard| &guard.bound), variable)?
                || self.elements_use(&aggregate.elements, variable)?,
        )
    }

    /// Whether the consequent of a conditional reads `variable`. Every local
    /// alternative is visited before the enclosing condition scope is read,
    /// even after one reads it.
    ///
    /// Cost: that of every alternative or guard expression.
    fn consequent_uses(
        &mut self,
        consequent: &Consequent,
        variable: usize,
    ) -> Result<bool, FormulaFailure> {
        match consequent {
            Consequent::Atoms(_, alternatives) => any_of_all(alternatives, |alternative| {
                self.atom_alternative_uses(alternative, variable)
            }),
            Consequent::Guards(alternatives) => any_of_all(alternatives, |alternative| {
                self.guard_alternative_uses(alternative, variable)
            }),
            Consequent::Guard(guard) => self.all_guard_uses(guard, variable),
        }
    }

    /// Whether an atom alternative reads `variable` in its operand or its
    /// bindings. The operand and then every binding is visited.
    fn atom_alternative_uses(
        &mut self,
        alternative: &Alternative,
        variable: usize,
    ) -> Result<bool, FormulaFailure> {
        let operand = match &alternative.operand {
            ConsequentOperand::Atom(atom) => self.pattern_uses(*atom, variable)?,
            ConsequentOperand::Anonymous(witnesses) => self.anonymous_uses(witnesses, variable)?,
        };
        let bindings = any_of_all(&alternative.bindings, |literal| {
            self.literal_uses(literal, variable)
        })?;
        Ok(operand || bindings)
    }

    /// Whether a guard alternative reads `variable` in its guard or its
    /// bindings. Every guard expression and then every binding is visited.
    fn guard_alternative_uses(
        &mut self,
        alternative: &GuardAlternative,
        variable: usize,
    ) -> Result<bool, FormulaFailure> {
        let guard = self.all_guard_uses(&alternative.guard, variable)?;
        let bindings = any_of_all(&alternative.bindings, |literal| {
            self.literal_uses(literal, variable)
        })?;
        Ok(guard || bindings)
    }

    /// Whether a comparison of `guard` reads `variable`, after reading every
    /// expression of the guard.
    fn all_guard_uses(&mut self, guard: &Guard, variable: usize) -> Result<bool, FormulaFailure> {
        any_of_all(guard.expressions(), |expression| {
            self.expression_uses(expression, variable)
        })
    }
}
