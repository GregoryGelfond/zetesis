//! Reset existing count cells; Used replay never allocates a knowledge clone.

use super::{Count, Counters};
use crate::regions::reasons::{Event, Refusal};
use zetesis_algebra::Quota;

impl<C: Count> Counters<C> {
    pub(in crate::regions) fn reset_used<Q: Quota + ?Sized>(
        &mut self,
        event: &mut Event<'_, '_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        for cell in &mut self.0 {
            event.visit()?;
            *cell = C::default();
        }
        Ok(())
    }
}
