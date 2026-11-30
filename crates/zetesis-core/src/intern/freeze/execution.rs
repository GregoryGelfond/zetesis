//! Physical sort schedules over one value/comparison implementation.

use super::super::control::{self, Control, ControlledFailure, MeterControl, Ordinary};
use super::super::{Refusal, Work, sort};
use std::cmp::Ordering;
use std::convert::Infallible;
use zetesis_algebra::{Failure, Quota, threads::Pool};

pub(super) trait Execution: Control {
    const STAGED: bool;
    fn prepare_sort(
        &mut self,
        count: usize,
        work: &Work,
    ) -> Result<(), ControlledFailure<Self::Error>> {
        control::room(work, bound(count)?)?;
        Ok(())
    }
    fn sort<T, F>(
        &mut self,
        items: &mut [T],
        scratch: &mut [T],
        pool: Option<&Pool>,
        compare: F,
        charged: bool,
        work: &mut Work,
    ) -> Result<(), ControlledFailure<Self::Error>>
    where
        T: Copy + Send + Sync,
        F: Fn(&T, &T) -> Ordering + Sync;
}

pub(super) struct Serial<'a, C: Control + ?Sized>(pub(super) &'a mut C);
impl<C: Control + ?Sized> Control for Serial<'_, C> {
    type Error = C::Error;
    fn admit(&mut self) -> Result<(), Self::Error> {
        self.0.admit()
    }
    fn poll(&mut self) -> Result<(), Self::Error> {
        self.0.poll()
    }
}

struct PollOnly<'a, C: Control + ?Sized>(&'a mut C);
impl<C: Control + ?Sized> Control for PollOnly<'_, C> {
    type Error = C::Error;
    fn admit(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
    fn poll(&mut self) -> Result<(), Self::Error> {
        self.0.poll()
    }
}

impl<C: Control + ?Sized> Execution for Serial<'_, C> {
    const STAGED: bool = true;
    fn sort<T, F>(
        &mut self,
        items: &mut [T],
        scratch: &mut [T],
        _: Option<&Pool>,
        compare: F,
        charged: bool,
        work: &mut Work,
    ) -> Result<(), ControlledFailure<Self::Error>>
    where
        T: Copy + Send + Sync,
        F: Fn(&T, &T) -> Ordering + Sync,
    {
        control::room(work, if charged { bound(items.len())? } else { 0 })?;
        let (result, count) = if charged {
            sort::serial(items, scratch, compare, self)
        } else {
            sort::serial(items, scratch, compare, &mut PollOnly(self))
        };
        if charged {
            work.compares += count;
        }
        result.map_err(ControlledFailure::Control)
    }
}

impl Execution for Ordinary {
    const STAGED: bool = false;
    fn sort<T, F>(
        &mut self,
        items: &mut [T],
        scratch: &mut [T],
        pool: Option<&Pool>,
        compare: F,
        charged: bool,
        work: &mut Work,
    ) -> Result<(), ControlledFailure<Infallible>>
    where
        T: Copy + Send + Sync,
        F: Fn(&T, &T) -> Ordering + Sync,
    {
        control::room(work, if charged { bound(items.len())? } else { 0 })?;
        let count = sort::sort_with_scratch(items, scratch, pool, compare);
        if charged {
            work.compares += count;
        }
        Ok(())
    }
}

impl<Q: Quota + ?Sized> Execution for MeterControl<'_, '_, '_, Q> {
    const STAGED: bool = true;
    fn prepare_sort(
        &mut self,
        count: usize,
        work: &Work,
    ) -> Result<(), ControlledFailure<Self::Error>> {
        let maximum = bound(count)?;
        control::room(work, maximum)?;
        self.poll().map_err(ControlledFailure::Control)?;
        self.meter
            .bounded(maximum, || ((), 0))
            .map_err(ControlledFailure::Control)
    }

    fn sort<T, F>(
        &mut self,
        items: &mut [T],
        scratch: &mut [T],
        pool: Option<&Pool>,
        compare: F,
        charged: bool,
        work: &mut Work,
    ) -> Result<(), ControlledFailure<Self::Error>>
    where
        T: Copy + Send + Sync,
        F: Fn(&T, &T) -> Ordering + Sync,
    {
        let maximum = if charged { bound(items.len())? } else { 0 };
        control::room(work, maximum)?;
        self.poll().map_err(ControlledFailure::Control)?;
        let cancellation = self.cancellation;
        let observe = || cancellation.map_or(Ok(()), |token| token.poll_deadline());
        let (result, count) = self
            .meter
            .bounded(maximum, || {
                let (result, count) = sort::parallel(items, scratch, pool, compare, &observe);
                ((result, count), if charged { count } else { 0 })
            })
            .map_err(ControlledFailure::Control)?;
        if charged {
            work.compares += count;
        }
        result.map_err(|stop| ControlledFailure::Control(Failure::Stopped(stop)))
    }
}

fn bound(count: usize) -> Result<u64, Refusal> {
    if count < 2 {
        return Ok(0);
    }
    let levels = usize::BITS - (count - 1).leading_zeros();
    u64::try_from(count)
        .ok()
        .and_then(|n| n.checked_mul(u64::from(levels) + 1))
        .ok_or(Refusal::Exhausted)
}
