//! Fact rows enter support by the same atom operation as a fact rule's head.
//!
//! A fact rule's one passing binding is the empty one, and its head pattern's
//! terms are all constants, so its head instantiation interns the pattern under
//! an empty assignment. A fact row interns the pattern of its predicate and its
//! admitted cells, under an empty assignment, through the same operation. No
//! join, plan, variant list or binding storage is built for it.

use zetesis_core::catalog::PredicateRef;
use zetesis_core::{PatternRef, TemplateTerm};

use super::relations::FactRows;
use super::{Computation, Counters, SourceAtom, Support, SupportAppend};
use crate::formula_binding::Binding;
use crate::formula_facts::{FactBlock, Item, Items, Row};
use crate::grounding_observer::Event;
use crate::{AdmissionFailure, FormulaFailure, FormulaLimits, ProgramSite};

/// One fact block's head: its predicate, read once, scratch for a row's
/// terms, and the empty assignment every row is interned under.
pub(crate) struct FactHead<'source> {
    predicate: PredicateRef<'source>,
    terms: Vec<TemplateTerm<'source>>,
    empty: Binding<'static>,
    /// The predicate authenticated, and the block's rows reserved, at once.
    prepared: Option<FactRows>,
}

impl<'source> FactHead<'source> {
    pub(crate) fn new(
        block: FactBlock<'_>,
        computation: &Computation<'_, 'source>,
        limits: &FormulaLimits,
        counters: &mut Counters,
        location: ProgramSite,
    ) -> Result<Self, FormulaFailure> {
        let predicate =
            computation.static_predicate(block.predicate(), limits, counters, location)?;
        let mut terms = Vec::new();
        terms
            .try_reserve_exact(block.arity())
            .map_err(|error| FormulaFailure::AtomAllocation { error, location })?;
        let empty = Binding::new(computation, limits, counters, location)?;
        Ok(Self {
            predicate,
            terms,
            empty,
            prepared: None,
        })
    }

    /// Authenticate the predicate and reserve `rows` atoms before the first
    /// row, so no row repeats either.
    pub(crate) fn prepare(
        &mut self,
        rows: usize,
        computation: &mut Computation<'_, 'source>,
        limits: &FormulaLimits,
        counters: &mut Counters,
        location: ProgramSite,
    ) -> Result<(), FormulaFailure> {
        self.prepared =
            Some(computation.prepare_facts(self.predicate, rows, limits, counters, location)?);
        Ok(())
    }

    /// End the prepared block, giving back room its found rows left.
    pub(crate) fn finish(
        &mut self,
        computation: &mut Computation<'_, 'source>,
        limits: &FormulaLimits,
        counters: &mut Counters,
        location: ProgramSite,
    ) -> Result<(), FormulaFailure> {
        match self.prepared.take() {
            Some(rows) => computation.finish_facts(rows, limits, counters, location),
            None => Ok(()),
        }
    }

    /// Intern `row`'s atom, as a fact rule's head is interned.
    pub(crate) fn atom(
        &mut self,
        row: Row<'_>,
        computation: &mut Computation<'_, 'source>,
        limits: &FormulaLimits,
        counters: &mut Counters,
    ) -> Result<SourceAtom, FormulaFailure> {
        let location = row.location();
        self.terms.clear();
        for cell in row.cells() {
            let value = computation.static_scalar(cell, limits, counters, location)?;
            self.terms.push(TemplateTerm::Constant(value));
        }
        let pattern = PatternRef::from_parts(self.predicate, &self.terms)
            .map_err(|error| AdmissionFailure::Construction { error, location })?;
        match &self.prepared {
            Some(facts) => {
                computation.fact_atom(facts, pattern, &self.empty, limits, counters, location)
            }
            None => computation.atom(pattern, &self.empty, limits, counters, location),
        }
    }
}

/// Support completion's first round over the item sequence: each fact
/// block's rows enter the round's pending population at the block's item
/// position among the rules the round visits. Facts enter support in the first
/// round only: a fact rule's atom entered the delta in no later round.
pub(super) struct FirstRound<'items> {
    items: &'items Items,
    position: usize,
    /// The rule the round visited last.
    last_rule: Option<usize>,
}

impl<'items> FirstRound<'items> {
    pub(super) fn new(items: &'items Items) -> Self {
        Self {
            items,
            position: 0,
            last_rule: None,
        }
    }

    /// Intern every block that stands before the rule `index`, and move past
    /// that rule.
    ///
    /// The round visits rules in ascending index order: every schedule visits
    /// each of its selected rules once, in original order, whatever the
    /// dependency, SCC or publication order (`producers/wake.rs`). `index`
    /// must therefore exceed every index visited before; a smaller one lies
    /// behind the cursor, and every remaining block would be interned before
    /// it. Debug builds check this.
    pub(super) fn before_rule<'source>(
        &mut self,
        index: usize,
        delta: &mut SupportAppend<'source>,
        support: &Support<'source>,
        limits: &FormulaLimits,
        counters: &mut Counters,
    ) -> Result<(), FormulaFailure> {
        self.enter_rule(index);
        while self.position < self.items.len() {
            let item = self.items.get(self.position);
            self.position += 1;
            match item {
                Item::Rule(rule, _) if rule == index => return Ok(()),
                Item::Rule(..) => {}
                Item::Facts(block) => intern(block, delta, support, limits, counters)?,
            }
        }
        Ok(())
    }

    /// Record that the round visits the rule `index`, which must follow the
    /// rule it visited last.
    fn enter_rule(&mut self, index: usize) {
        debug_assert!(
            self.last_rule.is_none_or(|last| index > last),
            "the first round visits rules in ascending order: {index} after {:?}",
            self.last_rule
        );
        self.last_rule = Some(index);
    }

    /// Intern every block after the round's last visited rule.
    pub(super) fn finish<'source>(
        mut self,
        delta: &mut SupportAppend<'source>,
        support: &Support<'source>,
        limits: &FormulaLimits,
        counters: &mut Counters,
    ) -> Result<(), FormulaFailure> {
        self.before_rule(usize::MAX, delta, support, limits, counters)
    }
}

/// Discover each row's atom and select it into the round's pending support.
fn intern<'source>(
    block: FactBlock<'_>,
    delta: &mut SupportAppend<'source>,
    support: &Support<'source>,
    limits: &FormulaLimits,
    counters: &mut Counters,
) -> Result<(), FormulaFailure> {
    let mut computation = Computation::new(delta, support);
    let mut head = FactHead::new(block, &computation, limits, counters, block.location())?;
    head.prepare(
        block.len(),
        &mut computation,
        limits,
        counters,
        block.location(),
    )?;
    for row in block.rows() {
        let location = row.location();
        counters.work(limits, location)?;
        counters.observe_work(Event::SupportHeadWork, |counters| {
            let atom = head.atom(row, &mut computation, limits, counters)?;
            computation.support(&atom, limits, counters, location)?;
            computation.record_fact(&atom, limits, counters, location)
        })?;
    }
    head.finish(&mut computation, limits, counters, block.location())
}

#[cfg(test)]
mod tests {
    #[cfg(debug_assertions)]
    use super::FirstRound;
    #[cfg(debug_assertions)]
    use crate::formula_facts::Items;

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "the first round visits rules in ascending order")]
    fn the_first_round_refuses_a_rule_behind_the_last() {
        let items = Items::default();
        let mut round = FirstRound::new(&items);
        round.enter_rule(3);
        round.enter_rule(2);
    }
}

/// Each support round's published atoms, in publication order, recorded on
/// this thread for tests that compare two compilations' rounds.
#[cfg(test)]
pub(crate) mod rounds {
    use std::cell::RefCell;

    use zetesis_core::ValueLimits;
    use zetesis_core::catalog::AtomRef;

    thread_local! {
        static ROUNDS: RefCell<Option<Vec<Vec<String>>>> = const { RefCell::new(None) };
    }

    pub(crate) fn record<'a>(atoms: impl Iterator<Item = AtomRef<'a>>) {
        ROUNDS.with(|rounds| {
            if let Some(rounds) = rounds.borrow_mut().as_mut() {
                rounds.push(
                    atoms
                        .map(|atom| format!("{:?}", atom.to_atom(ValueLimits::default())))
                        .collect(),
                );
            }
        });
    }

    /// Run `body`, returning the rounds it published.
    pub(crate) fn capture<T>(body: impl FnOnce() -> T) -> (T, Vec<Vec<String>>) {
        let previous = ROUNDS.with(|rounds| rounds.replace(Some(Vec::new())));
        let result = body();
        let captured = ROUNDS.with(|rounds| rounds.replace(previous));
        (result, captured.unwrap_or_default())
    }
}
