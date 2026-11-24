//! Event-owned packed assumption cones for the full closure's reason hooks.
//!
//! Constructed only after a fresh, bounded unlogged original-theory closure
//! contradicts. The second replay records complete original-assumption cones.
//! This storage does not itself establish any closure hook's entailment law.
//! Every published cone is sorted and unique. A missing antecedent declines;
//! it is never the empty cone of an axiom. Only complete copies publish spans.
//! Spans live in pages of consecutive facts that share the cones' arena and
//! are taken from that arena on first use, so construction does not visit
//! every fact.

use std::mem::size_of;
use std::num::NonZeroU32;
use std::ops::Range;

use zetesis_algebra::reduction::sets::ordered_union;
use zetesis_algebra::{Failure, Meter, MeterBytes, MeterBytesError, Quota, Stop};

#[cfg(test)]
mod tests;

/// Optional capture refusal is distinct from its caller's global failure.
/// An unexplained fact concerns that fact alone; a decline ends the attempt.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Refusal<E> {
    /// The fact being explained has no complete cone within the row width.
    /// A logged replay goes on with that fact unexplained, and a requirement
    /// replacement forgets the slot's weaker cone.
    Unexplained(Unexplained),
    /// The capture attempt cannot go on.
    Declined(Decline),
    Global(Failure<E>),
}

/// Why a fact has no complete cone. Neither exhausts the attempt.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Unexplained {
    /// The cone would exceed the row width.
    Width,
    /// The cone would rest on a fact, or a witness leaf, with none.
    MissingReason,
}

/// Why a capture attempt ends.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Decline {
    /// The tier's optional work allowance is spent.
    Work,
    /// The event's byte ceiling admits no more.
    Bytes,
    /// Retained storage would have to grow.
    Capacity,
    /// The contradiction's complete cone names a literal that is not one of
    /// the region's input decisions.
    NotInput,
    /// The contradiction's complete cone is empty: the original theory
    /// contradicts itself with no input decision, and a row needs one to
    /// negate.
    Unconditional,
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

/// Consecutive signed facts whose spans share one page.
const PAGE_SPANS: usize = 64;

/// Arena words of one page: each span is its cone's length plus one (zero
/// while no reason is published) followed by the cone's start.
const PAGE_WORDS: usize = 2 * PAGE_SPANS;

/// Where a page starts in the arena, held as that offset plus one so that the
/// directory's absent page is a zero word and no valid offset is reserved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(transparent)]
struct Page(NonZeroU32);

impl Page {
    fn at(offset: usize) -> Result<Self, Stop> {
        u32::try_from(offset)
            .ok()
            .and_then(|offset| offset.checked_add(1))
            .and_then(NonZeroU32::new)
            .map(Self)
            .ok_or(Stop::StorageLimit)
    }

    fn offset(self) -> Result<usize, Stop> {
        usize::try_from(self.0.get() - 1).map_err(|_| Stop::StorageLimit)
    }
}

/// Complete assumption cones for the dense signed facts of one theory.
///
/// One append-only u32 arena holds the cones and the span pages. A fact's
/// span is two words in its page: its cone's length plus one, zero while no
/// reason is published, then the cone's start. The directory names the page
/// of each run of [`PAGE_SPANS`] facts once one of them publishes; that first
/// publication takes the page from the arena and zeroes its spans before the
/// directory names it. Construction therefore zeroes one directory entry per
/// page rather than one span per fact, and an untouched page costs nothing
/// more. A replay that publishes on every page costs `ceil(F / 64)` directory
/// visits plus 64 per page, at least `F` in all. The directory retains
/// `4 * ceil(F / 64)` bytes, and each taken page 512 bytes of the arena that
/// would otherwise hold cones, under the same fixed capacity. An axiom has a
/// complete empty cone, distinct from a missing reason.
/// Literal and signed fact identities are supplied by the exact-owner caller.
/// Two fixed union buffers make every rule union transactional without
/// allocating after construction.
#[derive(Debug)]
pub(super) struct PackedReasons {
    directory: Vec<Option<Page>>,
    /// Pages and cones in publication order. Its capacity is fixed when the
    /// log is constructed; a publication that does not fit declines.
    arena: Vec<u32>,
    left: Vec<u32>,
    right: Vec<u32>,
    /// The signed facts, `Facts::len`; the last page may extend past them.
    facts: usize,
    width: usize,
}

impl PackedReasons {
    /// Invoke only after the cheap unlogged close actually contradicted.
    /// `limit` is the event byte allowance remaining after other simultaneous
    /// owners and output-transfer space have been admitted by the caller.
    /// The arena takes what the directory and union buffers leave of it, at
    /// most a page for every run of facts and a full-width cone for every fact.
    /// Construction admits its four reservations and one visit per directory
    /// entry. This kernel uses no time, environment, global quota or fallback
    /// policy.
    pub(super) fn new<Q: Quota + ?Sized>(
        facts: usize,
        width: usize,
        event: &mut Event<'_, '_, Q>,
    ) -> Result<Self, Refusal<Q::Error>> {
        if u32::try_from(width).map_err(|_| Stop::StorageLimit)? == u32::MAX {
            return Err(Stop::StorageLimit.into());
        }
        let pages = facts.div_ceil(PAGE_SPANS);
        let mut bytes = MeterBytes::new();
        bytes.observe(size_of::<Self>() as u128, event.limit, event.peak)?;
        let mut directory = event.reserve::<Option<Page>>(&mut bytes, pages)?;
        let left = event.reserve::<u32>(&mut bytes, width)?;
        let right = event.reserve::<u32>(&mut bytes, width)?;
        let before_arena = size_of::<Self>() as u128
            + directory.capacity() as u128 * size_of::<Option<Page>>() as u128
            + (left.capacity() as u128 + right.capacity() as u128) * size_of::<u32>() as u128;
        let available = event
            .limit
            .checked_sub(before_arena)
            .ok_or(Refusal::Declined(Decline::Bytes))?;
        let wanted = pages as u128 * PAGE_WORDS as u128 + facts as u128 * width as u128;
        let arena_words = wanted
            .min(available / size_of::<u32>() as u128)
            .min(u128::from(u32::MAX));
        let arena_words = usize::try_from(arena_words).map_err(|_| Stop::StorageLimit)?;
        let arena = event.reserve::<u32>(&mut bytes, arena_words)?;
        if u32::try_from(arena.capacity()).is_err() {
            return Err(Stop::StorageLimit.into());
        }
        for _ in 0..pages {
            event.visit()?;
            directory.push(None);
        }
        Ok(Self {
            directory,
            arena,
            left,
            right,
            facts,
            width,
        })
    }

    /// The owned header and actual vector capacities, not allocator metadata/RSS.
    pub(super) fn retained_bytes(&self) -> u128 {
        size_of::<Self>() as u128
            + self.directory.capacity() as u128 * size_of::<Option<Page>>() as u128
            + (self.arena.capacity() as u128
                + self.left.capacity() as u128
                + self.right.capacity() as u128)
                * size_of::<u32>() as u128
    }

    /// The arena position of `fact`'s span, once its page has been taken.
    fn slot(&self, fact: usize) -> Result<Option<usize>, Stop> {
        if fact >= self.facts {
            return Err(Stop::InvalidProgram);
        }
        self.directory[fact / PAGE_SPANS]
            .map(|page| Ok(page.offset()? + 2 * (fact % PAGE_SPANS)))
            .transpose()
    }

    /// `fact`'s cone as an arena range: none while no complete reason is
    /// published, and empty for an axiom.
    fn span(&self, fact: usize) -> Result<Option<Range<usize>>, Stop> {
        let Some(slot) = self.slot(fact)? else {
            return Ok(None);
        };
        let Some(&[length, start]) = self.arena.get(slot..slot + 2) else {
            return Err(Stop::InvalidProgram);
        };
        let Some(length) = length.checked_sub(1) else {
            return Ok(None);
        };
        let start = usize::try_from(start).map_err(|_| Stop::StorageLimit)?;
        let end = start
            .checked_add(usize::try_from(length).map_err(|_| Stop::StorageLimit)?)
            .ok_or(Stop::StorageLimit)?;
        if end > self.arena.len() {
            return Err(Stop::InvalidProgram);
        }
        Ok(Some(start..end))
    }

    fn existing<Q: Quota + ?Sized>(
        &self,
        fact: usize,
        event: &mut Event<'_, '_, Q>,
    ) -> Result<bool, Refusal<Q::Error>> {
        event.visit()?;
        Ok(self.span(fact)?.is_some())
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
            return Err(Refusal::Unexplained(Unexplained::Width));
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
    /// A tighter bound that cannot be explained, its cone too wide or resting
    /// on an unexplained fact, makes the slot unexplained under one more
    /// visit: the old cone justified only the weaker bound. A refusal of that
    /// visit ends the replay, so no later read sees the old cone.
    ///
    /// A forgotten slot reads as never published, so forgetting is sound only
    /// because of an order: a requirement fact is published without replacing
    /// it only by its row's seeding axiom (`initial_row_reason`), which every
    /// closure publishes before it processes any event. A forgotten slot is
    /// therefore republished only by a replacement that justifies its current
    /// bound, never by an axiom that would restate the weaker one.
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
        let result = self.build_rule(fact, event, build);
        if let Err(Refusal::Unexplained(_)) = result {
            event.visit()?;
            self.forget(fact)?;
        }
        result
    }

    /// Make `fact` unexplained again: zero its span's length word. Other
    /// spans, cones and directory entries are untouched (`UsedSpanPages`'
    /// `forget_represents`); a fact on an untaken page is already missing.
    fn forget(&mut self, fact: usize) -> Result<(), Stop> {
        if let Some(slot) = self.slot(fact)? {
            self.arena[slot] = 0;
        }
        Ok(())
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

    fn range<E>(&self, fact: usize) -> Result<Range<usize>, Refusal<E>> {
        self.span(fact)?
            .ok_or(Refusal::Unexplained(Unexplained::MissingReason))
    }

    /// Reading the span is charged here; callers charge every subsequently
    /// visited/copied literal when transferring this borrowed complete cone.
    pub(super) fn cone<Q: Quota + ?Sized>(
        &self,
        fact: usize,
        event: &mut Event<'_, '_, Q>,
    ) -> Result<&[u32], Refusal<Q::Error>> {
        event.visit()?;
        Ok(&self.arena[self.range(fact)?])
    }

    /// Append the assembled cone as `fact`'s reason. The first publication
    /// among a page's facts first takes that page from the arena, zeroing its
    /// spans under one visit each. Capacity is checked before any visit. Each
    /// copied literal is a visit, and one more admits the final writes: the
    /// span, then, for a new page, its directory entry. A refusal before them
    /// truncates the arena to where it stood, so every published span, cone
    /// and directory entry is intact and a fresh retry starts from the same log.
    fn publish<Q: Quota + ?Sized>(
        &mut self,
        fact: usize,
        event: &mut Event<'_, '_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        let page = self.slot(fact)?;
        let mark = self.arena.len();
        let start = if page.is_some() {
            mark
        } else {
            mark.checked_add(PAGE_WORDS).ok_or(Stop::StorageLimit)?
        };
        let end = start
            .checked_add(self.left.len())
            .ok_or(Stop::StorageLimit)?;
        if end > self.arena.capacity() {
            return Err(Refusal::Declined(Decline::Bytes));
        }
        let (slot, taken) = match page {
            Some(slot) => (slot, None),
            None => (mark + 2 * (fact % PAGE_SPANS), Some(Page::at(mark)?)),
        };
        let length = u32::try_from(self.left.len())
            .ok()
            .and_then(|length| length.checked_add(1))
            .ok_or(Stop::StorageLimit)?;
        let start = u32::try_from(start).map_err(|_| Stop::StorageLimit)?;
        let result: Result<(), Refusal<Q::Error>> = (|| {
            if taken.is_some() {
                for _ in 0..PAGE_SPANS {
                    event.visit()?;
                    self.arena.extend([0, 0]);
                }
            }
            for &literal in &self.left {
                event.visit()?;
                self.arena.push(literal);
            }
            event.visit()?;
            self.arena[slot] = length;
            self.arena[slot + 1] = start;
            if taken.is_some() {
                self.directory[fact / PAGE_SPANS] = taken;
            }
            Ok(())
        })();
        if result.is_err() {
            self.arena.truncate(mark);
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
            reasons.arena[range].iter().copied(),
        );
        loop {
            event.visit()?;
            let Some(literal) = union.next() else { break };
            if reasons.right.len() == reasons.width {
                return Err(Refusal::Unexplained(Unexplained::Width));
            }
            reasons.right.push(literal);
        }
        std::mem::swap(&mut reasons.left, &mut reasons.right);
        Ok(())
    }
}
