//! Lazy provenance for the existing closure's logical mutations.
//!
//! A reason is committed before the fact it explains. Opposition combines the
//! incoming complete cone with the prior opposite cone; no missing reason is
//! replaced by an axiom. Ordinary `NoLog` instantiations do not execute builders.
//!
//! These kernels run on closure events and are forced inline.
//! Ordinary closure and a Used replay share them, generic over the hooks,
//! and only inlined into the closure loop do the ordinary instantiation's
//! no-op hooks fold away; the compiler declines that unforced at this size,
//! whatever the hint. Each is a named exception of the authored-lint audit.

use super::{Facts, Hooks};
use crate::regions::reasons::{Event, Refusal, RuleBuilder};
use crate::regions::{Count, Meter, NarrowingState, ReadingClass, Step};
use zetesis_algebra::Quota;

impl<W: Count, C: ReadingClass, H: Hooks> NarrowingState<'_, W, C, H> {
    #[expect(
        clippy::inline_always,
        reason = "a per-event closure kernel: its ordinary no-op hooks fold away only when inlined"
    )]
    #[inline(always)]
    pub(in crate::regions) fn node_from<Q: Quota + ?Sized>(
        &mut self,
        node: usize,
        value: bool,
        work: &mut Meter<'_, Q>,
        build: impl FnOnce(
            &mut RuleBuilder<'_>,
            &mut Event<'_, '_, Q>,
            Facts,
        ) -> Result<(), Refusal<Q::Error>>,
    ) -> Result<Step, H::Error<Q::Error>> {
        self.hooks.reason(work, |log, event, facts| {
            log.rule_with(Facts::node(node, value), event, |rule, event| {
                build(rule, event, facts)
            })
        })?;
        self.finish_reasoned_node(node, value, work)
    }

    /// Complete a fact whose cone was already published. The split method
    /// permits a builder to borrow masks while mutating only the disjoint log.
    #[expect(
        clippy::inline_always,
        reason = "a per-event closure kernel: its ordinary no-op hooks fold away only when inlined"
    )]
    #[inline(always)]
    pub(in crate::regions) fn finish_reasoned_node<Q: Quota + ?Sized>(
        &mut self,
        node: usize,
        value: bool,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        let present = if value {
            self.known.sure.contains(node)
        } else {
            self.known.never.contains(node)
        };
        let opposite = if value {
            self.known.never.contains(node)
        } else {
            self.known.sure.contains(node)
        };
        if opposite && !present {
            self.hooks.reason(work, |log, event, facts| {
                log.rule(
                    facts.contradiction(),
                    &[Facts::node(node, value), Facts::node(node, !value)],
                    event,
                )
            })?;
        }
        if !present && !opposite {
            self.hooks
                .queue(self.lists.nodes.len(), self.lists.nodes.capacity(), work)?;
        }
        Ok(if value {
            self.sure(node)
        } else {
            self.never(node)
        })
    }

    /// Root membership and falsum use explicit theory laws at their call site;
    /// this empty-cone builder is never used as a missing-premise fallback.
    #[expect(
        clippy::inline_always,
        reason = "a per-event closure kernel: its ordinary no-op hooks fold away only when inlined"
    )]
    #[inline(always)]
    pub(in crate::regions) fn node_axiom<Q: Quota + ?Sized>(
        &mut self,
        node: usize,
        value: bool,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        self.node_from(node, value, work, |_, _, _| Ok(()))
    }

    #[expect(
        clippy::inline_always,
        reason = "a per-event closure kernel: its ordinary no-op hooks fold away only when inlined"
    )]
    #[inline(always)]
    pub(in crate::regions) fn node_from_node<Q: Quota + ?Sized>(
        &mut self,
        node: usize,
        value: bool,
        premise: usize,
        premise_value: bool,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        self.node_from(node, value, work, |rule, event, _| {
            rule.include(Facts::node(premise, premise_value), event)
        })
    }

    #[expect(
        clippy::inline_always,
        reason = "a per-event closure kernel: its ordinary no-op hooks fold away only when inlined"
    )]
    #[inline(always)]
    pub(in crate::regions) fn node_from_pair<Q: Quota + ?Sized>(
        &mut self,
        node: usize,
        value: bool,
        first: (usize, bool),
        second: (usize, bool),
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        self.node_from(node, value, work, |rule, event, _| {
            rule.include(Facts::node(first.0, first.1), event)?;
            rule.include(Facts::node(second.0, second.1), event)
        })
    }

    /// A direct contradiction must provide every semantic premise itself.
    #[expect(
        clippy::inline_always,
        reason = "a per-event closure kernel: its ordinary no-op hooks fold away only when inlined"
    )]
    #[inline(always)]
    pub(in crate::regions) fn contradiction_from<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
        build: impl FnOnce(
            &mut RuleBuilder<'_>,
            &mut Event<'_, '_, Q>,
            Facts,
        ) -> Result<(), Refusal<Q::Error>>,
    ) -> Result<Step, H::Error<Q::Error>> {
        self.hooks.reason(work, |log, event, facts| {
            log.rule_with(facts.contradiction(), event, |rule, event| {
                build(rule, event, facts)
            })
        })?;
        Ok(Step::Contradiction)
    }
}

impl<W: Count, C: ReadingClass, H: Hooks> NarrowingState<'_, W, C, H> {
    #[expect(
        clippy::inline_always,
        reason = "a per-event closure kernel: its ordinary no-op hooks fold away only when inlined"
    )]
    #[inline(always)]
    pub(in crate::regions) fn chain_from_all<Q: Quota + ?Sized>(
        &mut self,
        index: &crate::regions::Narrower,
        chain: usize,
        value: bool,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        let source = &index.chains[chain];
        self.node_from(source.root, value, work, |rule, event, _| {
            for &operand in source.leaves(&index.extrema) {
                event.visit()?;
                rule.include(Facts::node(operand, value), event)?;
            }
            Ok(())
        })
    }

    #[expect(
        clippy::inline_always,
        reason = "a per-event closure kernel: its ordinary no-op hooks fold away only when inlined"
    )]
    #[inline(always)]
    pub(in crate::regions) fn chain_unit<Q: Quota + ?Sized>(
        &mut self,
        index: &crate::regions::Narrower,
        chain: usize,
        target: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        let source = &index.chains[chain];
        self.node_from(target, source.disjunction, work, |rule, event, _| {
            rule.include(Facts::node(source.root, source.disjunction), event)?;
            for &operand in source.leaves(&index.extrema) {
                event.visit()?;
                if operand != target {
                    rule.include(Facts::node(operand, !source.disjunction), event)?;
                }
            }
            Ok(())
        })
    }

    #[expect(
        clippy::inline_always,
        reason = "a per-event closure kernel: its ordinary no-op hooks fold away only when inlined"
    )]
    #[inline(always)]
    pub(in crate::regions) fn atom_from_node<Q: Quota + ?Sized>(
        &mut self,
        index: &crate::regions::Narrower,
        producers: Option<&crate::regions::Producers>,
        frozen: Option<&[bool]>,
        atom: usize,
        premise: (usize, bool),
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        let (node, value) = premise;
        self.hooks.reason(work, |log, event, facts| {
            log.rule(facts.atom(atom, value), &[Facts::node(node, value)], event)
        })?;
        self.atom(index, producers, frozen, atom, value, work)
    }
}

impl<W: Count, C: ReadingClass, H: Hooks> NarrowingState<'_, W, C, H> {
    #[expect(
        clippy::inline_always,
        reason = "a per-event closure kernel: its ordinary no-op hooks fold away only when inlined"
    )]
    #[inline(always)]
    pub(in crate::regions) fn assumed_atom<Q: Quota + ?Sized>(
        &mut self,
        index: &crate::regions::Narrower,
        producers: Option<&crate::regions::Producers>,
        frozen: Option<&[bool]>,
        atom: usize,
        value: bool,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        self.hooks.reason(work, |log, event, facts| {
            let literal = u32::try_from(atom)
                .ok()
                .and_then(|atom| atom.checked_mul(2))
                .and_then(|atom| atom.checked_add(u32::from(value)))
                .ok_or(zetesis_algebra::Stop::StorageLimit)?;
            log.assumption(facts.atom(atom, value), literal, event)
        })?;
        self.atom(index, producers, frozen, atom, value, work)
    }
}
