//! Provenance of grouped numeric bounds and deductions.
//!
//! Current masks may include pending events. They strengthen, rather than
//! weaken, the processed lower/possible sums. Replaced bound cones are copied
//! original-assumption sets; prior deductions never point to mutable slots.

use crate::regions::reason_hooks::{Facts, Hooks};
use crate::regions::reasons::{Event, Refusal, RuleBuilder};
use crate::regions::{Count, Meter, Narrower, NarrowingState, ReadingClass, Step, bit};
use zetesis_algebra::Quota;

impl<W: Count, C: ReadingClass, H: Hooks> NarrowingState<'_, W, C, H> {
    pub(in crate::regions) fn initial_row_reason<Q: Quota + ?Sized>(
        &mut self,
        row: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), H::Error<Q::Error>> {
        // Admitted rows consist of nonnegative grouped weights. This is the
        // only numeric requirement seeded without an antecedent. No upper
        // slot is populated while its numeric state is None. It is also the
        // only publication of a requirement fact that does not replace it,
        // and `seed_thresholds` makes it before the closure processes any
        // event: forgetting an unexplainable replacement
        // (`PackedReasons::replace_with`) relies on that order.
        self.hooks.reason(work, |log, event, facts| {
            log.axiom(facts.requirement(row, false), event)
        })
    }

    pub(in crate::regions) fn row_requirement_from_node<Q: Quota + ?Sized>(
        &mut self,
        row: usize,
        upper: bool,
        node: usize,
        value: bool,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), H::Error<Q::Error>> {
        self.hooks.reason(work, |log, event, facts| {
            log.replace_rule(
                facts.requirement(row, upper),
                &[Facts::node(node, value)],
                event,
            )
        })
    }

    pub(in crate::regions) fn row_requirement_from_row<Q: Quota + ?Sized>(
        &mut self,
        target: usize,
        source: usize,
        upper: bool,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), H::Error<Q::Error>> {
        self.hooks.reason(work, |log, event, facts| {
            log.replace_rule(
                facts.requirement(target, upper),
                &[facts.requirement(source, upper)],
                event,
            )
        })
    }

    pub(in crate::regions) fn row_node<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        row: usize,
        node: usize,
        value: bool,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        let sure = &*self.known.sure;
        let never = &*self.known.never;
        let upper = self.known.thresholds[row].upper.is_some();
        self.hooks.reason(work, |log, event, facts| {
            log.rule_with(Facts::node(node, value), event, |rule, event| {
                row_premises(index, row, (sure, never), upper, facts, rule, event)
            })
        })?;
        self.finish_reasoned_node(node, value, work)
    }

    pub(in crate::regions) fn row_contradiction<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        row: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        let sure = &*self.known.sure;
        let never = &*self.known.never;
        let upper = self.known.thresholds[row].upper.is_some();
        self.hooks.reason(work, |log, event, facts| {
            log.rule_with(facts.contradiction(), event, |rule, event| {
                row_premises(index, row, (sure, never), upper, facts, rule, event)
            })
        })?;
        Ok(Step::Contradiction)
    }
}

/// Conservative complete numeric premises. Missing requirement/fact cones
/// decline the event; neither an unprocessed counter nor a missing slot is an
/// axiom. Each row inspection is charged before reading its current masks.
fn row_premises<Q: Quota + ?Sized>(
    index: &Narrower,
    row: usize,
    masks: (&[u64], &[u64]),
    upper: bool,
    facts: Facts,
    rule: &mut RuleBuilder<'_>,
    event: &mut Event<'_, '_, Q>,
) -> Result<(), Refusal<Q::Error>> {
    let (sure, never) = masks;
    rule.include(facts.requirement(row, false), event)?;
    if upper {
        rule.include(facts.requirement(row, true), event)?;
    }
    for &(condition, _) in &index.thresholds.rows[row].terms {
        event.visit()?;
        if bit(sure, condition) {
            rule.include(Facts::node(condition, true), event)?;
        } else if bit(never, condition) {
            rule.include(Facts::node(condition, false), event)?;
        }
    }
    Ok(())
}
