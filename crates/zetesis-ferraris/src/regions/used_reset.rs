//! Fresh producer-free original closure state in already owned buffers. Every overwritten
//! cell, source incidence and queue truncation uses the same event Meter; truncating a
//! queue is one visit whatever its length (`clear`).
//! Failure abandons this already-refuted region's knowledge, never reuses a
//! partially reset mask as a premise. No operation reserves or grows capacity:
//! the capture admits its first-touch tags before the first reset.

use super::counters::Initialized;
use super::reasons::{Decline, Event, Refusal};
use super::{CommonScratch, Count, Known, Narrower, flag_words};
use zetesis_algebra::{Quota, Stop};

/// Empty a queue of plain entries, keeping its capacity. `Copy` entries have
/// no destructor, so truncation is one operation whatever the length: one
/// admitted visit for a nonempty queue and none for an empty one. A refused
/// visit leaves the queue as it was.
pub(super) fn clear<T: Copy, Q: Quota + ?Sized>(
    entries: &mut Vec<T>,
    event: &mut Event<'_, '_, Q>,
) -> Result<(), Refusal<Q::Error>> {
    if !entries.is_empty() {
        event.visit()?;
        entries.clear();
    }
    Ok(())
}

pub(super) fn push<T, Q: Quota + ?Sized>(
    entries: &mut Vec<T>,
    entry: T,
    event: &mut Event<'_, '_, Q>,
) -> Result<(), Refusal<Q::Error>> {
    if entries.len() == entries.capacity() {
        return Err(Refusal::Declined(Decline::Capacity));
    }
    event.visit()?;
    entries.push(entry);
    Ok(())
}

pub(super) fn zero_words<Q: Quota + ?Sized>(
    words: &mut Vec<u64>,
    length: usize,
    event: &mut Event<'_, '_, Q>,
) -> Result<(), Refusal<Q::Error>> {
    if length > words.capacity() {
        return Err(Refusal::Declined(Decline::Capacity));
    }
    for word in words.iter_mut() {
        event.visit()?;
        *word = 0;
    }
    while words.len() < length {
        push(words, 0, event)?;
    }
    Ok(())
}

impl Narrower {
    pub(super) fn reset_used<C: Count, Q: Quota + ?Sized>(
        &self,
        known: &mut Known<C>,
        common: &mut CommonScratch,
        initialized: &mut Initialized,
        event: &mut Event<'_, '_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        if known.unknown.len() != self.atom_nodes.len()
            || known.neutral_operands.len() != self.chains.len()
            || known.thresholds.len() != self.thresholds.rows.len()
        {
            return Err(Stop::InvalidProgram.into());
        }
        for word in known.masks.words.storage_mut() {
            event.visit()?;
            *word = 0;
        }
        // Semantic neutral counts restart at zero by clearing their tags: the
        // first pass fills the admitted words, a later pass clears them. Each
        // count cell is initialized on its first touch in the replay.
        zero_words(
            initialized.words_mut(),
            flag_words(self.chains.len()),
            event,
        )?;
        // Split preference never runs in either producer-free Used replay.
        // Keep the abandoned ranking cells: bounded revisit also omits their
        // decrement paths. Semantic neutral counters above still start at zero.
        self.thresholds.reset_used(&mut known.thresholds, event)?;
        // Both callers replay OriginalSubject::new(theory, None). Clearing
        // heads/pending below and having no producers make support_progress
        // unreachable; retain its abandoned cursor storage without reading it.
        // This is not a fresh state for a later producer-bearing closure.
        event.visit()?;
        known.seeded = false;
        event.visit()?;
        known.founded_closed = false;
        event.visit()?;
        known.shortened = false;
        clear(&mut common.learned, event)?;
        clear(&mut common.nodes, event)?;
        clear(&mut common.heads, event)?;
        clear(&mut common.threshold_rows, event)?;
        clear(&mut common.residual_rows, event)?;
        clear(&mut common.residual_suffix, event)?;
        clear(common.possible_sums.storage_mut(), event)?;
        zero_words(
            common.pending.storage_mut(),
            flag_words(self.atom_nodes.len()),
            event,
        )?;
        let rows = self.thresholds.rows.len();
        let threshold_rows = if self.thresholds.has_relations() {
            rows
        } else {
            0
        };
        let residual_rows = if self.thresholds.has_residuals() {
            rows
        } else {
            0
        };
        zero_words(
            common.pending_thresholds.storage_mut(),
            flag_words(threshold_rows),
            event,
        )?;
        zero_words(
            common.pending_residuals.storage_mut(),
            flag_words(residual_rows),
            event,
        )?;
        let witness_chains = if self.witness_chains.is_empty() {
            0
        } else {
            self.chains.len()
        };
        common.witnesses.reset_used(witness_chains, event)?;
        event.visit()?;
        common.matching = false;
        event.visit()?;
        common.match_dirty = false;
        // Ordinary early refutation may leave local support collection active.
        // end_local writes exactly its collecting flag; subsequent record_false
        // notifications return before reading/mutating support queues. Neither
        // replay has a producer inventory or may use these retained facts.
        event.visit()?;
        common.founded.end_local();
        Ok(())
    }
}

#[cfg(test)]
mod tests;
