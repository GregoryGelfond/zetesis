//! Counted in-place threshold reset for an abandoned Used capture workspace.

use super::{State, Thresholds};
use crate::regions::reasons::{Event, Refusal};
use zetesis_algebra::{Quota, Stop};

impl Thresholds {
    /// Restore exactly `Row::state` without allocating or retaining prior bounds.
    /// A partial reset is unusable and the enclosing optional replay declines or
    /// propagates its typed failure; it is never published as fresh knowledge.
    pub(in crate::regions) fn reset_used<Q: Quota + ?Sized>(
        &self,
        states: &mut [State],
        event: &mut Event<'_, '_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        if states.len() != self.rows.len() {
            return Err(Stop::InvalidProgram.into());
        }
        for (row, state) in self.rows.iter().zip(states) {
            event.visit()?;
            state.known = 0;
            event.visit()?;
            state.possible = row.total;
            event.visit()?;
            state.lower = 0;
            event.visit()?;
            state.upper = None;
            event.visit()?;
            state.sure_guard = 0;
            event.visit()?;
            state.never_guard = row.guards.len();
            event.visit()?;
            state.true_term = 0;
            event.visit()?;
            state.false_term = 0;
        }
        Ok(())
    }
}
