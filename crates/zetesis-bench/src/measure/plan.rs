//! The order of a run's processes, apart from running them.

use std::num::NonZeroU32;

use crate::report::Role;

/// One process a run will start: a case, a system, a round and its role.
/// `case` and `system` index the batch's cases and the run file's systems.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Planned {
    /// The case, by its position in the batch.
    pub case: usize,
    /// The system, by its position in the run file.
    pub system: usize,
    /// Warmup or measured.
    pub role: Role,
    /// The round, counted from 1 within its role.
    pub round: u32,
}

/// Every process of a run, in the order it runs them.
///
/// The warmup rounds come first, then the measured rounds. Within a round
/// the cases keep the batch's order, and each case runs every system, one
/// process at a time. The order of the systems turns by one place from one
/// round to the next, warmups counted, so that over as many rounds as there
/// are systems each system runs once in each place and slow drift of the
/// machine falls on every system alike (`docs/0.10.0/bench.md`, section 6).
///
/// The plan holds `(warmups + rounds) × cases × systems` processes.
#[must_use]
pub fn plan(warmups: u32, rounds: NonZeroU32, cases: usize, systems: usize) -> Vec<Planned> {
    let warmup = (1..=warmups).map(|round| (Role::Warmup, round));
    let measured = (1..=rounds.get()).map(|round| (Role::Measured, round));
    warmup
        .chain(measured)
        .enumerate()
        .flat_map(|(turn, (role, round))| {
            (0..cases).flat_map(move |case| {
                (0..systems).map(move |place| Planned {
                    case,
                    system: (turn + place) % systems,
                    role,
                    round,
                })
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
