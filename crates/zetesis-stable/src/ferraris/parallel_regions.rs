//! Regions walked by several workers at once, sharing immutable preparation,
//! a cumulative allowance and a work-stealing frontier of regions still to visit.
//!
//! The walk begins on the coordinator, the calling thread, which steps slot
//! 0's deque itself and returns the models it verifies, in the scalar walk's
//! depth-first order. Once its charged search work reaches the work that
//! starting the workers costs (its [`Engagement`] threshold), the coordinator
//! starts them all, and its remaining frontier becomes worker 0's deque. A
//! walk that ends below its threshold starts no thread.
//!
//! Each worker owns a work-stealing deque of regions with their knowledge, a
//! lease on the enumeration's shared allowance that serves its consecutive
//! regions, and its own evaluation workspace. The enumeration builds the
//! original-theory index before the first proposal and hands each worker a
//! clone when it is spawned; candidate and reduct traversals share that
//! authenticated index but never their mutable knowledge. A worker pops a
//! region from its own deque, narrows it from the knowledge it carries, drops
//! it when refuted, splits it otherwise and pushes both children back onto its
//! deque; a worker whose deque is empty steals a
//! region from a peer. At a leaf it decides membership as the scalar proposer
//! does, by the class certificate when one applies and else by the
//! proper-subset query as a region tree; a stable model is sent to the
//! enumeration. The regions partition the candidate space exactly
//! (`Region.split_partition`, `Region.split_disjoint` of `Search.lean`), so every
//! leaf is visited once, by the coordinator or a worker, whatever the
//! interleaving. Before engagement models arrive in the scalar walk's order;
//! afterwards their order is the schedule's and is not a property of the result.
//!
//! A leaf's proper-subset query that runs long while another worker waits
//! idle is divided as [`QueryDivision`] says: its pending regions are
//! published to its worker's deque of published regions, any worker serves
//! them, and the leaf stays outstanding until the last is resolved or one is a
//! validated countermodel. The coordinator publishes only before a narrowing
//! at which its charged work has reached its engagement threshold, and
//! engages the workers to serve the query (`inner`).
//!
//! A restriction added while the workers run narrows the regions not yet
//! visited: each worker reads the restrictions before a narrowing, and a
//! region reached before a restriction existed gets fresh knowledge under
//! it. A work, decision or candidate ceiling is shared: the first worker
//! to exhaust it raises the stop, the others stop at their next charge or
//! their next region, and the enumeration is incomplete. The models the
//! workers verified before they stopped are delivered first and the stop
//! after them, so a leaf admitted under the candidate ceiling is never
//! lost to a worker the ceiling refused. A cancellation observed by the
//! coordinator can end its pull immediately; explicit stop or drop joins any
//! remaining workers. The region counts and reading work, the candidates,
//! the countermodel counts and the phase timings are the live counters,
//! current while the walk runs; the coordinator's certificate and reduct
//! receipts are merged after each of its pulls, and the workers' when they
//! have finished, so a snapshot taken while workers run lacks theirs. Phase
//! timings, when enabled, are the coordinator's and the workers' own
//! narrowing and leaf decisions summed, so they may exceed the wall time of
//! the walk.
//!
//! The deques, the count of unresolved regions that carries termination, the
//! idle gate and the idle back-off are the frontier protocols of
//! `region_frontier`, which the GPU-route producers share. A stop, or the
//! enumeration no longer listening, closes the walk and halts the others at
//! their next region.
//!
//! A local depth-first walk keeps at most one older sibling per ancestor and
//! the two newest children. Each split decides another atom, and a worker steals
//! only with an empty deque, so each deque holds at most `atom_count + 1` entries,
//! and with its deque of published regions a worker holds at most
//! `2(atom_count + 1)`. Storage grows with the observed depth rather than
//! reserving that bound for every worker. Capacity and payloads are released after joining. Fallible
//! entry-capacity growth does not make region or knowledge cloning fallible.
//! Each worker may retain one refuted region's knowledge allocation until its
//! next split or exit. Copying the current parent's complete knowledge into it
//! reuses storage without retaining any conclusions from the refuted region.
//! This adds at most one knowledge bundle per worker; copying remains linear
//! in the payload, and queued children own independent arrays.

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use zetesis_algebra::Meter;
use zetesis_algebra::partial_interpretation::PartialInterpretation;
use zetesis_algebra::search;
use zetesis_ferraris::{
    BoundLearningStatistics, ConflictLearningStatistics, Interpretation, LearningOccupancy,
    Narrower, NarrowingScratch, SupportExplanationStatistics, Theory,
};

use super::certified::{self, Certification};
use super::conditions::{Bound, CandidateKnowledge, Conditions};
use super::original_index::IndexedTheory;
use super::region_frontier::{Pending, RegionFrontier, reserve_regions};
use super::regions::arithmetic_counts::ArithmeticCounts;
use super::regions::{
    Queried, QueryDivisionStatistics, RegionCounts, RegionSearchStatistics, RegionWalkEngagement,
    RegionWorkerStatistics,
};
use super::timing::{self, Phase, PhaseMeasurement};
use crate::budget::{Budget, SharedBudget, WorkLease};
use crate::ferraris::Decision;
use crate::{Cancellation, Incomplete, Limits, SearchPhaseTimings, SearchStatistics, Statistics};

mod inner;
use inner::{InnerDeques, InnerEntry, Timing, WalkPublication};

/// An idle worker looks for a region again and polls cooperative control at
/// least once per timed wait; a publication or the end of the walk wakes it at
/// once.
const IDLE_WAIT: Duration = Duration::from_millis(1);
/// Models the workers may have sent and the enumeration not yet taken:
/// sixteen per configured worker.
const CHANNEL_SLACK: usize = 16;
/// The search work the coordinator charges, at the median of programs' rates
/// near engagement on the reference host, in the wall time engaging one
/// region worker costs there: its thread's start, idle spinning and wakes,
/// and its join, on a walk too short to use it. The default engagement
/// threshold is this times the configured workers, and a worker's query
/// publishes once it has charged this much. Its sources are the observation
/// records "The region workers' engagement cost" and "The coordinator's work
/// rate near engagement" (`docs/book/reference/observations/README.md`),
/// whose measured rate puts the engagement design's value at 2,600 to 3,400
/// by worker count, each within 0.8 to 1.25 times this one.
const ENGAGEMENT_WORK_PER_WORKER: u64 = 3_000;

/// When a parallel region walk starts its workers.
///
/// A walk begins at the first pull, once the enumeration's original index
/// is built. It then runs on the calling thread: its coordinator steps the
/// region tree in the scalar walk's depth-first order and returns the models it
/// verifies. Its workers start once the coordinator's charged search work
/// reaches the walk's engagement threshold, checked between the coordinator's
/// steps and before each narrowing of a leaf's proper-subset query. Only that
/// work counts: the caller's time between pulls does not, so where a walk
/// engages is a function of the program, the worker count and the threshold,
/// not of the host's speed or load. A walk that ends below its threshold
/// starts no thread.
///
/// The answer family is the same under every engagement; what differs is the
/// order in which models arrive, the threads started and the time taken.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Engagement {
    /// The default threshold, `w × k` for `w` configured workers, where `k` is
    /// the search work the coordinator charges on the reference host in the
    /// measured wall cost of engaging one region worker there, both recorded
    /// in the repository's observation records.
    #[default]
    AfterStartCost,
    /// A zero threshold: the walk begins and starts every worker at the first
    /// pull, before any step.
    Immediate,
    /// A threshold of the given search work; zero is [`Self::Immediate`].
    AfterWork(u64),
    /// No threshold: the whole walk runs on the calling thread.
    Never,
}

impl Engagement {
    /// The coordinator's charged search work at which this engagement starts
    /// `workers` configured workers; `None`: never.
    fn threshold(self, workers: usize) -> Option<u64> {
        match self {
            Self::AfterStartCost => Some(
                ENGAGEMENT_WORK_PER_WORKER
                    .saturating_mul(u64::try_from(workers).unwrap_or(u64::MAX)),
            ),
            Self::Immediate => Some(0),
            Self::AfterWork(work) => Some(work),
            Self::Never => None,
        }
    }
}

/// When a parallel region walk divides one candidate's proper-subset query
/// among its workers.
///
/// A worker decides a leaf's membership itself, and the reduct's proper-subset
/// query may hold most of a run's work when its candidates are few. A query
/// that is published stops before a narrowing and hands its pending regions to
/// its worker's deque of published regions, from which any worker serves them;
/// the candidate is decided when the last region is resolved with no
/// countermodel, or when a server validates one. Answer sets are the same
/// under every division; what differs is which worker narrows a query's
/// regions. The coordinator, the calling thread before the workers start,
/// publishes its query only before a narrowing at which its charged work has
/// reached the walk's engagement threshold, and then engages the workers to
/// serve it, unless the division is [`Self::Never`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QueryDivision {
    /// A worker's query is published once it has charged, since its first
    /// narrowing, the search work engaging one worker costs
    /// ([`Engagement::AfterStartCost`]'s `k`), while another worker waits
    /// idle.
    #[default]
    WhenIdle,
    /// Every worker's query is published before its first narrowing, whether
    /// or not a worker is idle: for tests and measurement.
    Immediate,
    /// No query is published: each runs to its verdict on the worker that
    /// reached its candidate.
    Never,
}

impl QueryDivision {
    /// Stable machine-readable identifier of the division: `when_idle`,
    /// `immediate` or `never`.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::WhenIdle => "when_idle",
            Self::Immediate => "immediate",
            Self::Never => "never",
        }
    }
}

struct Shared {
    /// What the walk reads of the original theory beyond the theory itself.
    parts: super::regions::OriginalParts,
    certificate: Option<Arc<Certification>>,
    filter: Option<crate::constraint_refutation::ConstraintRefuter>,
    restrictions: RwLock<Conditions<Arc<(Theory, Narrower)>>>,
    /// One deque per worker and the walk's termination record. All entry
    /// preparation and evaluation happens outside the deque locks.
    frontier: RegionFrontier,
    /// One deque of published query regions per worker, beside the
    /// frontier's, sharing its termination record and idle gate.
    inner: InnerDeques,
    /// When a worker's query is published; fixed when the walk begins.
    division: QueryDivision,
    /// Whether the walk's search optimizes an objective; fixed when the
    /// walk begins.
    objective: bool,
    /// The first stop a worker raised; written only on the cold error path,
    /// read by the enumeration once the workers have finished, after their models.
    stopped: Mutex<Option<Incomplete>>,
    budget: SharedBudget,
    limits: Limits,
    cancellation: Cancellation,
    workers: usize,
    /// Whether the enumeration had phase timing enabled when the workers
    /// started; the workers then time their own phases.
    timed: bool,
    /// Leaves proposed by every worker, against the one candidate ceiling.
    candidates: AtomicU64,
    /// What the workers have done so far, readable while they run, so a
    /// snapshot taken before they finish is current.
    live: Live,
    /// The completion a learned search's root probe found, which every
    /// walker may follow. Orders the walks only.
    completions: Arc<zetesis_ferraris::SmallSharedCompletion>,
}

/// Counters the workers add to as they go.
#[derive(Default)]
struct Live {
    regions: AtomicU64,
    refuted: AtomicU64,
    leaves: AtomicU64,
    propagations: AtomicU64,
    held: AtomicU64,
    cut: AtomicU64,
    work: AtomicU64,
    support_work: AtomicU64,
    founded_work: AtomicU64,
    parity_passes: AtomicU64,
    parity_forced: AtomicU64,
    parity_refuted: AtomicU64,
    cardinality_passes: AtomicU64,
    cardinality_refuted: AtomicU64,
    support_explanation_attempts: AtomicU64,
    support_explanation_certified: AtomicU64,
    support_explanation_matched: AtomicU64,
    support_explanation_cut: AtomicU64,
    support_explanation_forced: AtomicU64,
    support_explanation_refuted: AtomicU64,
    support_explanation_declined: AtomicU64,
    support_explanation_work: AtomicU64,
    /// Maximum single worker ledger/capture capacity, saturated at `u64::MAX`.
    support_explanation_peak_bytes: AtomicU64,
    conflict_explanation_attempts: AtomicU64,
    conflict_explanation_certified: AtomicU64,
    conflict_explanation_declined: AtomicU64,
    conflict_explanation_shrunk: AtomicU64,
    bound_explanation_attempts: AtomicU64,
    bound_explanation_certified: AtomicU64,
    bound_explanation_declined: AtomicU64,
    bound_explanation_shrunk: AtomicU64,
    learning_theory_rows: AtomicU64,
    learning_bound_rows: AtomicU64,
    learning_evicted: AtomicU64,
    learning_peak_bytes: AtomicU64,
    countermodel_queries: AtomicU64,
    countermodels: AtomicU64,
    /// Queries whose pending regions were published.
    published: AtomicU64,
    /// Published regions served after a steal from a peer's deque.
    stolen: AtomicU64,
    /// The workers' phase timings, one pair of counters per phase.
    timings: [LivePhase; 4],
}

/// One phase's calls and elapsed nanoseconds, summed over the workers.
#[derive(Default)]
struct LivePhase {
    calls: AtomicU64,
    nanos: AtomicU64,
    /// Sticky measurement incompleteness, independent of semantic coverage.
    overflowed: AtomicBool,
}

impl LivePhase {
    /// Keep each counter monotone, saturating only after marking the
    /// measurement incomplete. Live snapshots read independent atomics;
    /// after workers join, the totals are exact or explicitly overflowed.
    fn add(&self, counter: &AtomicU64, amount: u64) {
        if amount == 0 {
            return;
        }
        if counter
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
                value.checked_add(amount)
            })
            .is_err()
        {
            self.overflowed.store(true, Ordering::Relaxed);
            // Every writer only increases this counter. An overflow makes
            // MAX absorbing, including concurrent successful additions.
            counter.store(u64::MAX, Ordering::Relaxed);
        }
    }
}

// Every worker publishes after every region, so the cache lines holding these
// counters are written by every worker. A write that changes nothing is
// skipped: a read-modify-write takes its line from every other worker even
// when it adds zero or raises a maximum that is already higher, and when
// regions are cheap those transfers can set the pace. Skipping them changes no
// published value.
impl Live {
    /// Add a worker's delta; a zero delta writes nothing.
    fn add(counter: &AtomicU64, amount: u64) {
        if amount != 0 {
            counter.fetch_add(amount, Ordering::Relaxed);
        }
    }

    /// Raise a maximum to `value`. A maximum only grows, so one already at or
    /// above `value` is left as read, and only a larger observation writes.
    fn raise(counter: &AtomicU64, value: u64) {
        if Self::read(counter) < value {
            counter.fetch_max(value, Ordering::Relaxed);
        }
    }

    fn read(counter: &AtomicU64) -> u64 {
        counter.load(Ordering::Relaxed)
    }

    /// Publish only new arithmetic activity. Inactive readers/copies perform
    /// no atomic increments; the existing worker receipt owns the prefix.
    fn add_arithmetic(&self, before: ArithmeticCounts, after: ArithmeticCounts) {
        if before == after {
            return;
        }
        for (counter, before, after) in [
            (
                &self.parity_passes,
                before.parity_passes,
                after.parity_passes,
            ),
            (
                &self.parity_forced,
                before.parity_forced,
                after.parity_forced,
            ),
            (
                &self.parity_refuted,
                before.parity_refuted,
                after.parity_refuted,
            ),
            (
                &self.cardinality_passes,
                before.cardinality_passes,
                after.cardinality_passes,
            ),
            (
                &self.cardinality_refuted,
                before.cardinality_refuted,
                after.cardinality_refuted,
            ),
        ] {
            Self::add(counter, after - before);
        }
    }

    /// Existing coordinator receipt plus independently readable worker totals.
    /// As for the other live counters, concurrent snapshots are not an atomic
    /// cross-field snapshot; after joining, all completed deltas are visible.
    fn arithmetic(&self, coordinator: ArithmeticCounts) -> ArithmeticCounts {
        coordinator.saturating_add(ArithmeticCounts {
            parity_passes: Self::read(&self.parity_passes),
            parity_forced: Self::read(&self.parity_forced),
            parity_refuted: Self::read(&self.parity_refuted),
            cardinality_passes: Self::read(&self.cardinality_passes),
            cardinality_refuted: Self::read(&self.cardinality_refuted),
        })
    }

    /// Publish each admitted explanation prefix before a worker returns its result.
    fn add_support_explanations(
        &self,
        before: &SupportExplanationStatistics,
        after: &SupportExplanationStatistics,
    ) {
        // An inactive ledger has neither a new count nor retained storage to
        // publish. Nonzero peaks remain absolute observations, even without
        // a count change.
        if before == after && after.peak_bytes == 0 {
            return;
        }
        Self::add(
            &self.support_explanation_attempts,
            after.attempts - before.attempts,
        );
        Self::add(
            &self.support_explanation_certified,
            after.certified - before.certified,
        );
        Self::add(
            &self.support_explanation_matched,
            after.matched - before.matched,
        );
        Self::add(&self.support_explanation_cut, after.cut - before.cut);
        Self::add(
            &self.support_explanation_forced,
            after.forced - before.forced,
        );
        Self::add(
            &self.support_explanation_refuted,
            after.refuted - before.refuted,
        );
        Self::add(
            &self.support_explanation_declined,
            after.declined - before.declined,
        );
        Self::add(&self.support_explanation_work, after.work - before.work);
        Self::raise(
            &self.support_explanation_peak_bytes,
            u64::try_from(after.peak_bytes).unwrap_or(u64::MAX),
        );
    }

    /// Coordinator counts and independently readable worker totals. Reading does
    /// not consume a delta, so repeated progress snapshots never double-count.
    fn support_explanations(
        &self,
        coordinator: &SupportExplanationStatistics,
    ) -> SupportExplanationStatistics {
        SupportExplanationStatistics {
            attempts: coordinator
                .attempts
                .saturating_add(Self::read(&self.support_explanation_attempts)),
            certified: coordinator
                .certified
                .saturating_add(Self::read(&self.support_explanation_certified)),
            matched: coordinator
                .matched
                .saturating_add(Self::read(&self.support_explanation_matched)),
            cut: coordinator
                .cut
                .saturating_add(Self::read(&self.support_explanation_cut)),
            forced: coordinator
                .forced
                .saturating_add(Self::read(&self.support_explanation_forced)),
            refuted: coordinator
                .refuted
                .saturating_add(Self::read(&self.support_explanation_refuted)),
            declined: coordinator
                .declined
                .saturating_add(Self::read(&self.support_explanation_declined)),
            work: coordinator
                .work
                .saturating_add(Self::read(&self.support_explanation_work)),
            peak_bytes: coordinator
                .peak_bytes
                .max(u128::from(Self::read(&self.support_explanation_peak_bytes))),
        }
    }

    fn add_conflict_explanations(
        &self,
        before: &ConflictLearningStatistics,
        after: &ConflictLearningStatistics,
    ) {
        if before == after {
            return;
        }
        Self::add(
            &self.conflict_explanation_attempts,
            after.attempts - before.attempts,
        );
        Self::add(
            &self.conflict_explanation_certified,
            after.certified - before.certified,
        );
        Self::add(
            &self.conflict_explanation_declined,
            after.declined - before.declined,
        );
        Self::add(
            &self.conflict_explanation_shrunk,
            after.shrunk - before.shrunk,
        );
    }

    fn conflict_explanations(
        &self,
        coordinator: ConflictLearningStatistics,
    ) -> ConflictLearningStatistics {
        let mut stats = coordinator;
        stats.attempts = stats
            .attempts
            .saturating_add(Self::read(&self.conflict_explanation_attempts));
        stats.certified = stats
            .certified
            .saturating_add(Self::read(&self.conflict_explanation_certified));
        stats.declined = stats
            .declined
            .saturating_add(Self::read(&self.conflict_explanation_declined));
        stats.shrunk = stats
            .shrunk
            .saturating_add(Self::read(&self.conflict_explanation_shrunk));
        stats
    }

    fn add_bound_explanations(
        &self,
        before: &BoundLearningStatistics,
        after: &BoundLearningStatistics,
    ) {
        if before == after {
            return;
        }
        Self::add(
            &self.bound_explanation_attempts,
            after.attempts - before.attempts,
        );
        Self::add(
            &self.bound_explanation_certified,
            after.certified - before.certified,
        );
        Self::add(
            &self.bound_explanation_declined,
            after.declined - before.declined,
        );
        Self::add(&self.bound_explanation_shrunk, after.shrunk - before.shrunk);
    }

    fn bound_explanations(&self, coordinator: BoundLearningStatistics) -> BoundLearningStatistics {
        let mut stats = coordinator;
        stats.attempts = stats
            .attempts
            .saturating_add(Self::read(&self.bound_explanation_attempts));
        stats.certified = stats
            .certified
            .saturating_add(Self::read(&self.bound_explanation_certified));
        stats.declined = stats
            .declined
            .saturating_add(Self::read(&self.bound_explanation_declined));
        stats.shrunk = stats
            .shrunk
            .saturating_add(Self::read(&self.bound_explanation_shrunk));
        stats
    }

    fn add_learning_occupancy(&self, before: &LearningOccupancy, after: &LearningOccupancy) {
        if before == after && after.peak_bytes == 0 {
            return;
        }
        Self::raise(&self.learning_theory_rows, after.theory_rows);
        Self::raise(&self.learning_bound_rows, after.bound_rows);
        Self::add(&self.learning_evicted, after.evicted - before.evicted);
        Self::raise(
            &self.learning_peak_bytes,
            u64::try_from(after.peak_bytes).unwrap_or(u64::MAX),
        );
    }

    fn learning_occupancy(&self, coordinator: LearningOccupancy) -> LearningOccupancy {
        let mut occupancy = coordinator;
        occupancy.theory_rows = occupancy
            .theory_rows
            .max(Self::read(&self.learning_theory_rows));
        occupancy.bound_rows = occupancy
            .bound_rows
            .max(Self::read(&self.learning_bound_rows));
        occupancy.evicted = occupancy
            .evicted
            .saturating_add(Self::read(&self.learning_evicted));
        occupancy.peak_bytes = occupancy
            .peak_bytes
            .max(u128::from(Self::read(&self.learning_peak_bytes)));
        occupancy
    }

    /// Add what a worker measured since its last report.
    fn add_timings(&self, before: &SearchPhaseTimings, after: &SearchPhaseTimings) {
        for (live, (before, after)) in self.timings.iter().zip(phases(before).zip(phases(after))) {
            // A worker can become incomplete without changing its retained
            // numeric prefix, so propagate its flag even for a zero delta.
            if before.overflowed || after.overflowed {
                live.overflowed.store(true, Ordering::Relaxed);
            }
            let calls = after.calls.saturating_sub(before.calls);
            let elapsed = after.elapsed.saturating_sub(before.elapsed);
            let nanos = u64::try_from(elapsed.as_nanos()).unwrap_or_else(|_| {
                live.overflowed.store(true, Ordering::Relaxed);
                u64::MAX
            });
            live.add(&live.calls, calls);
            live.add(&live.nanos, nanos);
        }
    }

    fn timings(&self) -> SearchPhaseTimings {
        let read = |live: &LivePhase| PhaseMeasurement {
            calls: Self::read(&live.calls),
            elapsed: Duration::from_nanos(Self::read(&live.nanos)),
            overflowed: live.overflowed.load(Ordering::Relaxed),
        };
        let [candidates, original_validation, reduct, certified] = &self.timings;
        SearchPhaseTimings {
            candidates: read(candidates),
            original_validation: read(original_validation),
            reduct: read(reduct),
            certified: read(certified),
        }
    }
}

/// The four phases in the order the live counters keep them.
fn phases(timings: &SearchPhaseTimings) -> impl Iterator<Item = &PhaseMeasurement> {
    [
        &timings.candidates,
        &timings.original_validation,
        &timings.reduct,
        &timings.certified,
    ]
    .into_iter()
}

impl Shared {
    /// Reserve before consuming the narrowed parent. The cut lineage was
    /// copied outside the deque lock; only the interval split occurs inside.
    /// Success empties the occupied caller slot; refusal restores its exact
    /// parent before returning the original typed error.
    fn publish_split(
        &self,
        index: usize,
        pending: &mut Option<Pending>,
        atom: usize,
        cut_knowledge: CandidateKnowledge,
        reserve: impl FnOnce(&mut std::collections::VecDeque<Pending>, usize) -> Result<(), Incomplete>,
    ) -> Result<(), Incomplete> {
        let parent = pending.take().expect("publication has a pending parent");
        match self.frontier.publish_split_shedding(
            index,
            parent,
            reserve,
            |parent| {
                let (cut, held) = parent.split_with(atom, |knowledge| (cut_knowledge, knowledge));
                ([cut, held], ())
            },
            super::region_frontier::KEPT_KNOWLEDGE,
            super::region_frontier::shed,
        ) {
            Ok(()) => Ok(()),
            Err((error, parent)) => {
                *pending = Some(parent);
                Err(error)
            }
        }
    }

    /// Close for a normal end of work (no error): workers exit when they next
    /// check, idle ones at once, without recording a stop.
    fn close(&self) {
        self.frontier.termination.close();
    }

    /// Raise a stop: work closes, and the first stop is the one reported.
    fn stop(&self, error: Incomplete) {
        self.stopped
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get_or_insert(error);
        self.frontier.termination.close();
    }

    /// The first stop raised, if any.
    fn stopped(&self) -> Option<Incomplete> {
        *self.stopped.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The parallel proposer: verified stable models come from the coordinator
/// until the workers start, and from the workers after.
pub(crate) struct ParallelRegions {
    shared: Arc<Shared>,
    /// Taken before joining on drop, releasing workers blocked on a send.
    receiver: Option<Receiver<Interpretation>>,
    sender: Option<SyncSender<Interpretation>>,
    handles: Vec<JoinHandle<Option<WorkerReport>>>,
    /// Where the walk ran and what it did there; frozen once the walk ends.
    record: WalkRecord,
    /// The coordinator's retained state, owned exactly while the walk is
    /// unengaged and has neither ended nor been closed.
    coordinator: Option<CoordinatorCell>,
    /// The coordinator's charged search work at which the walk engages;
    /// `None`: never.
    threshold: Option<u64>,
    exhausted: bool,
    statistics: RegionSearchStatistics,
    /// The membership receipts: the coordinator's, merged after each of its
    /// pulls, and the workers', merged when they finish.
    merged: Statistics,
    /// The worklists of the coordinator's own positive checks.
    scratch: NarrowingScratch,
}

/// Where a parallel walk ran and what it did there, with the instants it is
/// computed from. It never owns a resource; what the walk owns is held beside
/// it. Only pulls that step and the engagement operation write it, so it is
/// frozen once the walk has ended.
#[derive(Clone, Copy, Debug)]
enum WalkRecord {
    /// No pull has begun the walk.
    NotBegun,
    /// The walk has run on the calling thread only. `since` is its beginning,
    /// `elapsed` runs from `since` to the end of the last pull that stepped,
    /// `walking` sums the coordinator's time inside those pulls, and `work`
    /// the search work the walk's ledger settled for the coordinator: its
    /// steps in those pulls and its delivery of what it learned when the
    /// walk ends or engages, never the caller's charges between pulls.
    Unengaged {
        since: Instant,
        elapsed: Duration,
        walking: Duration,
        work: u64,
    },
    /// The workers started `after` the walk's beginning, once the coordinator
    /// had walked for `walking` and settled `work`, its delivery at the
    /// handover included; `launched` threads were spawned and the spawn loop
    /// took `spawn`.
    Engaged {
        after: Duration,
        walking: Duration,
        work: u64,
        launched: usize,
        spawn: Duration,
    },
}

impl WalkRecord {
    /// Add a coordinator pull entered at `entry` that stepped and settled
    /// `charged` to an unengaged walk's record.
    fn add_pull(&mut self, entry: Instant, charged: u64) {
        if let Self::Unengaged {
            since,
            elapsed,
            walking,
            work,
        } = self
        {
            let now = Instant::now();
            *walking = walking.saturating_add(now.saturating_duration_since(entry));
            *elapsed = now.saturating_duration_since(*since);
            *work = work.saturating_add(charged);
        }
    }

    /// Add `charged`, settled for the coordinator outside its steps, to an
    /// unengaged walk's record.
    fn add_work(&mut self, charged: u64) {
        if let Self::Unengaged { work, .. } = self {
            *work = work.saturating_add(charged);
        }
    }

    /// Record that `launched` workers started at `start`, after the walk this
    /// unengaged record describes.
    fn engage(&mut self, start: Instant, launched: usize) {
        if let Self::Unengaged {
            since,
            walking,
            work,
            ..
        } = *self
        {
            *self = Self::Engaged {
                after: start.saturating_duration_since(since),
                walking,
                work,
                launched,
                spawn: start.elapsed(),
            };
        }
    }

    const fn public(self) -> RegionWalkEngagement {
        match self {
            Self::NotBegun => RegionWalkEngagement::NotBegun,
            Self::Unengaged {
                elapsed,
                walking,
                work,
                ..
            } => RegionWalkEngagement::Unengaged {
                elapsed,
                walking,
                work,
            },
            Self::Engaged {
                after,
                walking,
                work,
                launched,
                spawn,
            } => RegionWalkEngagement::Engaged {
                after,
                walking,
                work,
                launched,
                spawn,
            },
        }
    }
}

/// What the coordinator reuses across its pulls, as a worker reuses its
/// workspaces across regions: the workspaces, the membership receipts not yet
/// merged, and the phase timings it has published.
struct Coordinator<'a> {
    workspaces: Workspaces<'a>,
    report: WorkerReport,
    reported: SearchPhaseTimings,
}

self_cell::self_cell! {
    /// The coordinator's retained state, borrowing the shared structure
    /// through a clone of its `Arc`, as the scalar walk's retained filter
    /// borrows its factory. Its checker is prepared once and retained across
    /// pulls; it is released when the walk ends, engages, stops or is dropped.
    struct CoordinatorCell {
        owner: Arc<Shared>,
        #[not_covariant]
        dependent: Coordinator,
    }
}

/// Why a coordinator pull's walk stopped.
enum Exit {
    /// A step verified a model.
    Model(Interpretation),
    /// Guard 3: every region is resolved.
    Resolved,
    /// Guard 4, or a step's published query: the coordinator's charged work
    /// reached the engagement threshold.
    Threshold,
    /// Guard 1: the caller's cancellation.
    Cancelled(Incomplete),
    /// Guard 2: the walk is closed.
    Closed,
    /// A step's error, or an inconsistency, already raised as the stop.
    Failed,
    /// A step panicked; `WorkerPanicked` is already raised as the stop.
    Panicked,
}

/// What a coordinator pull ends in: an answer for the caller, or the
/// passage to the receive loop once the workers have started.
enum Coordinated {
    Answer(Option<Interpretation>),
    Engage,
}

/// What a worker did, returned when it finishes; the coordinator keeps one
/// across its pulls.
struct WorkerReport {
    regions: RegionCounts,
    statistics: Statistics,
}

impl WorkerReport {
    /// An empty report for a walk over `shared`: certificate receipts when a
    /// certificate is configured, and phase timings when the walk is timed.
    fn for_walk(shared: &Shared) -> Self {
        Self {
            regions: RegionCounts::default(),
            statistics: Statistics {
                // The certificate records its checks in these receipts.
                certified: shared
                    .certificate
                    .as_ref()
                    .map(|_| super::certified::CertifiedStatistics::default()),
                phase_timings: shared.timed.then(SearchPhaseTimings::default),
                ..Statistics::default()
            },
        }
    }

    /// Merge the certificate and reduct receipts into `into` and take them,
    /// reseeding them empty as a fresh report starts, so each merge adds only
    /// the work since the last. The counters merged before a failing one stay
    /// merged.
    fn merge_into(&mut self, into: &mut Statistics) -> Result<(), Incomplete> {
        let merged = merge_membership(into, &self.statistics);
        self.statistics.reduct = crate::ReductStatistics::default();
        if self.statistics.certified.is_some() {
            self.statistics.certified = Some(super::certified::CertifiedStatistics::default());
        }
        merged
    }
}

impl std::fmt::Debug for ParallelRegions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ParallelRegions")
            .field("workers", &self.shared.workers)
            .field("record", &self.record)
            .field("exhausted", &self.exhausted)
            .finish_non_exhaustive()
    }
}

impl ParallelRegions {
    /// Prepare the shared structure, queueing the root region with no
    /// knowledge; its first narrowing creates each knowledge slot. The walk
    /// begins on the first call to `propose`, once the enumeration's
    /// certificates are configured and its original index is built; the
    /// workers start when its coordinator's work reaches its threshold.
    pub(crate) fn new(
        opened: super::regions::Opened,
        workers: NonZeroUsize,
        engagement: Engagement,
        limits: Limits,
        cancellation: Cancellation,
        budget: &mut Budget<'_>,
    ) -> Result<Self, Incomplete> {
        let threshold = engagement.threshold(workers.get());
        let super::regions::Opened {
            parts,
            statistics,
            root,
        } = opened;
        let root = root.ok_or(Incomplete::InvalidWitness)?;
        let (sender, receiver) = sync_channel(workers.get() * CHANNEL_SLACK);
        let root = Pending::new(root, CandidateKnowledge::default());
        let frontier = RegionFrontier::new(workers.get(), root)?;
        let inner = InnerDeques::new(workers.get())?;
        // The positive checks run on the calling thread with the coordinator's
        // designation (`begin`), so none falls back to the thread's name.
        let mut scratch = NarrowingScratch::default();
        scratch.designate_small_walker(threshold.is_none());
        let completions = Arc::new(zetesis_ferraris::SmallSharedCompletion::default());
        scratch.share_small_completions(Arc::clone(&completions));
        Ok(Self {
            shared: Arc::new(Shared {
                parts,
                certificate: None,
                filter: None,
                restrictions: RwLock::new(Conditions::default()),
                frontier,
                inner,
                division: QueryDivision::default(),
                objective: false,
                stopped: Mutex::new(None),
                budget: SharedBudget::new(limits.search, budget.statistics),
                limits,
                cancellation,
                workers: workers.get(),
                timed: false,
                candidates: AtomicU64::new(0),
                live: Live::default(),
                completions,
            }),
            receiver: Some(receiver),
            sender: Some(sender),
            handles: Vec::new(),
            record: WalkRecord::NotBegun,
            coordinator: None,
            threshold,
            exhausted: false,
            statistics,
            merged: Statistics::default(),
            scratch,
        })
    }

    pub(crate) fn set_refuter(
        &mut self,
        filter: crate::constraint_refutation::ConstraintRefuter,
    ) -> Result<(), Incomplete> {
        if !matches!(self.record, WalkRecord::NotBegun) {
            return Err(Incomplete::LateConstraintRefuter);
        }
        Arc::get_mut(&mut self.shared)
            .ok_or(Incomplete::LateConstraintRefuter)?
            .filter = Some(filter);
        Ok(())
    }

    /// The caller refuses a replacement; the walk refuses a store once begun.
    pub(crate) fn set_learned_store(
        &mut self,
        store: Arc<super::learned::LearnedStore>,
    ) -> Result<(), Incomplete> {
        if !matches!(self.record, WalkRecord::NotBegun) {
            return Err(Incomplete::LateLearnedStore);
        }
        Arc::get_mut(&mut self.shared)
            .ok_or(Incomplete::LateLearnedStore)?
            .parts
            .set_learned_store(store);
        Ok(())
    }

    pub(crate) fn learned_store(&self) -> Option<&Arc<super::learned::LearnedStore>> {
        self.shared.parts.learned_store()
    }

    /// Divide the walk's queries as `division` says, before the walk begins;
    /// a walk that has begun keeps the division it began with.
    pub(crate) fn note_objective(&mut self, present: bool) {
        if matches!(self.record, WalkRecord::NotBegun)
            && let Some(shared) = Arc::get_mut(&mut self.shared)
        {
            shared.objective = present;
            self.scratch.note_small_objective(present);
        }
    }

    pub(crate) fn set_query_division(&mut self, division: QueryDivision) {
        if matches!(self.record, WalkRecord::NotBegun)
            && let Some(shared) = Arc::get_mut(&mut self.shared)
        {
            shared.division = division;
        }
    }

    pub(crate) fn search_statistics(&self) -> SearchStatistics {
        let mut statistics = SearchStatistics::default();
        self.shared.budget.snapshot(&mut statistics);
        statistics
    }

    pub(crate) fn refuter(&self) -> Option<&crate::constraint_refutation::ConstraintRefuter> {
        self.shared.filter.as_ref()
    }

    /// Close the walk, release the coordinator's state and blocked senders,
    /// then join before exposing the final source-accounting receipt. The
    /// caller's token is unchanged.
    pub(crate) fn stop(&mut self) -> Result<(), Incomplete> {
        self.teardown()
    }

    /// The one teardown, the same in every state, run by `stop`, by drop and
    /// by every failure: it tears down whatever the walk owns and keeps the
    /// record. Each step is a no-op when nothing is owned, so a second
    /// teardown changes nothing and reports the same stop.
    fn teardown(&mut self) -> Result<(), Incomplete> {
        self.shared.close();
        if let Err(error) = self.release_coordinator() {
            self.shared.stop(error);
        }
        drop(self.receiver.take());
        drop(self.sender.take());
        let joined = self.join();
        self.shared.stopped().map_or(joined, Err)
    }

    /// Deliver the coordinator's tier, if it holds one, on a lease of the
    /// walk's shared budget, and add the work the ledger settled for the
    /// delivery, on failure too, to the coordinator's in the record.
    fn deliver_coordinator(&mut self) -> Result<(), Incomplete> {
        let settled = self.settled_work();
        let Some(cell) = self.coordinator.as_mut() else {
            return Ok(());
        };
        let delivered = cell.with_dependent_mut(|shared, coordinator| {
            let mut budget = Budget {
                quota: shared.budget.lease(&shared.cancellation),
                limits: shared.limits.search,
                cancellation: &shared.cancellation,
                statistics: SearchStatistics::default(),
            };
            deliver(
                shared,
                &mut coordinator.workspaces,
                &mut budget,
                &mut coordinator.report,
            )
        });
        let charged = self.settled_work().saturating_sub(settled);
        self.record.add_work(charged);
        delivered
    }

    /// The work the walk's ledger has settled: the caller's work when the
    /// walk began and every charge since. Before engagement only the
    /// coordinator and the caller's restrictions charge it.
    fn settled_work(&self) -> u64 {
        let mut spent = SearchStatistics::default();
        self.shared.budget.snapshot(&mut spent);
        spent.work
    }

    /// Release the coordinator's retained state through a contained drop: a
    /// checker whose teardown panics becomes `WorkerPanicked`, never
    /// exhaustion, as in the scalar walk.
    fn release_coordinator(&mut self) -> Result<(), Incomplete> {
        self.coordinator.take().map_or(Ok(()), |cell| {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || drop(cell)))
                .map_err(|_| Incomplete::WorkerPanicked)
        })
    }

    pub(crate) fn counts_mut(&mut self) -> &mut RegionCounts {
        &mut self.statistics.counts
    }

    /// The region receipts: the workers' live counters, current while they
    /// run and complete when they have finished, and the coordinator's work:
    /// the producer extraction, restrictions and the original index. A
    /// worker's narrowing work reaches the live counter as it goes and is
    /// counted nowhere else.
    pub(crate) fn statistics(&self) -> RegionSearchStatistics {
        let live = &self.shared.live;
        let count =
            |counter: &AtomicU64| usize::try_from(Live::read(counter)).unwrap_or(usize::MAX);
        RegionSearchStatistics {
            counts: RegionCounts {
                regions: count(&live.regions),
                refuted: count(&live.refuted),
                leaves: count(&live.leaves),
                propagations: self
                    .statistics
                    .counts
                    .propagations
                    .saturating_add(Live::read(&live.propagations)),
                held: self
                    .statistics
                    .counts
                    .held
                    .saturating_add(Live::read(&live.held)),
                cut: self
                    .statistics
                    .counts
                    .cut
                    .saturating_add(Live::read(&live.cut)),
                work: self
                    .statistics
                    .counts
                    .work
                    .saturating_add(Live::read(&live.work)),
                support_work: self
                    .statistics
                    .counts
                    .support_work
                    .saturating_add(Live::read(&live.support_work)),
                founded_work: self
                    .statistics
                    .counts
                    .founded_work
                    .saturating_add(Live::read(&live.founded_work)),
                support_explanations: live
                    .support_explanations(&self.statistics.counts.support_explanations),
                conflict_explanations: live
                    .conflict_explanations(self.statistics.counts.conflict_explanations),
                bound_explanations: live
                    .bound_explanations(self.statistics.counts.bound_explanations),
                learning_occupancy: live
                    .learning_occupancy(self.statistics.counts.learning_occupancy),
                arithmetic: live.arithmetic(self.statistics.counts.arithmetic),
            },
            producers: self.statistics.producers,
            generator_order: self.statistics.generator_order,
            parity: self.statistics.parity,
            cardinality: self.statistics.cardinality,
            images: self.statistics.images,
            frontier: None,
            frontier_order: None,
            workers: Some(RegionWorkerStatistics {
                configured: self.shared.workers,
                engagement_work: self.threshold,
                engagement: self.record.public(),
                query_division: self.query_division(),
            }),
        }
        .with_runtime_arithmetic()
    }

    /// The published queries and who served their regions, current while the
    /// workers run.
    fn query_division(&self) -> QueryDivisionStatistics {
        let (served, servers, peak_served) = self.shared.inner.served();
        QueryDivisionStatistics {
            division: self.shared.division,
            published: Live::read(&self.shared.live.published),
            served,
            stolen: Live::read(&self.shared.live.stolen),
            servers,
            peak_served,
        }
    }

    /// The membership receipts: the counters current while the walk runs,
    /// and the certificate and reduct receipts, the coordinator's merged
    /// after each of its pulls and the workers' when they finish.
    pub(crate) fn merged(&self) -> Statistics {
        let live = &self.shared.live;
        Statistics {
            candidates: Live::read(&self.shared.candidates),
            countermodel_queries: Live::read(&live.countermodel_queries),
            countermodels: Live::read(&live.countermodels),
            phase_timings: self.shared.timed.then(|| live.timings()),
            ..self.merged
        }
    }

    /// Restrict every region not yet visited to the classical models of
    /// `restriction`; the workers read it before their next narrowing.
    /// Indexing it is charged to the shared allowance the workers draw on,
    /// and the enumeration's counters take the charge at once.
    pub(crate) fn restrict(
        &mut self,
        restriction: &Theory,
        budget: &mut Budget<'_>,
    ) -> Result<(), Incomplete> {
        if matches!(self.record, WalkRecord::NotBegun) {
            self.synchronize_budget(budget.statistics)?;
        }
        let narrower = super::original_index::prepare(
            restriction,
            self.shared.limits.max_native_narrowing_bytes,
            budget.cancellation,
        )?;
        self.shared.budget.charge(narrower.work())?;
        self.account(budget);
        self.statistics.counts.work += narrower.work();
        let mut restrictions = self
            .shared
            .restrictions
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        restrictions
            .permanent
            .try_reserve(1)
            .map_err(|_| Incomplete::Allocation)?;
        restrictions
            .permanent
            .push(Arc::new((restriction.clone(), narrower)));
        Ok(())
    }

    /// A worker's existing snapshot may finish under the old generation;
    /// future snapshots see this replacement and all permanent restrictions.
    ///
    /// This follows `Bound::tightened`'s order but stays separate from it: the
    /// charge lands on the workers' shared allowance, synchronized first, and
    /// is accounted to the caller's budget even when refused.
    pub(crate) fn tighten(
        &mut self,
        restriction: &Theory,
        generation: u64,
        budget: &mut Budget<'_>,
    ) -> Result<(), Incomplete> {
        budget.cancellation.poll()?;
        if matches!(self.record, WalkRecord::NotBegun) {
            self.synchronize_budget(budget.statistics)?;
        }
        let bound = Bound::prepare(
            restriction,
            generation,
            self.shared.limits.max_native_narrowing_bytes,
            budget.cancellation,
        )?;
        let charged = self.shared.budget.charge(bound.work());
        self.account(budget);
        charged?;
        let work = self
            .statistics
            .counts
            .work
            .checked_add(bound.work())
            .ok_or(Incomplete::CounterOverflow)?;
        self.statistics.counts.work = work;
        budget.cancellation.poll()?;
        let previous = self
            .shared
            .restrictions
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .bound
            .replace(bound);
        // Release retired storage outside the readers' snapshot lock.
        drop(previous);
        Ok(())
    }

    pub(super) fn permits_determined(
        &mut self,
        candidate: &Interpretation,
        budget: &mut Budget<'_>,
        timings: &mut Option<crate::SearchPhaseTimings>,
    ) -> Result<bool, Incomplete> {
        if !matches!(self.record, WalkRecord::NotBegun) {
            return Err(Incomplete::LateCertificate);
        }
        let restrictions = self
            .shared
            .restrictions
            .read()
            .unwrap_or_else(PoisonError::into_inner);
        super::regions::permits(
            &restrictions,
            self.shared.filter.as_ref(),
            candidate,
            &mut self.scratch,
            budget,
            &mut self.statistics.counts,
            timings,
        )
    }

    /// The next verified stable model, or `None` once the root is covered.
    /// Begins the walk on the first call and steps it on the coordinator until
    /// its charged work reaches the engagement threshold, then starts the
    /// workers, handing each a clone of `index`, the enumeration's one original
    /// index, with the certificate the enumeration held when the walk began,
    /// timing their phases when `timed`. A raised stop is returned once every
    /// model already verified has been returned, and on every later call,
    /// `stop()` included; a walk closed without a stop returns
    /// `ClosedEnumerator`.
    pub(crate) fn propose(
        &mut self,
        index: &Arc<IndexedTheory>,
        certificate: Option<&Arc<Certification>>,
        timed: bool,
        budget: &mut Budget<'_>,
    ) -> Result<Option<Interpretation>, Incomplete> {
        self.propose_with(
            index,
            certificate,
            timed,
            budget,
            &mut |charged, remaining| charged >= remaining,
        )
    }

    /// `propose`, asking `reached(charged, remaining)` whether a coordinator
    /// pull, having charged `charged`, has reached the engagement threshold,
    /// `remaining` beyond the coordinator's work in earlier pulls: on entry to
    /// each coordinator iteration, so after each step that returned no model,
    /// and before each narrowing of a step's leaf query. A walk that never
    /// engages never asks it.
    fn propose_with(
        &mut self,
        index: &Arc<IndexedTheory>,
        certificate: Option<&Arc<Certification>>,
        timed: bool,
        budget: &mut Budget<'_>,
        reached: &mut impl FnMut(u64, u64) -> bool,
    ) -> Result<Option<Interpretation>, Incomplete> {
        if self.exhausted {
            return Ok(None);
        }
        if matches!(self.record, WalkRecord::NotBegun) {
            self.begin(certificate, timed, budget)?;
        }
        if matches!(self.record, WalkRecord::Unengaged { .. }) {
            match self.pull_coordinator(index, budget, reached)? {
                Coordinated::Answer(answer) => return Ok(answer),
                Coordinated::Engage => self.engage(index, budget)?,
            }
        }
        self.receive(budget)
    }

    /// Receive the next model the workers verified, waiting in rounds of
    /// `IDLE_WAIT` that poll the caller's cancellation; once every worker has
    /// finished, join them and end the walk.
    fn receive(&mut self, budget: &mut Budget<'_>) -> Result<Option<Interpretation>, Incomplete> {
        loop {
            budget.cancellation.poll()?;
            // A closed walk answers alike in every state: its recorded stop
            // first, and else the closed enumerator.
            let Some(receiver) = self.receiver.as_ref() else {
                return Err(self
                    .shared
                    .stopped()
                    .unwrap_or(Incomplete::ClosedEnumerator));
            };
            match receiver.recv_timeout(IDLE_WAIT) {
                Ok(model) => {
                    self.account(budget);
                    return Ok(Some(model));
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    // Every worker has finished: the channel holds nothing
                    // more, so the stop, if one was raised, follows every
                    // model the workers verified.
                    let joined = self.join();
                    self.account(budget);
                    if let Some(error) = self.shared.stopped() {
                        return Err(error);
                    }
                    joined?;
                    // Clean completion with no stop: every region created was
                    // resolved, so the frontier counter is exactly zero. This
                    // guards the accounting-regression class (a missing or
                    // doubled decrement, or a total premature exit that abandons
                    // regions) that the exact-family check cannot see.
                    debug_assert_eq!(
                        self.shared.frontier.termination.unresolved(),
                        0,
                        "clean completion left regions outstanding"
                    );
                    self.exhausted = true;
                    return Ok(None);
                }
            }
        }
    }

    /// Before workers own leases, the coordinator's counters include every
    /// setup charge, including certificate configuration since construction.
    /// Reconcile them before another restriction or the walk begins.
    fn synchronize_budget(&mut self, statistics: SearchStatistics) -> Result<(), Incomplete> {
        let shared = Arc::get_mut(&mut self.shared).ok_or(Incomplete::InvalidWitness)?;
        shared.budget = SharedBudget::new(shared.limits.search, statistics);
        Ok(())
    }

    /// Begin the walk at the first pull: poll cancellation and refuse a closed
    /// walk, leaving it unbegun in either case; synchronize the budget and install the
    /// certificate and the timing flag, while no other party holds the shared
    /// structure; record the beginning; and create the coordinator's retained
    /// state unless the threshold is zero. A timing enable made after the walk
    /// has begun is ignored for the whole walk.
    fn begin(
        &mut self,
        certificate: Option<&Arc<Certification>>,
        timed: bool,
        budget: &mut Budget<'_>,
    ) -> Result<(), Incomplete> {
        budget.cancellation.poll()?;
        if self.shared.frontier.termination.is_closed() {
            return Err(self
                .shared
                .stopped()
                .unwrap_or(Incomplete::ClosedEnumerator));
        }
        let shared = Arc::get_mut(&mut self.shared).ok_or(Incomplete::InvalidWitness)?;
        shared.budget = SharedBudget::new(shared.limits.search, budget.statistics);
        // The certificate is shared read-only; the Arc is cloned into the
        // shared structure before any other party holds it.
        shared.certificate = certificate.map(Arc::clone);
        shared.timed = timed;
        self.record = WalkRecord::Unengaged {
            since: Instant::now(),
            elapsed: Duration::ZERO,
            walking: Duration::ZERO,
            work: 0,
        };
        if self.threshold != Some(0) {
            // The coordinator's learned search would hold up the workers'
            // start for its whole length, so only a walk that never engages
            // lets it run; otherwise worker 0, which continues the
            // coordinator's walk, does.
            let designated = self.threshold.is_none();
            self.coordinator = Some(CoordinatorCell::new(Arc::clone(&self.shared), |shared| {
                Coordinator {
                    workspaces: Workspaces::for_walker(shared, designated),
                    report: WorkerReport::for_walk(shared),
                    reported: SearchPhaseTimings::default(),
                }
            }));
        }
        Ok(())
    }

    /// One coordinator pull: its walk, then the end of its coordinator part
    /// (the lease settled and dropped, the membership receipts merged and
    /// taken, the record updated if it stepped, the shared allowance
    /// accounted), then the exit's own effect.
    fn pull_coordinator(
        &mut self,
        index: &Arc<IndexedTheory>,
        budget: &mut Budget<'_>,
        reached: &mut impl FnMut(u64, u64) -> bool,
    ) -> Result<Coordinated, Incomplete> {
        let WalkRecord::Unengaged { work, .. } = self.record else {
            return Err(Incomplete::InvalidWitness);
        };
        // What this pull may charge before the walk engages: the threshold
        // less the coordinator's work in earlier pulls.
        let remaining = self
            .threshold
            .map(|threshold| threshold.saturating_sub(work));
        let entry = Instant::now();
        let settled = self.settled_work();
        let caller = budget.cancellation;
        let merged = &mut self.merged;
        let original: &IndexedTheory = index;
        let (exit, stepped, merge) = match self.coordinator.as_mut() {
            Some(cell) => cell.with_dependent_mut(|shared, coordinator| {
                coordinate(
                    shared,
                    Some(coordinator),
                    original,
                    caller,
                    remaining,
                    reached,
                    merged,
                )
            }),
            None => coordinate(
                &self.shared,
                None,
                original,
                caller,
                remaining,
                reached,
                merged,
            ),
        };
        if stepped {
            let charged = self.settled_work().saturating_sub(settled);
            self.record.add_pull(entry, charged);
        }
        self.account(budget);
        match merge {
            Ok(()) => self.conclude(exit, budget),
            Err(error) => self.stop_merge(exit, error),
        }
    }

    /// The effect of a coordinator pull's exit, its receipts merged.
    fn conclude(&mut self, exit: Exit, budget: &mut Budget<'_>) -> Result<Coordinated, Incomplete> {
        match exit {
            Exit::Model(model) => Ok(Coordinated::Answer(Some(model))),
            Exit::Resolved => self.resolve(budget),
            Exit::Threshold => Ok(Coordinated::Engage),
            Exit::Cancelled(error) => Err(error),
            Exit::Closed => Err(self
                .shared
                .stopped()
                .unwrap_or(Incomplete::ClosedEnumerator)),
            Exit::Failed | Exit::Panicked => {
                let _ = self.teardown();
                Err(self.shared.stopped().unwrap_or(Incomplete::InvalidWitness))
            }
        }
    }

    /// Raise a pull's failed merge as join raises its merge failure. A model
    /// in hand is still returned; the stop follows on the next pull.
    fn stop_merge(&mut self, exit: Exit, error: Incomplete) -> Result<Coordinated, Incomplete> {
        self.shared.stop(error);
        let _ = self.teardown();
        match exit {
            Exit::Model(model) => Ok(Coordinated::Answer(Some(model))),
            _ => Err(self.shared.stopped().unwrap_or(error)),
        }
    }

    /// End an unengaged walk whose coordinator resolved every region: deliver
    /// the coordinator's tier boundary, release its state and the frontier,
    /// and exhaust the walk.
    fn resolve(&mut self, budget: &mut Budget<'_>) -> Result<Coordinated, Incomplete> {
        if let Err(error) = self.deliver_coordinator() {
            self.shared.stop(error);
            let _ = self.teardown();
            self.account(budget);
            return Err(self.shared.stopped().unwrap_or(error));
        }
        self.account(budget);
        if let Err(error) = self.release_coordinator() {
            self.shared.stop(error);
            let _ = self.teardown();
            return Err(self.shared.stopped().unwrap_or(error));
        }
        self.release_frontier();
        debug_assert_eq!(
            self.shared.frontier.termination.unresolved(),
            0,
            "a resolved walk left regions outstanding"
        );
        self.exhausted = true;
        Ok(Coordinated::Answer(None))
    }

    fn engage(
        &mut self,
        index: &Arc<IndexedTheory>,
        budget: &mut Budget<'_>,
    ) -> Result<(), Incomplete> {
        self.engage_with(budget, |shared, slot, sender| {
            let original = Arc::clone(index);
            zetesis_algebra::threads::spawn("zetesis-region", move || {
                contain_worker(&shared, || worker(&shared, &original, slot, &sender))
            })
        })
    }

    /// Start the workers: release the coordinator's state, then reserve the
    /// handles and spawn every slot in order, so worker 0 continues the
    /// coordinator's depth-first walk from deque 0 and the others steal from
    /// it. Thread creation is an execution boundary: a refused reservation or
    /// spawn records the threads actually launched, raises `Allocation`,
    /// and runs the teardown, which joins the launched subset and discards the
    /// models it queued, before the incomplete result escapes.
    fn engage_with(
        &mut self,
        budget: &mut Budget<'_>,
        mut spawn: impl FnMut(
            Arc<Shared>,
            usize,
            SyncSender<Interpretation>,
        ) -> std::io::Result<JoinHandle<Option<WorkerReport>>>,
    ) -> Result<(), Incomplete> {
        if !matches!(self.record, WalkRecord::Unengaged { .. }) {
            return Err(Incomplete::InvalidWitness);
        }
        // The coordinator delivers before it hands over, so the workers seed
        // what it learned.
        if let Err(error) = self
            .deliver_coordinator()
            .and_then(|()| self.release_coordinator())
        {
            self.shared.stop(error);
            let _ = self.teardown();
            self.account(budget);
            return Err(self.shared.stopped().unwrap_or(error));
        }
        let start = Instant::now();
        let launched = self.launch(&mut spawn);
        self.record.engage(start, self.handles.len());
        if let Err(error) = launched {
            self.shared.stop(error);
            let _ = self.teardown();
            self.account(budget);
            return Err(error);
        }
        Ok(())
    }

    /// Reserve the handles, then spawn each slot and push its handle as it is
    /// created, so the handles are the threads actually launched at every
    /// point. The original sender is dropped on return.
    fn launch(
        &mut self,
        spawn: &mut impl FnMut(
            Arc<Shared>,
            usize,
            SyncSender<Interpretation>,
        ) -> std::io::Result<JoinHandle<Option<WorkerReport>>>,
    ) -> Result<(), Incomplete> {
        self.handles
            .try_reserve(self.shared.workers)
            .map_err(|_| Incomplete::Allocation)?;
        let sender = self.sender.take().ok_or(Incomplete::ClosedEnumerator)?;
        for index in 0..self.shared.workers {
            let handle = spawn(Arc::clone(&self.shared), index, sender.clone())
                .map_err(|_| Incomplete::Allocation)?;
            self.handles.push(handle);
        }
        Ok(())
    }

    /// Wait for every worker and merge its membership receipts; its region
    /// receipts are already in the live counters.
    ///
    /// # Errors
    /// A merged count beyond its width is the counter refusal.
    fn join(&mut self) -> Result<(), Incomplete> {
        let mut failure = None;
        for handle in self.handles.drain(..) {
            let result = match handle.join() {
                Ok(Some(report)) => {
                    #[cfg(test)]
                    tests::record_candidate_worker(&report);
                    merge_membership(&mut self.merged, &report.statistics)
                }
                Ok(None) => Ok(()),
                Err(_) => Err(Incomplete::WorkerPanicked),
            };
            if let Err(error) = result {
                self.shared.stop(error);
                failure.get_or_insert(error);
            }
        }
        // No worker can still own or publish work. Release abandoned payloads
        // and high-water entry capacity even if the caller keeps the enumerator.
        self.release_frontier();
        failure.map_or(Ok(()), Err)
    }

    /// Release every deque's payloads and capacity, the published queries'
    /// included, once no party can still own or publish work.
    fn release_frontier(&self) {
        self.shared.frontier.release();
        self.shared.inner.release();
    }

    /// The shared allowance's spent work and decisions become the
    /// enumeration's search counters.
    fn account(&self, budget: &mut Budget<'_>) {
        let mut spent = SearchStatistics::default();
        self.shared.budget.snapshot(&mut spent);
        budget.statistics.work = budget.statistics.work.max(spent.work);
        budget.statistics.decisions = budget.statistics.decisions.max(spent.decisions);
    }
}

/// An unwinding worker cannot account for the frontier it held. Close the
/// run immediately, waking idle peers, and preserve an incomplete outcome.
fn contain_worker(shared: &Shared, run: impl FnOnce() -> WorkerReport) -> Option<WorkerReport> {
    if let Ok(report) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) {
        Some(report)
    } else {
        shared.stop(Incomplete::WorkerPanicked);
        None
    }
}

impl Drop for ParallelRegions {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

/// Merge a joined worker's certificate and reduct receipts; its candidate,
/// query and countermodel counts reached the live counters as it went, and
/// the coordinator counts the stable models it returns. A peak is the largest
/// of any one workspace's. A sum beyond its counter's width is the counter
/// refusal.
fn merge_membership(into: &mut Statistics, from: &Statistics) -> Result<(), Incomplete> {
    fn add(counter: &mut u64, value: u64) -> Result<(), Incomplete> {
        *counter = counter
            .checked_add(value)
            .ok_or(Incomplete::CounterOverflow)?;
        Ok(())
    }
    add(&mut into.reduct.original_work, from.reduct.original_work)?;
    add(
        &mut into.reduct.frozen_positive_attempts,
        from.reduct.frozen_positive_attempts,
    )?;
    add(
        &mut into.reduct.frozen_positive_completed,
        from.reduct.frozen_positive_completed,
    )?;
    add(
        &mut into.reduct.frozen_positive_preparation_work,
        from.reduct.frozen_positive_preparation_work,
    )?;
    add(
        &mut into.reduct.frozen_positive_work,
        from.reduct.frozen_positive_work,
    )?;
    into.reduct.peak_workspace_bytes = into
        .reduct
        .peak_workspace_bytes
        .max(from.reduct.peak_workspace_bytes);
    into.reduct
        .inner_preparation
        .merge(&from.reduct.inner_preparation)?;
    if let Some(from) = from.certified.as_ref() {
        let into = into.certified.get_or_insert_default();
        add(&mut into.checks, from.checks)?;
        add(&mut into.stable, from.stable)?;
        add(&mut into.refuted, from.refuted)?;
        add(&mut into.failed, from.failed)?;
        add(&mut into.checking_work, from.checking_work)?;
        into.tight_check_peak_bytes =
            match (into.tight_check_peak_bytes, from.tight_check_peak_bytes) {
                (Some(a), Some(b)) => Some(a.max(b)),
                (a, b) => a.or(b),
            };
        into.positive_check_peak_bytes = match (
            into.positive_check_peak_bytes,
            from.positive_check_peak_bytes,
        ) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
        into.stratified_check_peak_bytes = match (
            into.stratified_check_peak_bytes,
            from.stratified_check_peak_bytes,
        ) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
    }
    into.reduct.regions.add(from.reduct.regions)
}

/// One coordinator pull's walk, with its guards in this order at every
/// iteration: the caller's cancellation; a closed walk; a resolved frontier;
/// the engagement threshold, `remaining` work beyond the coordinator's earlier
/// pulls (`None`: never), asked through `reached` with the pull's charged
/// work; then a step of the newest region of deque 0 through `advance`, under
/// the pull's one lease, taken at its first step. A step's error or panic is
/// raised as the shared stop before the pull's coordinator part ends, so it is
/// the stop reported.
///
/// Before returning, the lease is settled and dropped, and unless a step
/// panicked the coordinator's certificate and reduct receipts are merged into
/// `merged` and taken. Returns the exit, whether the pull stepped, and the
/// merge's outcome.
///
/// Between iterations the outstanding count equals the length of deque 0,
/// every other deque is empty, no region is in hand and no worker exists, so
/// deque 0 cannot be empty at the step; an empty deque or a missing
/// coordinator state is an inconsistency, refused as an invalid witness and
/// never taken for exhaustion. Each iteration returns, engages or steps, and
/// a step splits or resolves a region of a finite tree, so the pull ends.
///
/// A step's leaf query publishes only before a narrowing at which the pull's
/// charged work has reached the threshold, asked through `reached` before each
/// of its narrowings, unless the walk never divides its queries; a narrowing
/// in progress is never interrupted. Its pending regions then go to inner
/// deque 0 and the pull engages at once: at engagement every outstanding
/// region is in deque 0, except at most one leaf, held by its published query,
/// whose pending regions are all in inner deque 0, and the outstanding count
/// is deque 0's length plus that leaf. No query is then running on the
/// coordinator's workspaces, which engagement releases.
fn coordinate<'a>(
    shared: &'a Shared,
    mut coordinator: Option<&mut Coordinator<'a>>,
    original: &IndexedTheory,
    caller: &Cancellation,
    remaining: Option<u64>,
    reached: &mut impl FnMut(u64, u64) -> bool,
    merged: &mut Statistics,
) -> (Exit, bool, Result<(), Incomplete>) {
    let mut lease: Option<WorkLease<'a>> = None;
    let mut search = SearchStatistics::default();
    let mut stepped = false;
    let exit = loop {
        let stateless = coordinator.is_none();
        if let Some(exit) = guard_exit(shared, caller, remaining, stateless, reached, search.work) {
            break exit;
        }
        let (Some(coordinator), Some(entry)) =
            (coordinator.as_deref_mut(), shared.frontier.take_local(0))
        else {
            shared.stop(Incomplete::InvalidWitness);
            break Exit::Failed;
        };
        stepped = true;
        let quota = lease
            .take()
            .unwrap_or_else(|| shared.budget.lease(&shared.cancellation));
        let mut budget = Budget {
            quota,
            limits: shared.limits.search,
            cancellation: &shared.cancellation,
            statistics: search,
        };
        let timing = match (shared.division, remaining) {
            (QueryDivision::Never, _) | (_, None) => Timing::Inline,
            (_, Some(remaining)) => Timing::Coordinator {
                remaining,
                reached: &mut *reached,
            },
        };
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            advance(
                shared,
                original,
                (entry, 0),
                &mut coordinator.workspaces,
                &mut budget,
                (&mut coordinator.report, &mut coordinator.reported),
                timing,
            )
        }));
        search = budget.statistics;
        lease = Some(budget.quota);
        if let Some(exit) = step_exit(shared, outcome) {
            break exit;
        }
    };
    if let Some(lease) = lease {
        lease.settle();
    }
    let merge = merge_receipts(coordinator.filter(|_| stepped), &exit, merged);
    (exit, stepped, merge)
}

/// The guards a coordinator iteration asks before it steps, in their order:
/// the caller's cancellation; a closed walk; a resolved frontier; the
/// engagement threshold, `remaining` work beyond the coordinator's earlier
/// pulls (`None`: never), asked through `reached` with the pull's charged
/// work. A `stateless` coordinator, under a zero threshold, engages before any
/// step. `None`: step.
fn guard_exit(
    shared: &Shared,
    caller: &Cancellation,
    remaining: Option<u64>,
    stateless: bool,
    reached: &mut impl FnMut(u64, u64) -> bool,
    charged: u64,
) -> Option<Exit> {
    if let Err(stop) = caller.poll() {
        return Some(Exit::Cancelled(stop.into()));
    }
    if shared.frontier.termination.is_closed() {
        return Some(Exit::Closed);
    }
    if shared.frontier.termination.is_resolved() {
        return Some(Exit::Resolved);
    }
    remaining
        .is_some_and(|remaining| stateless || reached(charged, remaining))
        .then_some(Exit::Threshold)
}

/// The exit a coordinator step's outcome ends the pull with, raising a step's
/// error or panic as the shared stop. `None`: iterate again.
fn step_exit(
    shared: &Shared,
    outcome: std::thread::Result<Result<Stepped, Incomplete>>,
) -> Option<Exit> {
    match outcome {
        Ok(Ok(Stepped::Split | Stepped::Resolved(None))) => None,
        Ok(Ok(Stepped::Resolved(Some(model)))) => Some(Exit::Model(model)),
        // Published only at the threshold: the workers serve it now.
        Ok(Ok(Stepped::Published)) => Some(Exit::Threshold),
        Ok(Err(error)) => {
            shared.stop(error);
            Some(Exit::Failed)
        }
        Err(_) => {
            shared.stop(Incomplete::WorkerPanicked);
            Some(Exit::Panicked)
        }
    }
}

/// Merge a pull's coordinator receipts into `merged` and take them, when the
/// pull stepped (`coordinator` is then present). A panicking pull's receipts
/// are discarded with the coordinator's state, as a panicked worker's report
/// is.
fn merge_receipts(
    coordinator: Option<&mut Coordinator<'_>>,
    exit: &Exit,
    merged: &mut Statistics,
) -> Result<(), Incomplete> {
    match (coordinator, exit) {
        (None, _) | (_, Exit::Panicked) => Ok(()),
        (Some(coordinator), _) => coordinator.report.merge_into(merged),
    }
}

/// Step one region through `step`, then publish its phase timings to the live
/// counters as the difference from the reported baseline, and resolve the
/// region once when it is resolved. The workers and the coordinator both
/// drive this one unit, so they step alike. A leaf whose query was published
/// is not resolved here: it stays outstanding until its query is decided.
fn advance<'a>(
    shared: &'a Shared,
    original: &IndexedTheory,
    (entry, index): (Pending, usize),
    workspaces: &mut Workspaces<'a>,
    budget: &mut Budget<'a, WorkLease<'a>>,
    (report, reported): (&mut WorkerReport, &mut SearchPhaseTimings),
    timing: Timing<'_>,
) -> Result<Stepped, Incomplete> {
    let stepped = step(
        shared,
        original,
        (entry, index),
        workspaces,
        budget,
        report,
        timing,
    );
    publish_timings(shared, (report, reported));
    // A resolved region leaves the frontier: resolve once, here, so the count
    // has exactly one structural decrement point.
    if let Ok(Stepped::Resolved(_)) = stepped {
        shared.frontier.termination.resolve();
    }
    stepped
}

/// Publish a party's phase timings to the live counters as the difference
/// from its reported baseline.
fn publish_timings(shared: &Shared, (report, reported): (&WorkerReport, &mut SearchPhaseTimings)) {
    if let Some(measured) = report.statistics.phase_timings {
        shared.live.add_timings(reported, &measured);
        *reported = measured;
    }
}

/// One worker's walk over `original`, the enumeration's index, until the run
/// closes, a stop is raised, or the enumeration stops listening.
fn worker(
    shared: &Shared,
    original: &IndexedTheory,
    index: usize,
    sender: &SyncSender<Interpretation>,
) -> WorkerReport {
    let mut report = WorkerReport::for_walk(shared);
    let mut reported = SearchPhaseTimings::default();
    let mut search = SearchStatistics::default();
    let mut workspaces = Workspaces::for_walker(shared, index == 0);
    // One lease serves this worker's consecutive regions, so the shared ledger
    // is locked about twice per grant rather than twice per region. It settles
    // before this worker steals or waits for another region and before it sends
    // a model; a reservation settles it first, and exit or unwinding drops it.
    // No unused permit is held where this worker could block.
    let mut quota = shared.budget.lease(&shared.cancellation);
    loop {
        // Honour a stop or the walk's end before taking any region, so a
        // worker with a deep deque does not run its whole subtree on after a
        // stop was raised, nor serve a decided query's regions after the end.
        if shared.frontier.termination.has_ended() {
            break;
        }
        // Its own published regions first, then its own candidate regions.
        let local = shared
            .inner
            .take_local(index)
            .map(|entry| Work::Published(entry, Taken::Own))
            .or_else(|| {
                shared
                    .frontier
                    .take_local(index)
                    .map(Work::PartialInterpretation)
            });
        if local.is_none() {
            quota.settle();
        }
        let Some(work) = local.or_else(|| find_work(shared, index, IDLE_WAIT)) else {
            break;
        };
        let mut budget = Budget {
            quota,
            limits: shared.limits.search,
            cancellation: &shared.cancellation,
            statistics: search,
        };
        let model = match work {
            Work::PartialInterpretation(entry) => advance(
                shared,
                original,
                (entry, index),
                &mut workspaces,
                &mut budget,
                (&mut report, &mut reported),
                Timing::Worker,
            )
            .map(|stepped| match stepped {
                // A split's children are on this worker's deque; `outstanding`
                // was already incremented before they were pushed. A published
                // leaf stays outstanding, and its regions on this worker's
                // inner deque.
                Stepped::Split | Stepped::Published => None,
                // `advance` resolved the region once.
                Stepped::Resolved(model) => model,
            }),
            // A published region's error was raised as the walk's stop before
            // its region was retired; raising it again keeps the first stop.
            Work::Published(entry, taken) => inner::serve(
                shared,
                original,
                (entry, taken, index),
                &mut workspaces,
                &mut budget,
                (&mut report, &mut reported),
            ),
        };
        search = budget.statistics;
        quota = budget.quota;
        match model {
            Ok(None) => {}
            Ok(Some(model)) => {
                quota.settle();
                if sender.send(model).is_err() {
                    shared.close();
                    break;
                }
            }
            Err(error) => {
                shared.stop(error);
                break;
            }
        }
    }
    // The worker's end is a tier boundary once every region is resolved; a
    // stopped walk has no use for the delivery.
    if shared.frontier.termination.is_resolved() && shared.stopped().is_none() {
        let mut budget = Budget {
            quota,
            limits: shared.limits.search,
            cancellation: &shared.cancellation,
            statistics: search,
        };
        if let Err(error) = deliver(shared, &mut workspaces, &mut budget, &mut report) {
            shared.stop(error);
        }
    }
    report
}

/// Deliver a walker's tier at a boundary of its walk, on its own budget, and
/// publish the reads to the live counters.
fn deliver<Q: crate::budget::Quota>(
    shared: &Shared,
    workspaces: &mut Workspaces<'_>,
    budget: &mut Budget<'_, Q>,
    report: &mut WorkerReport,
) -> Result<(), Incomplete> {
    let before = report.regions;
    let delivered = shared.parts.deliver_tier(
        &mut workspaces.tier,
        &mut workspaces.scratch,
        budget,
        &mut report.regions,
    );
    publish_counts(shared, &before, &report.regions);
    delivered
}

/// Publish a walker's narrowing and learning counts since `before` to the
/// live counters.
fn publish_counts(shared: &Shared, before: &RegionCounts, after: &RegionCounts) {
    shared
        .live
        .add_arithmetic(before.arithmetic, after.arithmetic);
    Live::add(
        &shared.live.propagations,
        after.propagations - before.propagations,
    );
    Live::add(&shared.live.held, after.held - before.held);
    Live::add(&shared.live.cut, after.cut - before.cut);
    Live::add(
        &shared.live.support_work,
        after.support_work - before.support_work,
    );
    Live::add(
        &shared.live.founded_work,
        after.founded_work - before.founded_work,
    );
    Live::add(&shared.live.work, after.work - before.work);
    shared
        .live
        .add_support_explanations(&before.support_explanations, &after.support_explanations);
    shared
        .live
        .add_conflict_explanations(&before.conflict_explanations, &after.conflict_explanations);
    shared
        .live
        .add_bound_explanations(&before.bound_explanations, &after.bound_explanations);
    shared
        .live
        .add_learning_occupancy(&before.learning_occupancy, &after.learning_occupancy);
}

/// What a worker takes, from its own deque or a peer's.
enum Work {
    /// A pending partial interpretation of the candidate search.
    PartialInterpretation(Pending),
    /// A pending partial interpretation of a published query, one candidate's
    /// counterexample search, and where it was taken from.
    Published(InnerEntry, Taken),
}

/// Where a published region was taken from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Taken {
    Own,
    Stolen,
}

/// Steal a region from another worker, waiting while any remains: a peer's
/// oldest published region first, then a peer's oldest candidate region.
/// `None` when the whole frontier is resolved or a stop closed the run.
/// `idle_wait` bounds how long an idle worker waits before it looks for a
/// region again and polls cancellation; a publication or the end of the walk
/// ends the wait at once.
fn find_work(shared: &Shared, index: usize, idle_wait: Duration) -> Option<Work> {
    shared.frontier.find_work(
        idle_wait,
        &shared.cancellation,
        |_| {
            shared
                .inner
                .steal(index)
                .map(|entry| Work::Published(entry, Taken::Stolen))
                .or_else(|| {
                    shared
                        .frontier
                        .steal(index)
                        .map(Work::PartialInterpretation)
                })
        },
        |error| shared.stop(error),
    )
}

/// What one `step` did to its region: split it into two children (now on the
/// worker's deque), resolved it — refuted, or a leaf with an optional
/// verified model — or published its leaf's query. The caller decrements
/// `outstanding` once, on `Resolved`; a published leaf stays outstanding until
/// its query is decided.
enum Stepped {
    Split,
    Resolved(Option<Interpretation>),
    Published,
}

/// What one worker reuses across its regions: the narrowing worklists, the
/// reduct-membership state and the region filter's worker, made when first
/// needed.
struct Workspaces<'a> {
    scratch: NarrowingScratch,
    /// The sharing state of the scratch's tier of learned rows.
    tier: super::learned::Tier,
    membership: crate::reduct::State,
    certificate: certified::Workspace,
    filter: Option<crate::constraint_refutation::Worker<'a>>,
    retired_knowledge: Option<CandidateKnowledge>,
}

impl Workspaces<'_> {
    fn new() -> Self {
        Self {
            scratch: NarrowingScratch::default(),
            tier: super::learned::Tier::default(),
            membership: crate::reduct::State::default(),
            certificate: certified::Workspace::default(),
            filter: None,
            retired_knowledge: None,
        }
    }

    /// A walker's workspaces, its scratch set to the walk: running the
    /// size-specialized learned search when `designated`, so no walker falls
    /// back to its thread's name; told whether the walk optimizes; sharing
    /// the walk's completions; and yielding to its idle peers.
    fn for_walker(shared: &Shared, designated: bool) -> Self {
        let mut workspaces = Self::new();
        let scratch = &mut workspaces.scratch;
        scratch.designate_small_walker(designated);
        scratch.note_small_objective(shared.objective);
        scratch.share_small_completions(Arc::clone(&shared.completions));
        scratch.yield_small_search_to(Arc::clone(&shared.frontier.termination.idle_waiters));
        workspaces
    }

    /// Reuse a retired child outside the deque lock and publish its actual
    /// copy prefix before exposing success or failure to the split owner.
    fn copy_for_split(
        &mut self,
        shared: &Shared,
        parent: &CandidateKnowledge,
        budget: &mut Budget<'_, WorkLease<'_>>,
        counts: &mut RegionCounts,
    ) -> Result<CandidateKnowledge, Incomplete> {
        let copied = super::regions::copy_knowledge(parent, self.retired_knowledge.take(), budget);
        let before = *counts;
        let result = counts.add(copied.counts).and(copied.result);
        publish_counts(shared, &before, counts);
        result
    }
}

/// Narrow one region and act on it: refuted, split, or a leaf decided by
/// the reduct, or whose query `timing` published. A split publishes both
/// children onto this worker's deque.
fn step<'a>(
    shared: &'a Shared,
    original: &IndexedTheory,
    (mut entry, index): (Pending, usize),
    workspaces: &mut Workspaces<'a>,
    budget: &mut Budget<'a, WorkLease<'a>>,
    report: &mut WorkerReport,
    timing: Timing<'_>,
) -> Result<Stepped, Incomplete> {
    // The restrictions current when the region is taken, held for its
    // narrowing without the lock.
    let restrictions = shared
        .restrictions
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    report.regions.regions += 1;
    Live::add(&shared.live.regions, 1);
    let before = report.regions;
    let started = timing::start(report.statistics.phase_timings.as_ref());
    let mut check = shared
        .filter
        .as_ref()
        .map(|filter| crate::constraint_refutation::Check {
            filter,
            worker: &mut workspaces.filter,
            timings: &mut report.statistics.phase_timings,
        });
    // The tier draws the store's rows before its first narrowing, and counts
    // the region after it, delivering at the publication trigger.
    let narrowing = shared
        .parts
        .seed_tier(
            &mut workspaces.tier,
            &mut workspaces.scratch,
            budget,
            &mut report.regions,
        )
        .and_then(|()| shared.parts.reading(original.theory(), original.narrower()))
        .and_then(|reading| {
            super::regions::narrow(
                reading,
                &restrictions,
                &mut entry,
                &mut workspaces.scratch,
                budget,
                &mut report.regions,
                check.as_mut(),
            )
        })
        .and_then(|narrowing| {
            shared
                .parts
                .visited(
                    &mut workspaces.tier,
                    &mut workspaces.scratch,
                    budget,
                    &mut report.regions,
                )
                .map(|()| narrowing)
        });
    timing::finish(
        &mut report.statistics.phase_timings,
        Phase::Candidates,
        started,
    );
    publish_counts(shared, &before, &report.regions);
    let narrowing = narrowing?;
    let Some(entry) = requeue_deferred(shared, index, entry, narrowing)? else {
        return Ok(Stepped::Split);
    };
    let atom = match search::inspect(&entry, narrowing) {
        search::Step::Inconsistent => {
            report.regions.refuted += 1;
            Live::add(&shared.live.refuted, 1);
            workspaces.retired_knowledge = Some(entry.state);
            return Ok(Stepped::Resolved(None));
        }
        search::Step::Total => {
            report.regions.leaves += 1;
            Live::add(&shared.live.leaves, 1);
            return leaf(
                shared,
                original,
                &entry.region,
                budget,
                (&mut workspaces.membership, &mut workspaces.certificate),
                report,
                WalkPublication::new(shared, index, timing),
            );
        }
        search::Step::Choose(atom) => atom,
    };
    budget.decide()?;
    let cut_knowledge =
        match workspaces.copy_for_split(shared, &entry.state, budget, &mut report.regions) {
            Ok(knowledge) => knowledge,
            Err(error) => {
                shared.stop(error);
                drop(entry);
                return Err(error);
            }
        };
    let mut pending = Some(entry);
    if let Err(error) =
        shared.publish_split(index, &mut pending, atom, cut_knowledge, reserve_regions)
    {
        // Keep the unresolved parent until the typed stop is committed. This
        // non-resumable walk then abandons it; it was never resolved or split.
        shared.stop(error);
        drop(pending);
        return Err(error);
    }
    Ok(Stepped::Split)
}

/// A region whose narrowing asked to visit it after the others goes back to
/// the oldest end of this worker's deque, neither resolved nor split
/// (`None`); any other region, or one alone in an empty deque, is returned.
fn requeue_deferred(
    shared: &Shared,
    index: usize,
    mut entry: Pending,
    narrowing: zetesis_algebra::partial_interpretation::Narrowing,
) -> Result<Option<Pending>, Incomplete> {
    if !entry.take_deferred()
        || narrowing == zetesis_algebra::partial_interpretation::Narrowing::Inconsistent
        || shared.frontier.queue(index).is_empty()
    {
        return Ok(Some(entry));
    }
    match shared
        .frontier
        .requeue_oldest(index, entry, reserve_regions)
    {
        Ok(()) => Ok(None),
        Err((error, entry)) => {
            shared.stop(error);
            drop(entry);
            Err(error)
        }
    }
}

/// Decide a leaf as the scalar proposer does, unless `publication` publishes
/// its proper-subset query for any worker to serve.
fn leaf<'a>(
    shared: &Shared,
    original: &IndexedTheory,
    region: &PartialInterpretation,
    budget: &mut Budget<'a, WorkLease<'a>>,
    (membership, workspace): (&mut crate::reduct::State, &mut certified::Workspace),
    report: &mut WorkerReport,
    mut publication: WalkPublication<'_, '_>,
) -> Result<Stepped, Incomplete> {
    let candidate = super::regions::leaf_interpretation(original.theory(), region)?;
    shared
        .candidates
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |count| {
            (count < shared.limits.max_candidates).then(|| count + 1)
        })
        .map_err(|_| Incomplete::CandidateLimit)?;
    report.statistics.candidates += 1;
    let queries_before = report.statistics.countermodel_queries;
    let countermodels_before = report.statistics.countermodels;
    // `None`: the query was published, and the workers that serve it decide it.
    let decision: Result<Option<Decision>, Incomplete> =
        if let Some(certificate) = &shared.certificate {
            let mut search = budget.statistics;
            let wanted = certificate
                .checking_work_bound()?
                .min(shared.limits.max_verification_work);
            let reservation = budget.quota.reserve(wanted)?;
            let (verdict, _used) = Meter::under_reservation(reservation, |allowance| {
                let mut limits = shared.limits;
                limits.max_verification_work = allowance;
                if allowance < wanted {
                    // Only a shortage of global work lowers the search ceiling.
                    // A complete reservation preserves a stricter verification
                    // ceiling's own error attribution.
                    limits.search.max_work = search
                        .work
                        .checked_add(allowance)
                        .ok_or(Incomplete::CounterOverflow)?;
                }
                let verdict = certified::classify(
                    certificate,
                    workspace,
                    &candidate,
                    limits,
                    budget.cancellation,
                    &mut report.statistics,
                    &mut search,
                );
                let used = search.work - budget.statistics.work;
                Ok::<_, Incomplete>((verdict, used))
            })
            .map_err(crate::budget::reservation_failure)?;
            budget.statistics = search;
            verdict.map(|verdict| Some(Decision::from(verdict)))
        } else {
            membership
                .check_publishing(
                    (original.theory(), Some(original)),
                    &candidate,
                    shared.limits,
                    budget,
                    &mut report.statistics,
                    &mut publication,
                )
                .map(|queried| match queried {
                    Queried::Decided(check) => Some(Decision::from(check)),
                    Queried::Published(()) => None,
                })
        };
    // Query entry is a receipt even when membership checking stops before
    // producing a verdict. Publish it before propagating that failure.
    Live::add(
        &shared.live.countermodel_queries,
        report.statistics.countermodel_queries - queries_before,
    );
    Live::add(
        &shared.live.countermodels,
        report.statistics.countermodels - countermodels_before,
    );
    match decision? {
        None => Ok(Stepped::Published),
        Some(Decision::Stable) => Ok(Stepped::Resolved(Some(candidate))),
        Some(Decision::Refuted) => Ok(Stepped::Resolved(None)),
        Some(Decision::Invalid) => Err(Incomplete::InvalidWitness),
    }
}

#[cfg(test)]
mod tests;
