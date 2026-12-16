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

/// Every process of a run, in the order it runs them, each made when it is
/// reached: a plan is never held whole, however many rounds it has.
///
/// The warmup rounds come first, then the measured rounds. Within a round
/// the cases keep the batch's order, and each case runs every system, one
/// process at a time. The order of the systems turns by one place from one
/// round to the next, warmups counted, so that over as many rounds as there
/// are systems each system runs once in each place and slow drift of the
/// machine falls on every system alike (`docs/0.10.0/bench.md`, section 6).
///
/// Its length is the number of processes it has left.
#[derive(Clone, Debug)]
pub struct Plan {
    warmups: usize,
    cases: usize,
    systems: usize,
    /// The number of the next process, counted from 0.
    next: usize,
    /// The number of processes, `(warmups + rounds) × cases × systems`.
    end: usize,
}

impl Plan {
    /// The plan of `warmups` warmup rounds and `rounds` measured rounds,
    /// each running `cases` cases on `systems` systems; `None` when its
    /// number of processes, `(warmups + rounds) × cases × systems`, is not
    /// a `usize`.
    #[must_use]
    pub fn new(warmups: u32, rounds: NonZeroU32, cases: usize, systems: usize) -> Option<Self> {
        let turns = usize::try_from(u64::from(warmups) + u64::from(rounds.get())).ok()?;
        Some(Self {
            warmups: usize::try_from(warmups).ok()?,
            cases,
            systems,
            next: 0,
            end: turns.checked_mul(cases)?.checked_mul(systems)?,
        })
    }

    /// The process numbered `index`, which is below `end`.
    fn process(&self, index: usize) -> Planned {
        // `index < end` makes every divisor here positive, and the sum
        // `turn + place` at most `turns × systems`, so at most `end`.
        let turn = index / (self.cases * self.systems);
        let place = index % self.systems;
        let (role, round) = if turn < self.warmups {
            (Role::Warmup, turn)
        } else {
            (Role::Measured, turn - self.warmups)
        };
        Planned {
            case: (index / self.systems) % self.cases,
            system: (turn + place) % self.systems,
            role,
            round: u32::try_from(round + 1)
                .expect("a round is numbered within its role's u32 count"),
        }
    }
}

impl Iterator for Plan {
    type Item = Planned;

    fn next(&mut self) -> Option<Planned> {
        if self.next == self.end {
            return None;
        }
        let process = self.process(self.next);
        self.next += 1;
        Some(process)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.end - self.next;
        (left, Some(left))
    }
}

impl ExactSizeIterator for Plan {}
