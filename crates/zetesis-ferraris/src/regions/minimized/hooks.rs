//! Ordinary closure operations with one observer for probe-owned allocation.
//! This does not enable Used visits, lazy counters, reasons or queue limits.

use super::Temporary;
use crate::regions::counters::{Count, Counters};
use crate::regions::reason_hooks::{Facts, Hooks, NoLog, Visits};
use crate::regions::reasons::{Decline, Event, PackedReasons, Refusal};
use zetesis_algebra::{Failure, Meter, Quota};

pub(super) struct Observed<'a>(pub(super) &'a mut Temporary);

impl Visits for Observed<'_> {
    type Error<E> = Failure<E>;
    const BOUNDED: bool = false;

    fn visit<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), Failure<Q::Error>> {
        NoLog.visit(work)
    }
    fn visit_within<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
        remaining: &mut u64,
    ) -> Result<bool, Failure<Q::Error>> {
        NoLog.visit_within(work, remaining)
    }
    fn declined<E>(decline: Decline) -> Failure<E> {
        NoLog::declined(decline)
    }
}

impl Hooks for Observed<'_> {
    fn temporary<E>(&mut self, bytes: u128) -> Result<(), Failure<E>> {
        self.0.observe(bytes).map_err(Failure::from)
    }
    fn reason<Q: Quota + ?Sized>(
        &mut self,
        work: &mut Meter<'_, Q>,
        build: impl FnOnce(
            &mut PackedReasons,
            &mut Event<'_, '_, Q>,
            Facts,
        ) -> Result<(), Refusal<Q::Error>>,
    ) -> Result<(), Failure<Q::Error>> {
        NoLog.reason(work, build)
    }
    fn neutral<C: Count, Q: Quota + ?Sized>(
        &mut self,
        counts: &mut Counters<C>,
        chain: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<usize, Failure<Q::Error>> {
        NoLog.neutral(counts, chain, work)
    }
    fn count_neutral<C: Count, Q: Quota + ?Sized>(
        &mut self,
        counts: &mut Counters<C>,
        chain: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<usize, Failure<Q::Error>> {
        NoLog.count_neutral(counts, chain, work)
    }
}
