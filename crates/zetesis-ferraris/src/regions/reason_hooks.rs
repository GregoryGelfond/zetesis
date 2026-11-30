//! Static reason/visit capability for ordinary closure and a Used replay.
//!
//! The ordinary instantiation owns no log, allowance or event allocation. A
//! probe/replay borrows the existing conflict event's remaining allowance and
//! byte receipt, and every visit still uses the caller's same Meter. Optional
//! exhaustion is a distinct private refusal, never a global work-limit alias.
//!
//! [`Visits`] is the allowance alone, which bounded traversals inside a
//! kernel need; [`Hooks`] is a closure's whole mode: its visits, its reason
//! log and how it reads processed neutral counts. A narrowing holds those
//! counts only as [`NeutralCounts`] typed by its own mode, whose reads and
//! updates take that mode's hooks.

use std::marker::PhantomData;

use super::counters::{Count, Counters, Initialized};
use super::reasons::{Decline, Event, PackedReasons, Refusal};
use zetesis_algebra::{Failure, Meter, Quota, Stop};

mod deductions;
#[cfg(test)]
mod tests;

/// Charged visits under the caller's Meter and, when bounded, the capture
/// event's optional allowance.
pub(super) trait Visits {
    type Error<E>: From<Failure<E>> + From<Stop>;

    const BOUNDED: bool;

    fn visit<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), Self::Error<Q::Error>>;

    /// Preserve a kernel's own optional allowance inside the capture allowance.
    /// One successful read consumes one global unit and one unit from each
    /// applicable optional allowance, never a second debit or refund.
    fn visit_within<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
        remaining: &mut u64,
    ) -> Result<bool, Self::Error<Q::Error>>;

    fn declined<E>(decline: Decline) -> Self::Error<E>;

    /// Replayed event queues may reuse their owner but may not grow it.
    /// The bound check itself is an additional capture visit. Ordinary closure
    /// retains the existing queue path without this check or charge.
    fn queue<Q: Quota + ?Sized>(
        &mut self,
        length: usize,
        capacity: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), Self::Error<Q::Error>> {
        if Self::BOUNDED {
            self.visit(work)?;
            if length == capacity {
                return Err(Self::declined(Decline::Capacity));
            }
        }
        Ok(())
    }
}

/// Static operations needed by the shared closure kernels. Lazy reason builders
/// run only in `Logged`; `NoLog` and `Probe` do not evaluate their premise scans.
pub(super) trait Hooks: Visits {
    /// A probe-owned temporary allocation before it is published or dropped.
    /// Ordinary and Used closure keep their existing storage owners.
    #[inline]
    fn temporary<E>(&mut self, _: u128) -> Result<(), Failure<E>> {
        Ok(())
    }

    fn reason<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
        build: impl FnOnce(
            &mut PackedReasons,
            &mut Event<'_, '_, Q>,
            Facts,
        ) -> Result<(), Refusal<Q::Error>>,
    ) -> Result<(), Self::Error<Q::Error>>;

    /// The chain's processed neutral operands. Ordinary closure reads the
    /// cell; a Used replay first initializes a cell this pass has not touched.
    fn neutral<C: Count, Q: Quota + ?Sized>(
        &mut self,
        counts: &mut Counters<C>,
        chain: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<usize, Self::Error<Q::Error>>;

    /// Count one more processed neutral operand and return the new count.
    fn count_neutral<C: Count, Q: Quota + ?Sized>(
        &mut self,
        counts: &mut Counters<C>,
        chain: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<usize, Self::Error<Q::Error>>;
}

/// A narrowing's view of its knowledge's processed neutral operand counts,
/// typed by the narrowing's mode `H`. Every read and update takes hooks of
/// that mode, so inside a Used replay no kernel can read a cell through the
/// ordinary hooks, or reach it directly, and miss its first-touch tag. The
/// view is the borrowed counts alone, with no added cost.
#[repr(transparent)]
pub(super) struct NeutralCounts<'a, C, H> {
    counts: &'a mut Counters<C>,
    mode: PhantomData<fn(&mut H)>,
}

impl<'a, C, H> NeutralCounts<'a, C, H> {
    pub(super) fn new(counts: &'a mut Counters<C>) -> Self {
        Self {
            counts,
            mode: PhantomData,
        }
    }
}

impl<C: Count, H: Hooks> NeutralCounts<'_, C, H> {
    /// The chain's processed neutral operands, as the mode reads them.
    pub(super) fn read<Q: Quota + ?Sized>(
        &mut self,
        hooks: &mut H,
        chain: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<usize, H::Error<Q::Error>> {
        hooks.neutral(self.counts, chain, work)
    }

    /// Count one more processed neutral operand and return the new count.
    pub(super) fn count<Q: Quota + ?Sized>(
        &mut self,
        hooks: &mut H,
        chain: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<usize, H::Error<Q::Error>> {
        hooks.count_neutral(self.counts, chain, work)
    }
}

/// Ordinary production closure: no reason owner and no optional replay counter.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct NoLog;

impl Visits for NoLog {
    type Error<E> = Failure<E>;

    const BOUNDED: bool = false;

    #[inline]
    fn visit<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), Failure<Q::Error>> {
        work.tick()
    }

    #[inline]
    fn visit_within<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
        remaining: &mut u64,
    ) -> Result<bool, Failure<Q::Error>> {
        work.tick_within(remaining)
    }

    fn declined<E>(_: Decline) -> Failure<E> {
        unreachable!("ordinary closure has no optional replay allowance")
    }
}

impl Hooks for NoLog {
    #[inline]
    fn reason<Q: Quota + ?Sized>(
        &mut self,
        _: &mut Meter<'_, Q>,
        _: impl FnOnce(
            &mut PackedReasons,
            &mut Event<'_, '_, Q>,
            Facts,
        ) -> Result<(), Refusal<Q::Error>>,
    ) -> Result<(), Failure<Q::Error>> {
        Ok(())
    }

    // Ordinary knowledge keeps every count exact, so its cells are read and
    // updated directly, with no tag, branch or visit beyond the caller's.
    #[inline]
    fn neutral<C: Count, Q: Quota + ?Sized>(
        &mut self,
        counts: &mut Counters<C>,
        chain: usize,
        _: &mut Meter<'_, Q>,
    ) -> Result<usize, Failure<Q::Error>> {
        Ok(counts.get(chain))
    }

    #[inline]
    fn count_neutral<C: Count, Q: Quota + ?Sized>(
        &mut self,
        counts: &mut Counters<C>,
        chain: usize,
        _: &mut Meter<'_, Q>,
    ) -> Result<usize, Failure<Q::Error>> {
        counts.add(chain, 1);
        Ok(counts.get(chain))
    }
}

/// The capture event's optional allowance, borrowed by a bounded replay and
/// by the traversals inside one of its reason builders.
pub(super) struct Scope<'a> {
    pub(super) remaining: &'a mut u64,
    pub(super) byte_limit: u128,
    pub(super) peak: &'a mut u128,
}

impl Scope<'_> {
    /// The same allowance and byte receipt as an event under `work`.
    pub(super) fn event<'s, 'q, Q: Quota + ?Sized>(
        &'s mut self,
        work: &'s mut Meter<'q, Q>,
    ) -> Event<'s, 'q, Q> {
        Event::new(work, self.remaining, self.byte_limit, self.peak)
    }
}

impl Visits for Scope<'_> {
    type Error<E> = Refusal<E>;

    const BOUNDED: bool = true;

    fn visit<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        if work.tick_within(self.remaining)? {
            Ok(())
        } else {
            Err(Refusal::Declined(Decline::Work))
        }
    }

    fn visit_within<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
        remaining: &mut u64,
    ) -> Result<bool, Refusal<Q::Error>> {
        if *remaining == 0 {
            return Ok(false);
        }
        self.visit(work)?;
        *remaining -= 1;
        Ok(true)
    }

    fn declined<E>(decline: Decline) -> Refusal<E> {
        Refusal::Declined(decline)
    }
}

/// An unlogged capture probe: the event's existing allowance, and neutral
/// counts initialized on first touch in the abandoned knowledge's cells.
pub(super) struct Probe<'a> {
    pub(super) scope: Scope<'a>,
    pub(super) initialized: &'a mut Initialized,
}

impl Probe<'_> {
    /// Make the chain's cell hold its logical count. One visit admits the
    /// first touch of a pass before its cell and tag are written; a tag test
    /// rides on the visit of the event that reads the count.
    fn touch<C: Count, Q: Quota + ?Sized>(
        &mut self,
        counts: &mut Counters<C>,
        chain: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        let Self { scope, initialized } = self;
        initialized.touch(counts, chain, || scope.visit(work))
    }
}

impl Visits for Probe<'_> {
    type Error<E> = Refusal<E>;

    const BOUNDED: bool = true;

    fn visit<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        self.scope.visit(work)
    }

    fn visit_within<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
        remaining: &mut u64,
    ) -> Result<bool, Refusal<Q::Error>> {
        self.scope.visit_within(work, remaining)
    }

    fn declined<E>(decline: Decline) -> Refusal<E> {
        Refusal::Declined(decline)
    }
}

impl Hooks for Probe<'_> {
    fn reason<Q: Quota + ?Sized>(
        &mut self,
        _: &mut Meter<'_, Q>,
        _: impl FnOnce(
            &mut PackedReasons,
            &mut Event<'_, '_, Q>,
            Facts,
        ) -> Result<(), Refusal<Q::Error>>,
    ) -> Result<(), Refusal<Q::Error>> {
        Ok(())
    }

    fn neutral<C: Count, Q: Quota + ?Sized>(
        &mut self,
        counts: &mut Counters<C>,
        chain: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<usize, Refusal<Q::Error>> {
        self.touch(counts, chain, work)?;
        Ok(counts.get(chain))
    }

    fn count_neutral<C: Count, Q: Quota + ?Sized>(
        &mut self,
        counts: &mut Counters<C>,
        chain: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<usize, Refusal<Q::Error>> {
        self.touch(counts, chain, work)?;
        counts.add(chain, 1);
        Ok(counts.get(chain))
    }
}

/// Logged replay has the same visits and counts as Probe plus lazy charged
/// reason work. It records every fact it can explain within the width.
pub(super) struct Logged<'a> {
    pub(super) probe: Probe<'a>,
    pub(super) log: &'a mut PackedReasons,
    pub(super) facts: Facts,
}

impl Visits for Logged<'_> {
    type Error<E> = Refusal<E>;

    const BOUNDED: bool = true;

    fn visit<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        self.probe.visit(work)
    }

    fn visit_within<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
        remaining: &mut u64,
    ) -> Result<bool, Refusal<Q::Error>> {
        self.probe.visit_within(work, remaining)
    }

    fn declined<E>(decline: Decline) -> Refusal<E> {
        Refusal::Declined(decline)
    }
}

impl Hooks for Logged<'_> {
    /// A fact whose complete cone would exceed the row width, or would rest
    /// on an unexplained fact, stays unexplained and the replay goes on: only
    /// the contradiction's own cone must be complete and narrow. A cone that
    /// needs an unexplained fact is unexplained in turn, so none is ever
    /// completed by assumption. Work, byte, capacity and global refusals still
    /// end the replay.
    fn reason<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
        build: impl FnOnce(
            &mut PackedReasons,
            &mut Event<'_, '_, Q>,
            Facts,
        ) -> Result<(), Refusal<Q::Error>>,
    ) -> Result<(), Refusal<Q::Error>> {
        let Self { probe, log, facts } = self;
        match build(log, &mut probe.scope.event(work), *facts) {
            Err(Refusal::Unexplained(_)) => Ok(()),
            result => result,
        }
    }

    fn neutral<C: Count, Q: Quota + ?Sized>(
        &mut self,
        counts: &mut Counters<C>,
        chain: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<usize, Refusal<Q::Error>> {
        self.probe.neutral(counts, chain, work)
    }

    fn count_neutral<C: Count, Q: Quota + ?Sized>(
        &mut self,
        counts: &mut Counters<C>,
        chain: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<usize, Refusal<Q::Error>> {
        self.probe.count_neutral(counts, chain, work)
    }
}

/// Dense signed facts and mutable numeric-requirement slots for one theory.
/// False precedes true; requirements are lower then upper. Cones contain copied
/// original assumptions, so replacing a requirement never changes prior cones.
#[derive(Clone, Copy, Debug)]
pub(super) struct Facts {
    atoms: usize,
    rows: usize,
    contradiction: usize,
}

impl Facts {
    pub(super) fn new(nodes: usize, atoms: usize, rows: usize) -> Result<Self, Stop> {
        let atoms_start = nodes.checked_mul(2).ok_or(Stop::StorageLimit)?;
        let rows_start = atoms
            .checked_mul(2)
            .and_then(|n| n.checked_add(atoms_start))
            .ok_or(Stop::StorageLimit)?;
        let contradiction = rows
            .checked_mul(2)
            .and_then(|n| n.checked_add(rows_start))
            .ok_or(Stop::StorageLimit)?;
        contradiction.checked_add(1).ok_or(Stop::StorageLimit)?;
        Ok(Self {
            atoms: atoms_start,
            rows: rows_start,
            contradiction,
        })
    }

    pub(super) const fn node(node: usize, value: bool) -> usize {
        2 * node + value as usize
    }

    pub(super) const fn atom(self, atom: usize, value: bool) -> usize {
        self.atoms + 2 * atom + value as usize
    }

    pub(super) const fn requirement(self, row: usize, upper: bool) -> usize {
        self.rows + 2 * row + upper as usize
    }

    pub(super) const fn contradiction(self) -> usize {
        self.contradiction
    }
    pub(super) const fn len(self) -> usize {
        self.contradiction + 1
    }
}
