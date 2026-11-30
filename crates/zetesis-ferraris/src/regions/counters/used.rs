//! Neutral counts a Used replay initializes on first touch.
//!
//! A replay reuses the abandoned knowledge's count cells without clearing
//! them. A chain whose tag is clear has logical count zero whatever its cell
//! holds; a set tag says the cell holds this pass's exact count of processed
//! neutral operands. Counts never follow from truth masks, whose bits run
//! ahead of their queued events. Tags are initialization state only: never
//! facts, assumptions, absorbing witnesses or reason premises.
//!
//! Cost: a pass charges one visit per tag word it clears and one per chain it
//! first touches. A pass that touches every one of `C` chains therefore costs
//! `ceil(C / 64) + C` visits, against the eager reset's `C`. The tags retain
//! `8 * ceil(C / 64)` bytes, under the event's byte ceiling, until the logged
//! closure ends; the attempt's peak keeps them.

use super::{Count, Counters};
use zetesis_algebra::words::Words;

/// One tag per chain, owned by one capture event and shared by its passes.
/// Clearing every tag represents the eager reset of every count to zero.
#[derive(Debug, Default)]
pub(in crate::regions) struct Initialized(Words<u64>);

impl Initialized {
    /// Owns an admitted, still empty word buffer; the reset that starts each
    /// pass fills or clears it under charged visits.
    pub(in crate::regions) fn new(words: Vec<u64>) -> Self {
        Self(Words::new(words))
    }

    /// The tag words a pass clears before it reads any count.
    pub(in crate::regions) fn words_mut(&mut self) -> &mut Vec<u64> {
        self.0.storage_mut()
    }

    /// Actual payload capacity; the owning token accounts its header.
    pub(in crate::regions) fn allocated_bytes(&self) -> u128 {
        self.0.capacity() as u128 * size_of::<u64>() as u128
    }

    /// Bring the chain's cell to its logical count before a read or update.
    /// `admit` charges a first touch before the cell is zeroed; the tag is
    /// published only after that write, so a refused admission leaves both
    /// unpublished and the count still reads zero on a fresh pass. A tagged
    /// cell is never zeroed again within its pass.
    pub(in crate::regions) fn touch<C: Count, E>(
        &mut self,
        counts: &mut Counters<C>,
        chain: usize,
        admit: impl FnOnce() -> Result<(), E>,
    ) -> Result<(), E> {
        if !self.0.contains(chain) {
            admit()?;
            counts.0[chain] = C::default();
            self.0.insert(chain);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
