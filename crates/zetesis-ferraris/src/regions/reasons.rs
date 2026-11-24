//! Event-owned packed assumption cones for the full closure's reason hooks.
//!
//! Constructed only after a fresh, bounded unlogged original-theory closure
//! contradicts. The second replay records complete original-assumption cones.
//! This storage does not itself establish any closure hook's entailment law.
//! Every published cone is sorted and unique. A missing antecedent declines;
//! it is never the empty cone of an axiom. Only complete copies publish spans.

use std::mem::size_of;

use zetesis_algebra::reduction::sets::ordered_union;
use zetesis_algebra::{Failure, Meter, MeterBytes, MeterBytesError, Quota, Stop};

#[cfg(test)]
mod tests;

/// Optional capture refusal is distinct from its caller's global failure.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Refusal<E> {
    Declined(Decline),
    Global(Failure<E>),
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Decline {
    Work,
    Bytes,
    Width,
    MissingReason,
    Capacity,
}

impl<E> From<Failure<E>> for Refusal<E> {
    fn from(failure: Failure<E>) -> Self {
        Self::Global(failure)
    }
}

impl<E> From<Stop> for Refusal<E> {
    fn from(stop: Stop) -> Self {
        Self::Global(Failure::Stopped(stop))
    }
}

impl<E> From<MeterBytesError> for Refusal<E> {
    fn from(error: MeterBytesError) -> Self {
        match error {
            MeterBytesError::Limit { .. } => Self::Declined(Decline::Bytes),
            MeterBytesError::Overflow => Stop::StorageLimit.into(),
            MeterBytesError::Allocation => Stop::Allocation.into(),
        }
    }
}

/// Borrows the existing event allowance, caller Meter and temporary-peak receipt.
/// This owns neither a new work counter nor a ledger. The enclosing attempt
/// settles remaining/peak on every outcome and alone refunds the Meter.
pub(super) struct Event<'a, 'q, Q: Quota + ?Sized> {
    work: &'a mut Meter<'q, Q>,
    remaining: &'a mut u64,
    limit: u128,
    peak: &'a mut u128,
}

impl<'a, 'q, Q: Quota + ?Sized> Event<'a, 'q, Q> {
    pub(super) fn new(
        work: &'a mut Meter<'q, Q>,
        remaining: &'a mut u64,
        limit: u128,
        peak: &'a mut u128,
    ) -> Self {
        Self {
            work,
            remaining,
            limit,
            peak,
        }
    }
    /// Reborrow the same event resources for an existing traversal helper.
    /// No grant, receipt or optional allowance is copied into another owner.
    pub(super) fn parts(&mut self) -> (&mut Meter<'q, Q>, &mut u64, u128, &mut u128) {
        (
            &mut *self.work,
            &mut *self.remaining,
            self.limit,
            &mut *self.peak,
        )
    }

    pub(super) fn visit(&mut self) -> Result<(), Refusal<Q::Error>> {
        if self.work.tick_within(self.remaining)? {
            Ok(())
        } else {
            Err(Refusal::Declined(Decline::Work))
        }
    }

    pub(super) fn reserve<T>(
        &mut self,
        bytes: &mut MeterBytes,
        count: usize,
    ) -> Result<Vec<T>, Refusal<Q::Error>> {
        self.visit()?;
        Ok(bytes.reserve(count, self.limit, self.peak)?)
    }
}

/// One u64 span per signed fact; zero is missing, otherwise low32=len+1 and
/// high32=start in the append-only u32 literal arena. Literal identities and
/// signed fact identities are supplied by the exact-owner caller. Axioms have
/// a complete empty cone (span1), distinct from missing. Two fixed union buffers
/// make every rule union transactional without allocating after construction.
#[derive(Debug)]
pub(super) struct PackedReasons {
    spans: Vec<u64>,
    literals: Vec<u32>,
    left: Vec<u32>,
    right: Vec<u32>,
    width: usize,
}

impl PackedReasons {
    /// Invoke only after the cheap unlogged close actually contradicted.
    /// `limit` is the event byte allowance remaining after other simultaneous
    /// owners and output-transfer space have been admitted by the caller.
    /// This kernel uses no time, environment, global quota or fallback policy.
    pub(super) fn new<Q: Quota + ?Sized>(
        facts: usize,
        width: usize,
        event: &mut Event<'_, '_, Q>,
    ) -> Result<Self, Refusal<Q::Error>> {
        if u32::try_from(width).map_err(|_| Stop::StorageLimit)? == u32::MAX {
            return Err(Stop::StorageLimit.into());
        }
        let mut bytes = MeterBytes::new();
        bytes.observe(size_of::<Self>() as u128, event.limit, event.peak)?;
        let mut spans = event.reserve::<u64>(&mut bytes, facts)?;
        let left = event.reserve::<u32>(&mut bytes, width)?;
        let right = event.reserve::<u32>(&mut bytes, width)?;
        let before_arena = size_of::<Self>() as u128
            + spans.capacity() as u128 * size_of::<u64>() as u128
            + (left.capacity() as u128 + right.capacity() as u128) * size_of::<u32>() as u128;
        let available = event
            .limit
            .checked_sub(before_arena)
            .ok_or(Refusal::Declined(Decline::Bytes))?;
        let arena_words = (facts as u128 * width as u128)
            .min(available / size_of::<u32>() as u128)
            .min(u128::from(u32::MAX));
        let arena_words = usize::try_from(arena_words).map_err(|_| Stop::StorageLimit)?;
        let literals = event.reserve::<u32>(&mut bytes, arena_words)?;
        if u32::try_from(literals.capacity()).is_err() {
            return Err(Stop::StorageLimit.into());
        }
        for _ in 0..facts {
            event.visit()?;
            spans.push(0);
        }
        Ok(Self {
            spans,
            literals,
            left,
            right,
            width,
        })
    }

    /// The owned header and actual vector capacities, not allocator metadata/RSS.
    pub(super) fn retained_bytes(&self) -> u128 {
        size_of::<Self>() as u128
            + self.spans.capacity() as u128 * size_of::<u64>() as u128
            + (self.literals.capacity() as u128
                + self.left.capacity() as u128
                + self.right.capacity() as u128)
                * size_of::<u32>() as u128
    }

    fn existing<Q: Quota + ?Sized>(
        &self,
        fact: usize,
        event: &mut Event<'_, '_, Q>,
    ) -> Result<bool, Refusal<Q::Error>> {
        event.visit()?;
        Ok(*self.spans.get(fact).ok_or(Stop::InvalidProgram)? != 0)
    }

    /// Caller obligation: this literal is an original input-region decision.
    pub(super) fn assumption<Q: Quota + ?Sized>(
        &mut self,
        fact: usize,
        literal: u32,
        event: &mut Event<'_, '_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        if self.existing(fact, event)? {
            return Ok(());
        }
        if self.width == 0 {
            return Err(Refusal::Declined(Decline::Width));
        }
        self.left.clear();
        event.visit()?;
        self.left.push(literal);
        self.publish(fact, event)
    }

    /// Caller obligation: the fact follows from this exact theory's reading N.
    pub(super) fn axiom<Q: Quota + ?Sized>(
        &mut self,
        fact: usize,
        event: &mut Event<'_, '_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        if self.existing(fact, event)? {
            return Ok(());
        }
        self.left.clear();
        self.publish(fact, event)
    }

    /// Caller obligation: all these antecedents entail the new fact. Opposing
    /// facts use the same union only after both complete reasons are recorded.
    /// Every predecessor must already have a published proof; self/forward
    /// references to missing facts decline instead of forming a cyclic proof.
    pub(super) fn rule<Q: Quota + ?Sized>(
        &mut self,
        fact: usize,
        premises: &[usize],
        event: &mut Event<'_, '_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        self.rule_with(fact, event, |builder, event| {
            for &premise in premises {
                builder.include(premise, event)?;
            }
            Ok(())
        })
    }

    /// Lazy antecedents allocate no second premise vector. A complete old
    /// fact skips the builder; a missing fact publishes only on full success.
    pub(super) fn rule_with<Q: Quota + ?Sized, F>(
        &mut self,
        fact: usize,
        event: &mut Event<'_, '_, Q>,
        build: F,
    ) -> Result<(), Refusal<Q::Error>>
    where
        F: FnOnce(&mut RuleBuilder<'_>, &mut Event<'_, '_, Q>) -> Result<(), Refusal<Q::Error>>,
    {
        if self.existing(fact, event)? {
            return Ok(());
        }
        self.build_rule(fact, event, build)
    }

    /// Fixed antecedents use the same transactional replacement and tariff.
    pub(super) fn replace_rule<Q: Quota + ?Sized>(
        &mut self,
        fact: usize,
        premises: &[usize],
        event: &mut Event<'_, '_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        self.replace_with(fact, event, |builder, event| {
            for &premise in premises {
                builder.include(premise, event)?;
            }
            Ok(())
        })
    }

    /// Replace a monotone bound's complete cone transactionally. Derived
    /// cones contain copied assumptions, so replacing this slot cannot alter
    /// earlier derivations. The builder may include this slot's OLD cone.
    pub(super) fn replace_with<Q: Quota + ?Sized, F>(
        &mut self,
        fact: usize,
        event: &mut Event<'_, '_, Q>,
        build: F,
    ) -> Result<(), Refusal<Q::Error>>
    where
        F: FnOnce(&mut RuleBuilder<'_>, &mut Event<'_, '_, Q>) -> Result<(), Refusal<Q::Error>>,
    {
        self.existing(fact, event)?;
        self.build_rule(fact, event, build)
    }

    fn build_rule<Q: Quota + ?Sized, F>(
        &mut self,
        fact: usize,
        event: &mut Event<'_, '_, Q>,
        build: F,
    ) -> Result<(), Refusal<Q::Error>>
    where
        F: FnOnce(&mut RuleBuilder<'_>, &mut Event<'_, '_, Q>) -> Result<(), Refusal<Q::Error>>,
    {
        self.left.clear();
        build(&mut RuleBuilder { reasons: self }, event)?;
        self.publish(fact, event)
    }

    fn range<E>(&self, fact: usize) -> Result<std::ops::Range<usize>, Refusal<E>> {
        let span = *self.spans.get(fact).ok_or(Stop::InvalidProgram)?;
        let length = u32::try_from(span & u64::from(u32::MAX)).map_err(|_| Stop::InvalidProgram)?;
        if length == 0 {
            return Err(Refusal::Declined(Decline::MissingReason));
        }
        let start = usize::try_from(span >> 32).map_err(|_| Stop::StorageLimit)?;
        let end = start
            .checked_add(usize::try_from(length - 1).map_err(|_| Stop::StorageLimit)?)
            .ok_or(Stop::StorageLimit)?;
        if end > self.literals.len() {
            return Err(Stop::InvalidProgram.into());
        }
        Ok(start..end)
    }

    /// Reading the span is charged here; callers charge every subsequently
    /// visited/copied literal when transferring this borrowed complete cone.
    pub(super) fn cone<Q: Quota + ?Sized>(
        &self,
        fact: usize,
        event: &mut Event<'_, '_, Q>,
    ) -> Result<&[u32], Refusal<Q::Error>> {
        event.visit()?;
        Ok(&self.literals[self.range(fact)?])
    }

    fn publish<Q: Quota + ?Sized>(
        &mut self,
        fact: usize,
        event: &mut Event<'_, '_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        let start = self.literals.len();
        let end = start
            .checked_add(self.left.len())
            .ok_or(Stop::StorageLimit)?;
        if end > self.literals.capacity() {
            return Err(Refusal::Declined(Decline::Bytes));
        }
        let offset = u32::try_from(start).map_err(|_| Stop::StorageLimit)?;
        let length = u32::try_from(self.left.len()).map_err(|_| Stop::StorageLimit)?;
        let encoded = (u64::from(offset) << 32) | u64::from(length + 1);
        let result: Result<(), Refusal<Q::Error>> = (|| {
            for &literal in &self.left {
                event.visit()?;
                self.literals.push(literal);
            }
            event.visit()?;
            self.spans[fact] = encoded;
            Ok(())
        })();
        if result.is_err() {
            self.literals.truncate(start);
        }
        result
    }
}

/// A transaction-local union cursor. Only `PackedReasons` may publish its
/// assembled cone; an interrupted builder leaves every published span intact.
pub(super) struct RuleBuilder<'a> {
    reasons: &'a mut PackedReasons,
}

impl RuleBuilder<'_> {
    pub(super) fn include<Q: Quota + ?Sized>(
        &mut self,
        premise: usize,
        event: &mut Event<'_, '_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        event.visit()?;
        let reasons = &mut *self.reasons;
        let range = reasons.range(premise)?;
        reasons.right.clear();
        let mut union = ordered_union(
            reasons.left.iter().copied(),
            reasons.literals[range].iter().copied(),
        );
        loop {
            event.visit()?;
            let Some(literal) = union.next() else { break };
            if reasons.right.len() == reasons.width {
                return Err(Refusal::Declined(Decline::Width));
            }
            reasons.right.push(literal);
        }
        std::mem::swap(&mut reasons.left, &mut reasons.right);
        Ok(())
    }
}
