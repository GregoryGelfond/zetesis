//! Bounded attainable-sum refutation after ordinary and lattice propagation.
//!
//! Each undecided grouped condition is independently optional in this
//! relaxation. Its subset sums overapproximate the sums of compatible models,
//! even when conditions are correlated. An empty intersection with the required
//! interval refutes the region; a nonempty intersection establishes nothing.
//!
//! Only offsets below the exclusive upper bound are queried. Positive
//! contributions cannot bring an omitted larger sum or unused tail bit back
//! into that interval.
//! Ascending contributions stop as soon as one retained sum meets the interval:
//! the remaining optional contributions cannot remove that witness.
//! The shifted bits supply that witness directly, without rereading the mask.
//! A witness may leave a partial shift; the whole scratch is then discarded.
//!
//! This is optional pruning, bounded by the existing grouped row's payload.
//! Its requested mask uses no more bytes than that payload, and the attempt gets
//! one logical visit per u64 word of the same payload. Local exhaustion declines
//! the optimization; every actual visit also consumes ordinary narrowing work.
//!
//! A replay of a region cannot refute a row where its narrowing's check did
//! not, which is what lets capture skip a replay after a classical fixed point
//! (`UsedReplayEligibility`). Less precise knowledge has fewer decided
//! conditions and a wider requirement interval. Two grounds cover the outcomes:
//!
//! - A witness persists. A sum that meets the interval at some knowledge meets
//!   the wider interval of any less precise knowledge, whose open conditions
//!   include every condition decided since. So a check that met a witness
//!   cannot refute there. A row with no plan either has only unit coefficients
//!   or a mask too wide for its allowance, which stay so at less precise
//!   knowledge, or has an endpoint that is already a witness, which persists.
//! - A refutation needs no more visits as knowledge grows. It scans every term
//!   up to the stop: a narrower interval needs fewer words and stops at a
//!   smaller coefficient, and a decided condition skips its shift. A replay
//!   pays every visit an ordinary check pays at equal knowledge, the allocation
//!   visit included even when its inherited mask fits. So a refutation that a
//!   replay could complete within the row's fixed allowance would have
//!   completed in the narrowing, and a check the narrowing declined for want of
//!   visits cannot refute in the replay.
//!
//! The defensive decline for an allocator that over-allocates the mask is not a
//! want of visits, so the second ground does not cover it: a replay may still
//! refute that row, and the skip can then forgo an optional core, never certify
//! an unsound one.
//!
//! Allocation, global work refusal, cancellation and deadlines remain typed
//! failures. No condition-dependent result or proof is retained between calls.

#[cfg(test)]
use zetesis_algebra::Failure;
use zetesis_algebra::Quota;

use crate::regions::{Count, Meter, Narrower, NarrowingState, Step, bit};
use zetesis_algebra::{Stop, words::Words};

use super::{Row, State};
use crate::regions::reason_hooks::{Hooks, NoLog, Visits};

const WORD_BITS: usize = u64::BITS as usize;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy)]
struct Plan {
    lower: usize,
    maximum: usize,
    words: usize,
    visits: usize,
}

impl Plan {
    /// A representation choice, not an advance debit of unvisited work.
    fn for_row(row: &Row, state: State) -> Option<Self> {
        if !row.has_nonunit_coefficient() || !state.has_residual_interval() {
            return None;
        }
        let lower = usize::try_from(state.lower.checked_sub(state.known)?).ok()?;
        let maximum =
            usize::try_from(state.upper?.checked_sub(state.known)?.checked_sub(1)?).ok()?;
        let words = (maximum / WORD_BITS).checked_add(1)?;
        let bytes = row.terms.len().checked_mul(size_of::<(usize, i128)>())?;
        let visits = bytes / size_of::<u64>();
        // Keep the conservative admission margin beyond zeroing: allocation,
        // the seed, one coefficient, one shifted source word and a spare visit.
        // This is not an advance charge; only actual visits consume the budget.
        (words.checked_add(5)? <= visits).then_some(Self {
            lower,
            maximum,
            words,
            visits,
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
enum AttemptFailure<E> {
    Declined,
    Stopped(E),
}

impl<E: From<Stop>> From<Stop> for AttemptFailure<E> {
    fn from(stop: Stop) -> Self {
        Self::Stopped(stop.into())
    }
}

struct Allowance<'a, 'q, Q: Quota + ?Sized, H: Visits = NoLog> {
    remaining: u64,
    work: &'a mut Meter<'q, Q>,
    hooks: &'a mut H,
}

impl<Q: Quota + ?Sized, H: Visits> Allowance<'_, '_, Q, H> {
    fn tick(&mut self) -> Result<(), AttemptFailure<H::Error<Q::Error>>> {
        if self
            .hooks
            .visit_within(self.work, &mut self.remaining)
            .map_err(AttemptFailure::Stopped)?
        {
            Ok(())
        } else {
            Err(AttemptFailure::Declined)
        }
    }
}

impl<W: Count, C: crate::regions::ReadingClass, H: Hooks> NarrowingState<'_, W, C, H> {
    /// Called only when the preceding residual check left all queues drained.
    /// No deductions are published by this operation.
    pub(in crate::regions) fn threshold_possible_sums<Q: Quota + ?Sized>(
        &mut self,
        index: &Narrower,
        row: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<Step, H::Error<Q::Error>> {
        let data = &index.thresholds.rows[row];
        let Some(plan) = Plan::for_row(data, self.known.thresholds[row]) else {
            return Ok(Step::Unchanged);
        };
        debug_assert!(
            self.lists.nodes.is_empty()
                && self.lists.threshold_rows.is_empty()
                && self.lists.heads.is_empty(),
            "possible sums require drained mandatory events"
        );
        let result = attempt(
            data,
            &self.known.sure,
            &self.known.never,
            &mut self.lists.possible_sums,
            plan,
            &mut Allowance {
                remaining: plan.visits as u64,
                work,
                hooks: &mut self.hooks,
            },
        );
        self.lists.possible_sums.storage_mut().clear();
        match result {
            Ok(Step::Contradiction) => self.row_contradiction(index, row, work),
            Ok(step) => Ok(step),
            Err(AttemptFailure::Declined) => Ok(Step::Unchanged),
            Err(AttemptFailure::Stopped(stop)) => Err(stop),
        }
    }
}

fn attempt<Q: Quota + ?Sized, H: Visits>(
    row: &Row,
    sure: &[u64],
    never: &[u64],
    words: &mut Words<u64>,
    plan: Plan,
    allowance: &mut Allowance<'_, '_, Q, H>,
) -> Result<Step, AttemptFailure<H::Error<Q::Error>>> {
    prepare(words, plan, allowance)?;
    let mut maximum = 0;
    for term in row.terms.iter().rev() {
        allowance.tick()?;
        let (condition, weight) = *term;
        // The remaining coefficients are at least this large. Their positive
        // shifts cannot add a sum inside the retained interval.
        if weight > plan.maximum as i128 {
            break;
        }
        if bit(sure, condition) || bit(never, condition) {
            continue;
        }
        let weight = usize::try_from(weight).map_err(|_| Stop::InvalidProgram)?;
        let source_words = maximum / WORD_BITS + 1;
        // Zero is below lower, and each earlier shift found no interval bit.
        // Only this translated copy can supply the first witness. It merely
        // declines optional pruning, never proves a compatible model. A hit
        // may leave the shift incomplete; no later code consumes that scratch.
        if zetesis_algebra::words::union_shifted_until_hit(
            words,
            source_words,
            weight,
            plan.lower..=plan.maximum,
            &mut || allowance.tick(),
        )? {
            return Ok(Step::Unchanged);
        }
        maximum = maximum.saturating_add(weight).min(plan.maximum);
    }
    // Every open contribution fitting the interval was considered. No allowed
    // bit appeared, so even the independent-condition relaxation has no model.
    Ok(Step::Contradiction)
}

fn prepare<Q: Quota + ?Sized, H: Visits>(
    words: &mut Words<u64>,
    plan: Plan,
    allowance: &mut Allowance<'_, '_, Q, H>,
) -> Result<(), AttemptFailure<H::Error<Q::Error>>> {
    words.storage_mut().clear();
    let short = words.capacity() < plan.words;
    // A replay pays the allocation visit even when its inherited mask fits.
    if short || H::BOUNDED {
        allowance.tick()?;
    }
    if short {
        if H::BOUNDED {
            return Err(AttemptFailure::Stopped(H::declined(
                crate::regions::reasons::Decline::Capacity,
            )));
        }
        // These values have no authority outside one attempt. Releasing an
        // undersized allocation first avoids old/replacement payload overlap.
        *words = Words::new(Vec::new());
        words
            .storage_mut()
            .try_reserve_exact(plan.words)
            .map_err(|_| Stop::Allocation)?;
        // Admission uses actual capacity, including allocator over-allocation.
        if words.capacity() > plan.visits {
            *words = Words::new(Vec::new());
            return Err(AttemptFailure::Declined);
        }
    }
    for _ in 0..plan.words {
        allowance.tick()?;
        words.storage_mut().push(0);
    }
    allowance.tick()?;
    words[0] = 1;
    Ok(())
}
