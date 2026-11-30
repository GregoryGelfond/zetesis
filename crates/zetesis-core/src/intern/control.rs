//! Admission before native operations, separate from uncharged control polls.

use std::convert::Infallible;

use zetesis_algebra::{CancellationPoll, Failure, Meter, Quota};

use super::{Refusal, Work};

/// A caller's nonrefundable native-operation admission and independent control.
///
/// An accepted `admit` is immediately followed by one counted native operation.
/// `poll` observes cancellation/deadlines without consuming a work unit. A
/// callback cannot make a comparator, allocator or hash-table primitive itself
/// preemptible; each must terminate. Internal data-sized copies poll in chunks.
pub trait Control {
    /// The caller's unchanged typed failure.
    type Error;
    /// Admit one operation before it executes. Accepted units are not refunded.
    /// # Errors
    /// Returns the caller's exact refusal without admitting that operation.
    fn admit(&mut self) -> Result<(), Self::Error>;
    /// Observe control without adding work.
    /// # Errors
    /// Returns the caller's exact cancellation, deadline or control failure.
    fn poll(&mut self) -> Result<(), Self::Error>;
}

/// A native failure or the caller's exact admission/control failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlledFailure<E> {
    /// Identity, storage, allocation or finite receipt exhaustion.
    Native(Refusal),
    /// The caller refused the next operation or control observation.
    Control(E),
}

impl<E> From<Refusal> for ControlledFailure<E> {
    fn from(value: Refusal) -> Self {
        Self::Native(value)
    }
}

pub(super) struct Ordinary;

impl Control for Ordinary {
    type Error = Infallible;
    fn admit(&mut self) -> Result<(), Infallible> {
        Ok(())
    }
    fn poll(&mut self) -> Result<(), Infallible> {
        Ok(())
    }
}

pub(super) fn ordinary<T>(result: Result<T, ControlledFailure<Infallible>>) -> Result<T, Refusal> {
    match result {
        Ok(value) => Ok(value),
        Err(ControlledFailure::Native(error)) => Err(error),
        Err(ControlledFailure::Control(never)) => match never {},
    }
}

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Hash,
    Probe,
    Compare,
    Write,
}

/// Check all receipt arithmetic before asking for an irreversible permit.
pub(super) fn room(work: &Work, maximum: u64) -> Result<(), Refusal> {
    work.hashed
        .checked_add(work.probes)
        .and_then(|n| n.checked_add(work.compares))
        .and_then(|n| n.checked_add(work.written))
        .and_then(|n| n.checked_add(maximum))
        .ok_or(Refusal::Exhausted)
        .map(|_| ())
}

pub(super) fn step<C: Control + ?Sized>(
    control: &mut C,
    work: &mut Work,
    kind: Kind,
) -> Result<(), ControlledFailure<C::Error>> {
    room(work, 1)?;
    if work.total().is_multiple_of(zetesis_algebra::POLL_INTERVAL) {
        control.poll().map_err(ControlledFailure::Control)?;
    }
    control.admit().map_err(ControlledFailure::Control)?;
    match kind {
        Kind::Hash => work.hashed += 1,
        Kind::Probe => work.probes += 1,
        Kind::Compare => work.compares += 1,
        Kind::Write => work.written += 1,
    }
    Ok(())
}

/// Chunk size is a control bound in elements, not a new work tariff.
pub(super) const COPY: usize = 256;

pub(super) fn copy<T: Copy, C: Control + ?Sized>(
    output: &mut [T],
    input: &[T],
    control: &mut C,
) -> Result<(), C::Error> {
    assert_eq!(
        output.len(),
        input.len(),
        "a native copy has equal source and destination spans"
    );
    for (out, input) in output.chunks_mut(COPY).zip(input.chunks(COPY)) {
        control.poll()?;
        out.copy_from_slice(input);
    }
    Ok(())
}

pub(super) fn extend<T: Copy, C: Control + ?Sized>(
    output: &mut Vec<T>,
    input: &[T],
    control: &mut C,
) -> Result<(), C::Error> {
    for input in input.chunks(COPY) {
        control.poll()?;
        output.extend_from_slice(input);
    }
    Ok(())
}

pub(super) struct MeterControl<'a, 'q, 'c, Q: Quota + ?Sized> {
    pub(super) meter: &'a mut Meter<'q, Q>,
    pub(super) cancellation: Option<CancellationPoll<'c>>,
}

impl<Q: Quota + ?Sized> Control for MeterControl<'_, '_, '_, Q> {
    type Error = Failure<Q::Error>;
    fn admit(&mut self) -> Result<(), Self::Error> {
        self.meter.tick()
    }
    fn poll(&mut self) -> Result<(), Self::Error> {
        if let Some(control) = self.cancellation {
            control.poll_deadline().map_err(Failure::Stopped)?;
        }
        self.meter.poll().map_err(Failure::Stopped)
    }
}

#[cfg(test)]
mod tests;
