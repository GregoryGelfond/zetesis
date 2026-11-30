//! Exclusive source work grants; typed outcomes settle their performed prefix.
//!
//! This preserves Meter's existing unwind boundary: an unwinding bounded
//! operation supplies no reusable receipt and must not be refunded or resumed.
//! `held` includes unused reservations, so it is never called spent or settled
//! in Drop. Native source comparators are owned total functions; panics remain
//! invariant failures, outside the typed cancellation/refusal recovery contract.

use super::{Counters, FormulaFailure, GroundingWork};
use crate::formula_support::accounting::StopPrecedence;
use zetesis_algebra::{Failure, Meter, Quota, Stop, threads::Pool};
use zetesis_core::intern::{
    ContentInterner, ContentOrder, ControlledFailure, Generation, Refusal, Work,
};

/// Typed caller errors stay source errors; locally produced stops stay stops.
enum Error {
    Source(FormulaFailure),
    Stop(Stop),
}
impl zetesis_algebra::Refusal for Error {
    fn is_resource_refusal(&self) -> bool {
        match self {
            Self::Source(error) => error.is_resource_refusal(),
            Self::Stop(stop) => zetesis_algebra::Refusal::is_resource_refusal(stop),
        }
    }
    fn from_stop(stop: Stop) -> Self {
        Self::Stop(stop)
    }
}

struct Source<'a> {
    counters: &'a mut Counters,
    limits: &'a crate::FormulaLimits,
    location: crate::ProgramSite,
    held: u64,
}

impl Source<'_> {
    fn admit(&mut self, amount: u64) -> Result<(), Error> {
        let total = u128::from(self.held) + u128::from(amount);
        self.counters
            .check_work(total, self.limits, self.location)
            .map_err(Error::Source)?;
        self.held += amount;
        Ok(())
    }
}

impl Quota for Source<'_> {
    type Error = Error;
    fn reserve(&mut self, wanted: u64) -> Result<u64, Error> {
        let available = self.limits.max_work - self.counters.accounting.work - self.held;
        let granted = wanted.min(available);
        // An exhausted source retains its ordinary one-more-unit diagnostic.
        self.admit(granted.max(1))?;
        Ok(granted)
    }
    fn refund(&mut self, unspent: u64) {
        self.held -= unspent;
    }
    fn replenish(
        &mut self,
        unused: &mut u64,
        minimum: u64,
        capacity: u64,
    ) -> Result<(), Failure<Error>> {
        if minimum > capacity {
            return Err(Failure::Stopped(Stop::WorkLimit));
        }
        let additional = minimum.saturating_sub(*unused);
        self.admit(additional).map_err(Failure::Refused)?;
        *unused += additional;
        Ok(())
    }
}

pub(super) fn freeze<O: ContentOrder>(
    interner: &mut ContentInterner<O>,
    pool: Option<&Pool>,
    source: GroundingWork<'_>,
    work: &mut Work,
    native: impl Fn(Refusal) -> FormulaFailure,
) -> Result<Generation, FormulaFailure> {
    let GroundingWork {
        limits,
        counters,
        location,
    } = source;
    counters.poll(location)?;
    counters.check_work(0, limits, location)?;
    let cancellation = counters.cancellation().cloned();
    let mut quota = Source {
        counters,
        limits,
        location,
        held: 0,
    };
    let (result, charged) = {
        let mut meter = Meter::reserved(&mut quota);
        let result = interner.freeze_metered(
            pool,
            cancellation.as_ref().map(|token| token.polling()),
            &mut meter,
            work,
        );
        let charged = meter.charged();
        meter.refund();
        (result, charged)
    };
    debug_assert_eq!(quota.held, charged);
    // These operations were admitted under this exclusive source remainder.
    // Record them before any final cancellation observation, even on failure.
    quota.counters.count_work(charged);
    let observed = quota.counters.poll(location);
    let result = result.map_err(|error| match error {
        ControlledFailure::Native(error) => native(error),
        ControlledFailure::Control(Failure::Refused(Error::Source(error))) => error,
        ControlledFailure::Control(
            Failure::Refused(Error::Stop(stop)) | Failure::Stopped(stop),
        ) => crate::formula_support::interrupted(stop, location),
    });
    match (result, observed) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(error), Err(stop)) if error.is_resource_refusal() => Err(stop),
        (Ok(_), Err(error)) | (Err(error), _) => Err(error),
    }
}

#[cfg(test)]
mod tests;
