//! Candidate entry state and typed refusal for the shared algebra frontier.
//!
//! All deque, publication, idle and receipt behavior belongs to the one generic
//! frontier. This module supplies only candidate-owned allocation metadata and
//! the existing semantic conversion from `Stop` to `Incomplete`.

use std::collections::VecDeque;

use zetesis_algebra::search::frontier::{Frontier, Payload, reserve_entries};

pub(super) use zetesis_algebra::search::frontier::{Attempt, Busy, Termination};

use super::conditions::CandidateKnowledge;
use crate::Incomplete;

#[cfg(test)]
mod tests;

/// A candidate interval and its lineage, using the shared entry policy.
pub(super) type Pending = zetesis_algebra::partial_interpretation::Pending<CandidateKnowledge>;

impl Payload for CandidateKnowledge {
    fn allocated_bytes(&self) -> u128 {
        Self::allocated_bytes(self)
    }
}

/// Pending entries below a deque's newest that keep their knowledge; older
/// ones are shed ([`CandidateKnowledge::shed`]) and recompute it when visited.
/// Each kept copy is one closure state of the theory, so a depth-first walk
/// keeps at most this many per worker instead of one per open split.
pub(super) const KEPT_KNOWLEDGE: usize = 64;

/// Shed one pending entry's knowledge.
pub(super) fn shed(entry: &mut Pending) {
    entry.state.shed();
}

/// The sole frontier protocol specialized to candidate state and solver errors.
pub(super) type RegionFrontier = Frontier<Pending, Incomplete>;

/// Preserve the caller's typed allocation refusal at the shared reservation.
pub(super) fn reserve_regions(
    queue: &mut VecDeque<Pending>,
    additional: usize,
) -> Result<(), Incomplete> {
    reserve_entries(queue, additional)
}
