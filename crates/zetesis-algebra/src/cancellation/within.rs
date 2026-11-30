//! An optional ceiling on the same performed-work receipt. The effective
//! admitted bound handles the hot path; source checks occur at refills.

use super::{Failure, Meter, Quota, Stop};

#[derive(Debug)]
pub(super) struct Scope {
    /// Wide so a source allowance beyond the global counter's range does not
    /// turn global counter overflow into an optional refusal.
    ceiling: u128,
    pub(super) admitted: u64,
    exhausted: bool,
    inherited: bool,
}

impl Scope {
    pub(super) fn effective(&self) -> u64 {
        u64::try_from(u128::from(self.admitted).min(self.ceiling))
            .expect("effective admission fits the original u64 grant")
    }
}

pub(super) fn check(scope: &mut Option<Scope>, charged: u64, amount: u64) -> Result<(), Stop> {
    if let Some(scope) = scope
        && u128::from(charged) + u128::from(amount) > scope.ceiling
    {
        scope.exhausted = true;
        return Err(Stop::WorkLimit);
    }
    Ok(())
}

impl<Q: Quota + ?Sized> Meter<'_, Q> {
    /// Run an optional operation under a source's remaining work allowance.
    ///
    /// The callback receives this same meter, with its original performed
    /// count, quota and control view. It returns `Some` on success or `None`
    /// when this source ceiling refuses a charge. Zero returns `None` without
    /// calling the callback. Ordinary tick polling retains its original order;
    /// the source refusal precedes a new quota reservation. A bounded kernel
    /// must fit both allowances before running, and records only actual work.
    ///
    /// The source allowance decreases by the performed count difference on
    /// every outcome. Previously admitted unused global permits remain owned
    /// by this meter; leaving the scope does not reserve, refund or poll.
    /// Nested operations debit each containing allowance by the same prefix.
    /// An enclosing source refusal is transported to its enclosing scope;
    /// equal nested ceilings belong to the inner scope. An unrepresentable
    /// bounded request retains global counter-overflow precedence. Otherwise
    /// an insufficient source allowance precedes a new global reservation.
    /// The callback must retain this meter's identity and propagate a refused
    /// operation before using the meter again.
    /// While scoped, `remaining` and a local meter's `limit` expose the
    /// effective bound. Scope metadata is stack storage, not another account.
    ///
    /// # Errors
    /// Preserves caller quota errors, global work refusal, allocation and
    /// control stops. Only a `WorkLimit` originating at this scope's admission
    /// boundary is converted to `None`; a callback must propagate that refusal
    /// before attempting further work or replacing it with another failure.
    ///
    /// # Panics
    /// Panics if the callback replaces this meter, which violates the identity
    /// precondition. Ordinary unwinding restores the containing admitted bound
    /// without refunding grants or fabricating a bounded kernel's missing
    /// actual-work receipt. After such a kernel unwinds, the meter and source
    /// allowance are not a reusable completed receipt; abandon that attempt
    /// under the original account's conservative panic policy.
    pub fn within<T>(
        &mut self,
        remaining: &mut u64,
        operation: impl FnOnce(&mut Self) -> Result<T, Failure<Q::Error>>,
    ) -> Result<Option<T>, Failure<Q::Error>> {
        if *remaining == 0 {
            return Ok(None);
        }
        let before = self.charged();
        let local = u128::from(before) + u128::from(*remaining);
        let previous = self.scope.take();
        let inherited = previous.as_ref().is_some_and(|scope| scope.ceiling < local);
        let ceiling = previous
            .as_ref()
            .map_or(local, |scope| scope.ceiling.min(local));
        let admitted = previous.as_ref().map_or(self.limit, |scope| scope.admitted);
        let current = Scope {
            ceiling,
            admitted,
            exhausted: false,
            inherited,
        };
        self.limit = current.effective();
        self.scope = Some(current);
        let guard = Guard {
            meter: self,
            remaining,
            before,
            previous,
        };
        let result = operation(guard.meter);
        let declined = guard
            .meter
            .scope
            .as_ref()
            .is_some_and(|scope| scope.exhausted && !scope.inherited);
        drop(guard);
        match result {
            Err(Failure::Stopped(Stop::WorkLimit)) if declined => Ok(None),
            result => result.map(Some),
        }
    }
}

struct Guard<'m, 'q, Q: Quota + ?Sized> {
    meter: &'m mut Meter<'q, Q>,
    remaining: &'m mut u64,
    before: u64,
    previous: Option<Scope>,
}

impl<Q: Quota + ?Sized> Drop for Guard<'_, '_, Q> {
    fn drop(&mut self) {
        let current = self.meter.scope.take().expect("active source scope");
        *self.remaining -= self.meter.charged() - self.before;
        self.meter.limit = if let Some(previous) = &mut self.previous {
            previous.admitted = current.admitted;
            previous.exhausted |= current.exhausted && current.inherited;
            previous.effective()
        } else {
            current.admitted
        };
        self.meter.scope = self.previous.take();
    }
}
