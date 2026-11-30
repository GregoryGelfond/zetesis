//! Reset pending witness work without clearing reusable generation marks.
//!
//! Every mark consumer starts a new traversal through `begin_with`; the sole
//! external membership query follows a successful complete cone marking. That
//! boundary advances the generation, or charges a complete clear before wrapping.
//! Keeping marks here supplies no current-walk evidence, including after a
//! refused traversal or an interrupted wrap. Queue resets retain their charges.

use super::Scratch;
use crate::regions::flag_words;
use crate::regions::reasons::{Event, Refusal};
use crate::regions::used_reset::{clear, zero_words};
use zetesis_algebra::Quota;

impl Scratch {
    pub(in crate::regions) fn reset_used<Q: Quota + ?Sized>(
        &mut self,
        chains: usize,
        event: &mut Event<'_, '_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        clear(&mut self.stack, event)?;
        clear(&mut self.frames, event)?;
        clear(&mut self.leaves, event)?;
        clear(&mut self.candidates, event)?;
        clear(&mut self.dirty, event)?;
        zero_words(self.pending.storage_mut(), flag_words(chains), event)
    }
}

#[cfg(test)]
mod tests;
