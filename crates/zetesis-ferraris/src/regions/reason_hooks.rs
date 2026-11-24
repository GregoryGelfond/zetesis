//! Static reason/visit capability for ordinary closure and a Used replay.
//!
//! The ordinary instantiation owns no log, allowance or event allocation. A
//! probe/replay borrows the existing conflict event's remaining allowance and
//! byte receipt, and every visit still uses the caller's same Meter. Optional
//! exhaustion is a distinct private refusal, never a global work-limit alias.

use super::reasons::{Decline, Event, PackedReasons, Refusal};
use zetesis_algebra::{Failure, Meter, Quota, Stop};

mod deductions;
#[cfg(test)]
mod tests;

/// Static operations needed by the shared closure kernels. Lazy reason builders
/// run only in `Logged`; `NoLog` and `Probe` do not evaluate their premise scans.
pub(super) trait Hooks {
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

    fn reason<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
        build: impl FnOnce(
            &mut PackedReasons,
            &mut Event<'_, '_, Q>,
            Facts,
        ) -> Result<(), Refusal<Q::Error>>,
    ) -> Result<(), Self::Error<Q::Error>>;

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

/// Ordinary production closure: no reason owner and no optional replay counter.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct NoLog;

impl Hooks for NoLog {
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
}

/// An unlogged capture probe borrows exactly the event's existing allowances.
pub(super) struct Probe<'a> {
    pub(super) remaining: &'a mut u64,
    pub(super) byte_limit: u128,
    pub(super) peak: &'a mut u128,
}

impl Hooks for Probe<'_> {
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
}

/// Logged replay has the same visits as Probe plus lazy charged reason work.
pub(super) struct Logged<'a> {
    pub(super) scope: Probe<'a>,
    pub(super) log: &'a mut PackedReasons,
    pub(super) facts: Facts,
}

impl Hooks for Logged<'_> {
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

    fn reason<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
        build: impl FnOnce(
            &mut PackedReasons,
            &mut Event<'_, '_, Q>,
            Facts,
        ) -> Result<(), Refusal<Q::Error>>,
    ) -> Result<(), Refusal<Q::Error>> {
        let Self { scope, log, facts } = self;
        let mut event = Event::new(work, scope.remaining, scope.byte_limit, scope.peak);
        build(log, &mut event, *facts)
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
