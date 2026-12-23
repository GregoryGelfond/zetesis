//! Shared entry classification and the search: a scalar traversal covering a
//! candidate region.
//!
//! A region decides some atoms in, some out, and leaves the rest open; its
//! candidates are the sets that agree with its decisions, the `Region` of
//! `Search.lean` indexed over the atoms of a root. The traversal follows the
//! coverage tree of that chapter
//! with a stack: a region is narrowed by a caller-supplied narrowing, and
//! is then refuted, total when every atom is decided, or divided by choosing
//! the open atom its narrowing preferred or else its highest open atom. By
//! default the cut branch is visited before the held one;
//! [`Search::with_held_first`] reverses that preference. With the default
//! branch order, no atom preference and a narrowing that defers no region, the
//! total regions follow a binary counter over the atoms with atom zero as its
//! low bit (`Region.split_partition` and `Region.split_disjoint` of
//! `Search.lean`).
//!
//! The narrowing is the caller's: on the formula route it is the theory's
//! readings. The traversal only requires that a narrowing never
//! removes an accepted candidate from the region and never refutes a region
//! holding one; each visit then keeps every accepted candidate of the root
//! in exactly one region still to visit or visited as a total region.
//!
//! Termination: a visit pops one region and pushes at most two, each with
//! one more atom decided, so the number of regions ever pushed is bounded by
//! twice the number of candidates of the root.

pub mod frontier;

#[cfg(test)]
mod tests;

use crate::{
    Stop,
    partial_interpretation::{Narrowing, PartialInterpretation, Pending},
};

/// The next action of an inspected, narrowed entry. The variants have their
/// names of record from ruling 0020.
///
/// A total region is a candidate, not an accepted answer set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Inconsistent: the narrowing showed that no member of the family sought
    /// lies in the region.
    Inconsistent,
    /// Total: every atom is true or false.
    Total,
    /// Choose this undefined atom: its two refinements, the atom false and
    /// the atom true, partition the region.
    Choose(usize),
}

/// Inspect an entry after its caller has completed and accounted narrowing.
///
/// Refutation takes precedence over every shape of region. Otherwise a decided
/// region is total, and for an open region the step chooses the entry's
/// existing preference or highest-open fallback.
///
/// This is the allocation-free classification shared by the scalar, parallel,
/// slate and published-query schedules. It reads no theory, invokes no semantic
/// checker, consumes no entry, and performs no resource admission. The caller
/// retains its narrowing, receipt-publication and choice-admission order. The
/// atom of a returned [`Step::Choose`] is open in the inspected entry; mutating
/// that interval afterwards requires inspection again before consuming the
/// choice.
#[must_use]
pub fn inspect<S>(entry: &Pending<S>, narrowing: Narrowing) -> Step {
    match narrowing {
        Narrowing::Inconsistent => Step::Inconsistent,
        Narrowing::Fixed { .. } => entry.split_atom().map_or(Step::Total, Step::Choose),
    }
}

/// A candidate, with what the caller carried alongside it: a total partial
/// interpretation that the search produced and that is not yet verified to
/// belong to the family sought, such as the answer sets of a program or the
/// counterexamples of a candidate. The name is the name of record of ruling
/// 0020, a term of this project that the manual's glossary defines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate<S = ()>(
    /// The total partial interpretation: every atom is true or false.
    pub PartialInterpretation,
    /// The caller's state at this candidate.
    pub S,
);

/// The regions a traversal visited, by outcome.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RegionStatistics {
    /// Regions popped and narrowed, the root included.
    pub regions: usize,
    /// Regions whose narrowing refuted them.
    pub refuted: usize,
    /// Regions visited as leaves: every atom decided, one candidate each.
    pub leaves: usize,
}

impl RegionStatistics {
    /// The regions split since `before`: every region visited that was
    /// neither refuted nor a leaf.
    #[must_use]
    pub fn splits_since(self, before: Self) -> usize {
        (self.regions - before.regions)
            - (self.refuted - before.refuted)
            - (self.leaves - before.leaves)
    }
}

/// A retained-state window and the operation that sheds state beyond it.
type Recompute<S> = (usize, fn(&mut S));

/// The search, by its name of record in ruling 0020: the coverage tree of a
/// root partial interpretation, walked depth first. Each region carries the
/// caller's state `S`, what the narrowing knows about the region; a split
/// clones it into both children, so that a child starts from its parent's
/// knowledge and the regions share nothing.
#[derive(Clone, Debug)]
pub struct Search<S = ()> {
    /// The regions still to visit with their state, the next on top.
    regions: Vec<Pending<S>>,
    /// Visit the held child first at future splits; queued entries keep their order.
    held_first: bool,
    /// The caller narrowed the root before the traversal began, so it is
    /// not narrowed again.
    narrowed_root: bool,
    /// Keep the state of at most this many pending entries below the newest;
    /// older entries' state is shed by the given operation.
    recompute: Option<Recompute<S>>,
    statistics: RegionStatistics,
    /// Deferrals since a region was last visited in place: at most one per
    /// pending entry, so a full cycle of deferrals ends them.
    deferrals: usize,
}

impl Search {
    /// A traversal of every candidate of the root, carrying nothing.
    #[must_use]
    pub fn new(root: PartialInterpretation) -> Self {
        Self::with_state(root, ())
    }
}

impl<S> Search<S> {
    /// A traversal of every candidate of the root, carrying `state` with the
    /// root. The caller's copy operation supplies each later sibling's state.
    #[must_use]
    pub fn with_state(root: PartialInterpretation, state: S) -> Self {
        Self::with_entry(Pending::new(root, state))
    }

    /// Retain the state of at most `window` pending entries below the newest:
    /// at each split, the entries that fall further below have their state
    /// replaced by `shed`, which must leave a state the caller's narrowing
    /// accepts for any region and recomputes from that region's decisions.
    /// Regions, their order and the visited family are unchanged; only
    /// retained state and the later narrowing work change.
    #[must_use]
    pub fn with_recomputation(mut self, window: usize, shed: fn(&mut S)) -> Self {
        self.recompute = Some((window, shed));
        self
    }

    /// Begin with an owned pending entry, retaining its knowledge and preference.
    #[must_use]
    pub fn with_entry(root: Pending<S>) -> Self {
        Self {
            regions: vec![root],
            held_first: false,
            narrowed_root: false,
            recompute: None,
            statistics: self::RegionStatistics::default(),
            deferrals: 0,
        }
    }

    /// A traversal of every candidate of a root the caller has narrowed
    /// already. The root is classified without another narrowing: it is a
    /// leaf when fully decided and otherwise split. Every region below it
    /// is narrowed by the caller's narrowing.
    #[must_use]
    pub fn with_narrowed_root(root: Pending<S>) -> Self {
        Self {
            narrowed_root: true,
            ..Self::with_entry(root)
        }
    }

    /// Visit the held child before the cut child at subsequent splits.
    ///
    /// The default visits cut first. Both children retain the same independent
    /// copies of their parent's state and cover the same disjoint partition.
    /// This changes no narrowing, work limit or failure behavior.
    /// Already queued regions keep their order; choose this before the first
    /// pull for a consistent held-first traversal. The extra state is one flag.
    #[must_use]
    pub const fn with_held_first(mut self) -> Self {
        self.held_first = true;
        self
    }

    /// The regions visited so far, by outcome.
    #[must_use]
    pub const fn statistics(&self) -> RegionStatistics {
        self.statistics
    }

    /// The regions still to visit.
    #[must_use]
    pub fn pending(&self) -> usize {
        self.regions.len()
    }

    /// Surrender the regions still to visit with their state, the oldest
    /// first, so the last is the one the next visit would narrow. They and the
    /// regions already visited partition the root, so a walker that visits
    /// every surrendered region, by any narrowing the traversal could have
    /// used, covers the rest of the tree. A region whose narrowing stopped is
    /// among them, as is a narrowed parent whose split reservation failed.
    /// The traversal is left with none, so its next visit ends it, and its
    /// statistics keep what it visited.
    pub fn surrender(&mut self) -> Vec<Pending<S>> {
        std::mem::take(&mut self.regions)
    }

    /// Narrow regions until one is a leaf; `None` once every
    /// region has been visited. The narrowing's failure type is the caller's;
    /// a failed reservation for the split is reported as `Stop::Allocation`.
    ///
    /// # Errors
    /// A stopped narrowing stops the traversal with its region kept on the
    /// stack, so a later call narrows the same region again. A failed split
    /// reservation also keeps the narrowed parent and its state, before any
    /// child is formed. The completed narrowing remains in the visit receipt;
    /// retrying or surrendering does not refund it.
    pub fn next<E: From<Stop>>(
        &mut self,
        narrow: impl FnMut(&mut Pending<S>) -> Result<Narrowing, E>,
    ) -> Result<Option<Candidate<S>>, E>
    where
        S: Clone,
    {
        self.next_with_reservation(narrow, |pending, additional| {
            pending
                .try_reserve(additional)
                .map_err(|_| E::from(Stop::Allocation))
        })
    }

    /// Traverse with a fallible independent copy of the inherited state.
    ///
    /// Narrowing and copying borrow one context in execution order. Copying
    /// runs after queue reservation and before consuming or splitting the
    /// parent. The successful copy belongs to the sibling visited second; the
    /// first child retains the original state, for either branch preference.
    /// The copy must preserve its source and return equivalent independent
    /// lineage state. This method adds no polling or resource policy.
    ///
    /// # Errors
    /// Narrowing, reservation and copy failures keep the unresolved parent on
    /// the stack. A failed copy retains completed narrowing and the attempted
    /// split receipt, like a failed reservation. The pre-narrowed flag is
    /// restored, and no child is formed or published. Context-side
    /// receipts from a refused copy are not rolled back. Retrying an ordinary
    /// root repeats its narrowing; a pre-narrowed root remains pre-narrowed.
    pub fn next_with_copy<C, E: From<Stop>>(
        &mut self,
        context: &mut C,
        narrow: impl FnMut(&mut C, &mut Pending<S>) -> Result<Narrowing, E>,
        mut copy: impl FnMut(&mut C, &S) -> Result<S, E>,
    ) -> Result<Option<Candidate<S>>, E> {
        self.next_with_split(
            context,
            narrow,
            |_, pending, additional| {
                pending
                    .try_reserve(additional)
                    .map_err(|_| E::from(Stop::Allocation))
            },
            |context, entry, atom, held_first| {
                let copied = match copy(context, &entry.state) {
                    Ok(copied) => copied,
                    Err(error) => return Err((error, entry)),
                };
                Ok(entry.split_with(atom, |state| {
                    if held_first {
                        (copied, state)
                    } else {
                        (state, copied)
                    }
                }))
            },
        )
    }

    // The schedule admits pending capacity before consuming a split's parent.
    // The production callback reserves real Vec capacity; keeping that boundary
    // explicit also lets the stop contract be tested without a global allocator.
    fn next_with_reservation<E: From<Stop>>(
        &mut self,
        mut narrow: impl FnMut(&mut Pending<S>) -> Result<Narrowing, E>,
        mut reserve: impl FnMut(&mut Vec<Pending<S>>, usize) -> Result<(), E>,
    ) -> Result<Option<Candidate<S>>, E>
    where
        S: Clone,
    {
        self.next_with_split(
            &mut (),
            |(), entry| narrow(entry),
            |(), pending, additional| reserve(pending, additional),
            |(), entry, atom, held_first| {
                // Preserve the original order: PartialInterpretation::choose allocates its
                // masks before the caller's Clone implementation is invoked.
                Ok(entry.split_with(atom, |state| {
                    if held_first {
                        (state.clone(), state)
                    } else {
                        let second = state.clone();
                        (state, second)
                    }
                }))
            },
        )
    }

    // Both copy contracts share this traversal. The private adapter returns the
    // exact unconsumed parent on refusal; only successful splits publish children.
    fn next_with_split<C, E: From<Stop>>(
        &mut self,
        context: &mut C,
        mut narrow: impl FnMut(&mut C, &mut Pending<S>) -> Result<Narrowing, E>,
        mut reserve: impl FnMut(&mut C, &mut Vec<Pending<S>>, usize) -> Result<(), E>,
        mut split: impl FnMut(
            &mut C,
            Pending<S>,
            usize,
            bool,
        ) -> Result<(Pending<S>, Pending<S>), (E, Pending<S>)>,
    ) -> Result<Option<Candidate<S>>, E> {
        loop {
            let Some(mut entry) = self.regions.pop() else {
                return Ok(None);
            };
            let narrowed_root = std::mem::take(&mut self.narrowed_root);
            let narrowing = if narrowed_root {
                Narrowing::Fixed { changed: true }
            } else {
                match narrow(context, &mut entry) {
                    Ok(narrowing) => narrowing,
                    Err(stop) => {
                        self.regions.push(entry);
                        return Err(stop);
                    }
                }
            };
            self.statistics.regions += 1;
            if entry.take_deferred()
                && narrowing != Narrowing::Inconsistent
                && self.deferrals < self.regions.len()
            {
                self.deferrals += 1;
                if let Some((_, shed)) = self.recompute {
                    shed(&mut entry.state);
                }
                self.regions.insert(0, entry);
                continue;
            }
            self.deferrals = 0;
            let atom = match inspect(&entry, narrowing) {
                Step::Inconsistent => {
                    self.statistics.refuted += 1;
                    continue;
                }
                Step::Total => {
                    self.statistics.leaves += 1;
                    let (region, state) = entry.into_parts();
                    return Ok(Some(Candidate(region, state)));
                }
                Step::Choose(atom) => atom,
            };
            if let Err(stop) = reserve(context, &mut self.regions, 2) {
                // pop vacated one slot, so restoring its parent cannot allocate,
                // even when the reservation left the capacity unchanged.
                self.regions.push(entry);
                self.narrowed_root = narrowed_root;
                return Err(stop);
            }
            let (cut, held) = match split(context, entry, atom, self.held_first) {
                Ok(children) => children,
                Err((error, parent)) => {
                    self.regions.push(parent);
                    self.narrowed_root = narrowed_root;
                    return Err(error);
                }
            };
            let (first, second) = if self.held_first {
                (held, cut)
            } else {
                (cut, held)
            };
            self.regions.push(second);
            self.regions.push(first);
            if let Some((window, shed)) = self.recompute
                && let Some(end) = self.regions.len().checked_sub(window)
            {
                // Two entries were pushed, so at most the two positions below
                // the window are newly outside it; older ones are shed already.
                for entry in &mut self.regions[end.saturating_sub(2)..end] {
                    shed(&mut entry.state);
                }
            }
        }
    }
}
