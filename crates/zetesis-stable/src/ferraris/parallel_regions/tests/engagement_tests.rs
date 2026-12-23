//! The coordinator phase, engagement and the walk's record.
use std::cell::Cell;
use std::collections::BTreeSet;
use std::sync::atomic::AtomicUsize;

use zetesis_ferraris::{AdmissionLimits, FormulaParts, Node};

use super::*;

/// A threshold no test's walk reaches: a walk under it engages only when its
/// threshold test says so.
const LATE: Engagement = Engagement::AfterWork(u64::MAX);
const WAIT: Duration = Duration::from_secs(2);

thread_local! {
    // Observed joined reports, never inferred from a work difference. The
    // handoff fixtures have no candidate refutations, so every such worker
    // reaches arithmetic and cannot reuse retired refutation knowledge.
    static CANDIDATE_WORKERS: Cell<usize> = const { Cell::new(0) };
    static ARITHMETIC_WORKERS: Cell<usize> = const { Cell::new(0) };
}

pub(super) fn record_candidate_worker(report: &WorkerReport) {
    if report.regions.regions != 0 {
        CANDIDATE_WORKERS.set(CANDIDATE_WORKERS.get() + 1);
        if report.regions.arithmetic.parity_passes > 0
            && report.regions.arithmetic.cardinality_passes == 0
        {
            ARITHMETIC_WORKERS.set(ARITHMETIC_WORKERS.get() + 1);
        }
    }
}

/// Compare identical arithmetic inputs/knowledge through their actual owners.
/// Only scratch capacity differs; both preparations preserve the same region.
/// The returned charge is one cold worker's extra work, not a fitted constant.
fn cold_arithmetic_scratch_work(theory: &Theory) -> u64 {
    assert!((1..=64).contains(&theory.atom_count()));
    let (search, index) = with_region_checks(walk(theory, Engagement::Never));
    let reading = search
        .shared
        .parts
        .reading(index.theory(), index.narrower())
        .unwrap();
    let prepared = reading.arithmetic.expect("the fixture prepares arithmetic");
    let parity_system = prepared
        .parity()
        .expect("the positive loops yield parity rows");
    assert!(
        prepared.cardinality().is_none(),
        "these loops have no checked counting family"
    );
    let cancellation = Cancellation::default();
    let inspect = |region: &mut PartialInterpretation,
                   parity: &mut zetesis_ferraris::ParityKnowledge,
                   scratch: &mut NarrowingScratch| {
        let before = region.clone();
        let mut meter = zetesis_algebra::Meter::local(u64::MAX);
        let parity =
            parity_system.inspect_reserved(region, parity, scratch, &cancellation, &mut meter);
        assert_eq!(
            parity.result,
            Ok(zetesis_algebra::partial_interpretation::RefinementOutcome::Unchanged)
        );
        assert_eq!(*region, before);
        assert_eq!(meter.charged(), parity.statistics.work);
        meter.charged()
    };
    let mut region = PartialInterpretation::new(theory.atom_count());
    let mut parity = parity_system.knowledge();
    let mut retained = NarrowingScratch::default();
    inspect(&mut region, &mut parity, &mut retained);
    let warm = inspect(&mut region.clone(), &mut parity.clone(), &mut retained);
    let cold = inspect(&mut region, &mut parity, &mut NarrowingScratch::default());
    let difference = cold.checked_sub(warm).expect("cold scratch does not reuse");
    assert!(
        difference > 0,
        "the fixture reaches allocated arithmetic scratch"
    );
    difference
}

fn retain_single_workspace_work(actual: &mut Outcome, expected: &Outcome, cold: u64) {
    assert_eq!(
        expected.refuted, 0,
        "the reference cannot recycle refutations"
    );
    assert_eq!(actual.refuted, 0, "workers cannot recycle refutations");
    let active = CANDIDATE_WORKERS.get();
    assert!((1..=2).contains(&active), "actual active workers: {active}");
    assert_eq!(
        ARITHMETIC_WORKERS.get(),
        active,
        "every active worker inspected parity and omitted the empty counting family"
    );
    let extra = u64::try_from(active).unwrap().checked_mul(cold).unwrap();
    assert_eq!(
        actual.work,
        expected.work.checked_add(extra).unwrap(),
        "one independently calibrated scratch initialization per active worker"
    );
    actual.work = actual.work.checked_sub(extra).unwrap();
}

/// The positive loop `a0 <- a1. a1 <- a0.` beside `choices` atomic choices:
/// with the loop true, every leaf is a classical model the reduct refutes,
/// and the walk interleaves those leaves with the stable models.
fn loop_beside_choices(choices: usize) -> Theory {
    let mut nodes = vec![
        Node::atom(0),
        Node::atom(1),
        Node::falsum(),
        Node::implies(1, 0),
        Node::implies(0, 1),
    ];
    let mut roots = vec![3, 4];
    for choice in 0..choices {
        let index = nodes.len();
        nodes.extend([
            Node::atom(2 + choice),
            Node::implies(index, 2),
            Node::or_pair([index, index + 1]),
        ]);
        roots.push(index + 2);
    }
    Theory::new(
        2 + choices,
        FormulaParts::new(nodes, vec![]).unwrap(),
        roots,
        AdmissionLimits::default(),
    )
    .unwrap()
}

/// The positive loop `a0 <- a2. a1 <- a0. a2 <- a1.` beside `choices` atomic
/// choices. Its three atoms keep it for the possible-foundedness pass, which
/// the support cut spares a loop of two.
fn loop_of_three_beside_choices(choices: usize) -> Theory {
    let mut nodes = vec![
        Node::atom(0),
        Node::atom(1),
        Node::atom(2),
        Node::falsum(),
        Node::implies(2, 0),
        Node::implies(0, 1),
        Node::implies(1, 2),
    ];
    let mut roots = vec![4, 5, 6];
    for choice in 0..choices {
        let index = nodes.len();
        nodes.extend([
            Node::atom(3 + choice),
            Node::implies(index, 3),
            Node::or_pair([index, index + 1]),
        ]);
        roots.push(index + 2);
    }
    Theory::new(
        3 + choices,
        FormulaParts::new(nodes, vec![]).unwrap(),
        roots,
        AdmissionLimits::default(),
    )
    .unwrap()
}

/// `loops` independent positive loops `a <- b. b <- a.`: a positive program
/// whose one stable model is empty, and whose every other leaf is a
/// classical model with a loop held true.
fn positive_loops(loops: usize) -> Theory {
    let mut nodes = Vec::new();
    let mut roots = Vec::new();
    for pair in 0..loops {
        let index = nodes.len();
        nodes.extend([
            Node::atom(2 * pair),
            Node::atom(2 * pair + 1),
            Node::implies(index + 1, index),
            Node::implies(index, index + 1),
        ]);
        roots.extend([index + 2, index + 3]);
    }
    Theory::new(
        2 * loops,
        FormulaParts::new(nodes, vec![]).unwrap(),
        roots,
        AdmissionLimits::default(),
    )
    .unwrap()
}

/// `n` independent tautologies `a | not a`: every leaf is a stable model.
fn tautologies(n: usize) -> Theory {
    let mut nodes = vec![Node::falsum()];
    let mut roots = Vec::new();
    for atom in 0..n {
        let index = nodes.len();
        nodes.extend([
            Node::atom(atom),
            Node::implies(index, 0),
            Node::or_pair([index, index + 1]),
        ]);
        roots.push(index + 2);
    }
    Theory::new(
        n,
        FormulaParts::new(nodes, vec![]).unwrap(),
        roots,
        AdmissionLimits::default(),
    )
    .unwrap()
}

/// The positive-program certificate: a leaf is stable exactly when it is the
/// program's least model.
fn positive(theory: &Theory) -> Arc<Certification> {
    let plan = zetesis_ferraris::PositivePlan::compile(
        theory,
        zetesis_ferraris::PositivePlanLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    Arc::new(Certification::Positive {
        plan,
        max_bytes: usize::MAX,
    })
}

fn tight(theory: &Theory) -> Arc<Certification> {
    let plan = zetesis_ferraris::TightPlan::compile(
        theory,
        zetesis_ferraris::TightPlanLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    Arc::new(Certification::Tight {
        plan: Arc::new(plan),
        max_bytes: u64::MAX,
    })
}

/// A walk over `theory` with `workers`, started as `engagement` says, under
/// `limits`, and the original index the enumeration would hand it.
fn walk_with(
    theory: &Theory,
    workers: usize,
    engagement: Engagement,
    limits: Limits,
) -> (ParallelRegions, Arc<IndexedTheory>) {
    let cancellation = Cancellation::with_deadline(Instant::now() + 30 * WAIT).unwrap();
    let mut budget = Budget {
        quota: crate::budget::LocalQuota,
        limits: limits.search,
        cancellation: &cancellation,
        statistics: SearchStatistics::default(),
    };
    let search = ParallelRegions::new(
        crate::ferraris::regions::open(
            theory,
            limits.max_reduct_bytes,
            limits.learning,
            &mut budget,
        )
        .unwrap(),
        NonZeroUsize::new(workers).unwrap(),
        engagement,
        limits,
        cancellation.clone(),
        &mut budget,
    )
    .unwrap();
    (search, super::original(theory))
}

fn walk(theory: &Theory, engagement: Engagement) -> (ParallelRegions, Arc<IndexedTheory>) {
    walk_with(theory, 2, engagement, Limits::default())
}

/// Keep leaves for tests of membership receipts and handoff failures. Removing
/// this optional inventory is safe only before any candidate knowledge exists.
fn omit_producers_for_membership_test(search: &mut ParallelRegions) {
    assert!(matches!(search.record, WalkRecord::NotBegun));
    Arc::get_mut(&mut search.shared)
        .expect("the unbegun walk exclusively owns its shared state")
        .parts
        .omit_producers_for_membership_test();
    search.statistics.producers = false;
}

/// The caller's budget, as the enumeration holds it.
fn caller<'c>(search: &ParallelRegions, cancellation: &'c Cancellation) -> Budget<'c> {
    Budget {
        quota: crate::budget::LocalQuota,
        limits: search.shared.limits.search,
        cancellation,
        statistics: search.search_statistics(),
    }
}

fn atoms(model: &Interpretation) -> Vec<usize> {
    model.atoms().collect()
}

/// Pull every remaining model with the walk's own threshold test.
fn drain(
    search: &mut ParallelRegions,
    index: &Arc<IndexedTheory>,
    certificate: Option<&Arc<Certification>>,
    budget: &mut Budget<'_>,
) -> Vec<Vec<usize>> {
    let mut models = Vec::new();
    while let Some(model) = search.propose(index, certificate, false, budget).unwrap() {
        models.push(atoms(&model));
    }
    models
}

fn outstanding(search: &ParallelRegions) -> usize {
    search.shared.frontier.termination.unresolved()
}

fn walking(search: &ParallelRegions) -> Duration {
    match search.record {
        WalkRecord::Unengaged { walking, .. } | WalkRecord::Engaged { walking, .. } => walking,
        WalkRecord::NotBegun => Duration::ZERO,
    }
}

/// The coordinator's work in the walk's record.
fn recorded_work(search: &ParallelRegions) -> u64 {
    match search.record {
        WalkRecord::Unengaged { work, .. } | WalkRecord::Engaged { work, .. } => work,
        WalkRecord::NotBegun => 0,
    }
}

/// The work the walk's ledger has settled beyond `base`, the caller's work
/// when the walk began.
fn settled_since(search: &ParallelRegions, base: u64) -> u64 {
    let mut spent = SearchStatistics::default();
    search.shared.budget.snapshot(&mut spent);
    spent.work - base
}

fn frontier_released(search: &ParallelRegions) -> bool {
    search.shared.frontier.queues.iter().all(|queue| {
        let queue = queue.lock().unwrap();
        queue.is_empty() && queue.capacity() == 0
    })
}

/// What a walk returned and the receipts that do not depend on the schedule.
#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    family: BTreeSet<Vec<usize>>,
    regions: usize,
    refuted: usize,
    leaves: usize,
    work: u64,
    candidates: u64,
    countermodel_queries: u64,
    countermodels: u64,
    reduct: crate::ReductStatistics,
    certificate_checks: Option<(u64, u64, u64)>,
}

fn outcome(search: &ParallelRegions, models: &[Vec<usize>]) -> Outcome {
    let family: BTreeSet<Vec<usize>> = models.iter().cloned().collect();
    assert_eq!(family.len(), models.len(), "each model once");
    let counts = search.statistics().counts;
    let merged = search.merged();
    Outcome {
        family,
        regions: counts.regions,
        refuted: counts.refuted,
        leaves: counts.leaves,
        work: counts.work,
        candidates: merged.candidates,
        countermodel_queries: merged.countermodel_queries,
        countermodels: merged.countermodels,
        reduct: merged.reduct,
        certificate_checks: merged
            .certified
            .map(|checked| (checked.checks, checked.stable, checked.refuted)),
    }
}

/// The reference: the walk that never engages, which steps the scalar walk's
/// order on the calling thread.
fn unengaged(
    (mut search, index): (ParallelRegions, Arc<IndexedTheory>),
    certificate: Option<&Arc<Certification>>,
    refuted: bool,
) -> Outcome {
    if refuted {
        omit_producers_for_membership_test(&mut search);
    }
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(&search, &cancellation);
    let models = drain(&mut search, &index, certificate, &mut budget);
    assert!(search.exhausted);
    assert!(matches!(search.record, WalkRecord::Unengaged { .. }));
    outcome(&search, &models)
}

/// A filter that passes every region, counting its live checkers.
#[derive(Debug)]
struct Pass {
    theory: Theory,
    live: Arc<AtomicUsize>,
}

struct PassWorker(Arc<AtomicUsize>);

impl crate::constraint_refutation::tests::injection::Source for Pass {
    fn worker(
        &self,
        theory: &Theory,
        cancellation: &Cancellation,
    ) -> Result<Box<dyn crate::constraint_refutation::tests::injection::Worker + '_>, Incomplete>
    {
        cancellation.poll()?;
        if !theory.same_instance(&self.theory) {
            return Err(Incomplete::WrongTheory);
        }
        self.live.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(PassWorker(Arc::clone(&self.live))))
    }
}

impl crate::constraint_refutation::tests::injection::Worker for PassWorker {
    fn check(
        &mut self,
        _: &Theory,
        _: &PartialInterpretation,
        cancellation: &Cancellation,
    ) -> Result<crate::RegionFeasibility, Incomplete> {
        cancellation.poll()?;
        Ok(crate::RegionFeasibility::NotRefuted)
    }
}

impl Drop for PassWorker {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// A filter whose checker panics on drop, or whose check panics once it has
/// checked `panic_at` regions (never while `panic_at` is zero).
#[derive(Debug)]
struct Faulty {
    theory: Theory,
    panic_on_drop: bool,
    panic_at: Arc<AtomicUsize>,
}

struct FaultyWorker {
    panic_on_drop: bool,
    panic_at: Arc<AtomicUsize>,
    checked: usize,
}

impl crate::constraint_refutation::tests::injection::Source for Faulty {
    fn worker(
        &self,
        theory: &Theory,
        cancellation: &Cancellation,
    ) -> Result<Box<dyn crate::constraint_refutation::tests::injection::Worker + '_>, Incomplete>
    {
        cancellation.poll()?;
        if !theory.same_instance(&self.theory) {
            return Err(Incomplete::WrongTheory);
        }
        Ok(Box::new(FaultyWorker {
            panic_on_drop: self.panic_on_drop,
            panic_at: Arc::clone(&self.panic_at),
            checked: 0,
        }))
    }
}

impl crate::constraint_refutation::tests::injection::Worker for FaultyWorker {
    fn check(
        &mut self,
        _: &Theory,
        _: &PartialInterpretation,
        cancellation: &Cancellation,
    ) -> Result<crate::RegionFeasibility, Incomplete> {
        cancellation.poll()?;
        self.checked += 1;
        assert_ne!(
            self.panic_at.load(Ordering::SeqCst),
            self.checked,
            "injected panic in a region check"
        );
        Ok(crate::RegionFeasibility::NotRefuted)
    }
}

impl Drop for FaultyWorker {
    fn drop(&mut self) {
        assert!(
            !self.panic_on_drop,
            "injected panic in a checker's teardown"
        );
    }
}

/// Begin a walk, pull `skip` models with a threshold test that never answers,
/// then pull with a threshold test that answers once the pull has stepped (and,
/// when `refuted` asks for it, decided a leaf without a model, which the
/// reduct refuted) and deque 0 holds more than one region, until the walk
/// engages; then pull to exhaustion. The test is asked on entry to each
/// coordinator iteration and after each step that returned no model, so the
/// engaging pull holds that step's lease and unmerged receipts when it
/// engages.
fn handoff(
    (mut search, index): (ParallelRegions, Arc<IndexedTheory>),
    certificate: Option<&Arc<Certification>>,
    filter: Option<&Arc<dyn crate::constraint_refutation::tests::injection::Source>>,
    refuted: bool,
    skip: usize,
) -> (ParallelRegions, Vec<Vec<usize>>) {
    CANDIDATE_WORKERS.set(0);
    ARITHMETIC_WORKERS.set(0);
    if refuted {
        // These handoffs require a rejected membership leaf in the engaging
        // pull, so optional original-producer pruning must not remove it.
        omit_producers_for_membership_test(&mut search);
    }
    if let Some(filter) = filter {
        search
            .set_refuter(crate::constraint_refutation::ConstraintRefuter::new(
                crate::constraint_refutation::Source::Fixture(Arc::clone(filter)),
            ))
            .unwrap();
    }
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(&search, &cancellation);
    let mut models = Vec::new();
    search.begin(certificate, false, &mut budget).unwrap();
    for _ in 0..skip {
        let model = search
            .propose_with(&index, certificate, false, &mut budget, &mut |_, _| false)
            .unwrap()
            .expect("a model before the engaging pull");
        models.push(atoms(&model));
    }
    let shared = Arc::clone(&search.shared);
    let frontier = Cell::new(None);
    let walked = loop {
        let walked = walking(&search);
        let mut entry = None;
        let model = search
            .propose_with(&index, certificate, false, &mut budget, &mut |_, _| {
                stepped_past(&shared, &mut entry, refuted, &frontier)
            })
            .unwrap();
        if matches!(search.record, WalkRecord::Engaged { .. }) {
            models.extend(model.as_ref().map(atoms));
            break walked;
        }
        models.push(atoms(&model.expect("the walk engages before it ends")));
    };
    drop(shared);
    assert!(
        matches!(search.record, WalkRecord::Engaged { launched: 2, .. }),
        "{:?}",
        search.record
    );
    assert!(
        frontier
            .get()
            .expect("the threshold test answered during the pull")
            > 1,
        "deque 0 held more than one region at engagement"
    );
    assert!(
        walking(&search) > walked,
        "the engaging pull's steps entered the record"
    );
    models.extend(drain(&mut search, &index, certificate, &mut budget));
    assert!(search.exhausted);
    assert_eq!(outstanding(&search), 0);
    // The workers have joined: the caller's counters are the shared
    // allowance's spent totals, the engaging pull's coordinator part included.
    let mut spent = SearchStatistics::default();
    search.shared.budget.record(&mut spent);
    assert_eq!(
        (budget.statistics.work, budget.statistics.decisions),
        (spent.work, spent.decisions)
    );
    (search, models)
}

/// `handoff`'s threshold test: true once the walk has visited a region (and,
/// when `refuted`, a leaf) since the test's first ask, whose counts `entry`
/// keeps, while deque 0 holds more than one region, whose count `frontier`
/// then keeps.
fn stepped_past(
    shared: &Shared,
    entry: &mut Option<(u64, u64)>,
    refuted: bool,
    frontier: &Cell<Option<usize>>,
) -> bool {
    let now = (
        Live::read(&shared.live.regions),
        Live::read(&shared.live.leaves),
    );
    let (regions, leaves) = *entry.get_or_insert(now);
    let passed =
        now.0 > regions && (!refuted || now.1 > leaves) && shared.frontier.queue(0).len() > 1;
    if passed {
        frontier.set(Some(shared.frontier.queue(0).len()));
    }
    passed
}

#[test]
fn the_threshold_can_be_reached_between_two_steps_of_a_pull() {
    // The engaging pull steps through a leaf the reduct refutes before its
    // threshold test answers, so it holds unmerged membership receipts and a
    // live lease when it engages.
    let theory = loop_beside_choices(3);
    let scratch_initialization = cold_arithmetic_scratch_work(&theory);
    let expected = unengaged(
        with_region_checks(walk(&theory, Engagement::Never)),
        None,
        true,
    );
    assert!(expected.countermodels > 0, "the reduct refutes leaves");
    let cold = expected.reduct.frozen_positive_preparation_work;
    assert!(
        cold > 0,
        "the scalar workspace prepares its incidence graph"
    );
    for skip in 0..4 {
        let (search, models) = handoff(
            with_region_checks(walk(&theory, LATE)),
            None,
            None,
            true,
            skip,
        );
        let mut actual = outcome(&search, &models);
        let preparation = actual.reduct.frozen_positive_preparation_work;
        // The coordinator checked a leaf before handoff. One or both launched
        // workers then check leaves, each preparing the same graph once.
        assert!(
            [2 * cold, 3 * cold].contains(&preparation),
            "coordinator plus one or two worker preparations: {preparation}"
        );
        let extra = preparation - cold;
        actual.reduct.frozen_positive_work = actual
            .reduct
            .frozen_positive_work
            .checked_sub(extra)
            .expect("cold preparation is included in frozen-positive work");
        actual.reduct.frozen_positive_preparation_work = cold;
        retain_single_workspace_work(&mut actual, &expected, scratch_initialization);
        assert_eq!(actual, expected, "after {skip} models");
    }
}

#[test]
fn a_handoff_keeps_the_certificate_checks_of_the_engaging_pull() {
    // The same with a certificate deciding the leaves: the engaging pull
    // holds the unmerged checks of leaves the certificate refuted.
    let theory = positive_loops(3);
    let scratch_initialization = cold_arithmetic_scratch_work(&theory);
    let certificate = positive(&theory);
    let expected = unengaged(
        with_region_checks(walk(&theory, Engagement::Never)),
        Some(&certificate),
        true,
    );
    assert_eq!(expected.certificate_checks, Some((8, 1, 7)));
    assert_eq!(expected.countermodel_queries, 0, "the certificate decides");
    let (search, models) = handoff(
        with_region_checks(walk(&theory, LATE)),
        Some(&certificate),
        None,
        true,
        0,
    );
    let mut actual = outcome(&search, &models);
    retain_single_workspace_work(&mut actual, &expected, scratch_initialization);
    assert_eq!(actual, expected);
}

#[test]
fn a_handoff_counts_the_coordinators_tight_checks_once() {
    // Narrowing's support cut decides every leaf of a tight theory before
    // its certificate does, so each tight check is a model its pull returns:
    // the coordinator's pulls merge theirs before the handoff, and the
    // workers theirs after it.
    let theory = tautologies(4);
    let certificate = tight(&theory);
    let expected = unengaged(walk(&theory, Engagement::Never), Some(&certificate), false);
    assert_eq!(expected.certificate_checks, Some((16, 16, 0)));
    for skip in 0..4 {
        let (search, models) = handoff(walk(&theory, LATE), Some(&certificate), None, false, skip);
        assert_eq!(outcome(&search, &models), expected, "after {skip} models");
    }
}

#[test]
fn a_filtered_handoff_prepares_at_most_one_checker_more_than_its_workers() {
    let theory = loop_beside_choices(3);
    let live = Arc::new(AtomicUsize::new(0));
    let filter: Arc<dyn crate::constraint_refutation::tests::injection::Source> = Arc::new(Pass {
        theory: theory.clone(),
        live: Arc::clone(&live),
    });
    let expected = unengaged(walk(&theory, Engagement::Never), None, true);
    let (search, models) = handoff(walk(&theory, LATE), None, Some(&filter), true, 1);
    let preparations = search.refuter().unwrap().statistics().preparations;
    assert!((1..=3).contains(&preparations), "{preparations}");
    assert_eq!(live.load(Ordering::SeqCst), 0);
    assert_eq!(
        models.iter().cloned().collect::<BTreeSet<_>>(),
        expected.family
    );
}

#[test]
fn a_walk_that_ended_on_the_calling_thread_never_engages() {
    // The last region in the walk's order is a model, so the pull returning it
    // leaves no region outstanding.
    let theory = tautologies(3);
    let (mut search, index) = walk(&theory, LATE);
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(&search, &cancellation);
    for _ in 0..8 {
        assert!(
            search
                .propose_with(&index, None, false, &mut budget, &mut |_, _| false)
                .unwrap()
                .is_some()
        );
    }
    assert_eq!(outstanding(&search), 0);
    let record = search.statistics().workers.unwrap().engagement;
    assert!(
        search
            .propose_with(&index, None, false, &mut budget, &mut |_, _| true)
            .unwrap()
            .is_none()
    );
    assert!(search.exhausted);
    assert_eq!(search.statistics().workers.unwrap().engagement, record);
    assert!(matches!(record, RegionWalkEngagement::Unengaged { .. }));
    assert!(search.handles.is_empty());
    assert!(search.coordinator.is_none());
}

/// A walk under `engagement` whose shared work ceiling stops it a few
/// regions after its construction.
fn ceiling(engagement: Engagement) -> (ParallelRegions, Arc<IndexedTheory>) {
    let theory = tautologies(6);
    let construction = walk(&theory, engagement).0.search_statistics().work;
    let limits = Limits {
        search: crate::SearchLimits {
            max_work: construction + 60,
            ..Default::default()
        },
        ..Limits::default()
    };
    walk_with(&theory, 2, engagement, limits)
}

#[test]
fn a_recorded_stop_is_returned_on_every_later_pull() {
    let (mut search, index) = ceiling(LATE);
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(&search, &cancellation);
    let stop = loop {
        match search.propose_with(&index, None, false, &mut budget, &mut |_, _| false) {
            Ok(Some(_)) => {}
            Ok(None) => panic!("the ceiling must stop the walk"),
            Err(error) => break error,
        }
    };
    assert_eq!(stop, Incomplete::WorkLimit);
    let counts = search.statistics().counts;
    for _ in 0..2 {
        assert_eq!(
            search
                .propose_with(&index, None, false, &mut budget, &mut |_, _| true)
                .err(),
            Some(stop)
        );
    }
    assert_eq!(search.statistics().counts, counts, "no step");
    assert!(search.handles.is_empty(), "no thread");
    assert!(matches!(search.record, WalkRecord::Unengaged { .. }));
    assert!(!search.exhausted);
}

#[test]
fn a_closed_unbegun_walk_refuses_pulls_without_beginning() {
    for engagement in [Engagement::Immediate, Engagement::Never] {
        let (mut search, index) = walk(&tautologies(3), engagement);
        search.stop().unwrap();
        assert_unbegun_refusal(&mut search, &index, Incomplete::ClosedEnumerator);
    }
}

#[test]
fn an_unbegun_walk_preserves_its_recorded_stop() {
    for engagement in [Engagement::Immediate, Engagement::Never] {
        let (mut search, index) = walk(&tautologies(3), engagement);
        search.shared.stop(Incomplete::WorkLimit);
        assert_eq!(search.stop(), Err(Incomplete::WorkLimit));
        assert_unbegun_refusal(&mut search, &index, Incomplete::WorkLimit);
    }
}

/// A refused pull must leave a closed, unbegun walk's record and resources
/// unchanged, including when pulled again.
fn assert_unbegun_refusal(
    search: &mut ParallelRegions,
    index: &Arc<IndexedTheory>,
    expected: Incomplete,
) {
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(search, &cancellation);
    let statistics = search.statistics();
    let charged = budget.statistics;
    assert_eq!(
        statistics.workers.unwrap().engagement,
        RegionWalkEngagement::NotBegun
    );
    for _ in 0..2 {
        assert_eq!(
            search.propose(index, None, false, &mut budget).err(),
            Some(expected)
        );
        assert_eq!(search.statistics(), statistics);
        assert_eq!(budget.statistics, charged);
        assert!(search.coordinator.is_none());
        assert!(search.handles.is_empty());
        assert!(search.sender.is_none() && search.receiver.is_none());
        assert!(frontier_released(search));
        assert!(!search.exhausted);
    }
}

#[test]
fn a_closed_walk_returns_its_recorded_stop_in_both_states() {
    for engagement in [LATE, Engagement::Immediate] {
        let (mut search, index) = ceiling(engagement);
        let cancellation = search.shared.cancellation.clone();
        let mut budget = caller(&search, &cancellation);
        let stop = loop {
            match search.propose(&index, None, false, &mut budget) {
                Ok(Some(_)) => {}
                Ok(None) => panic!("the ceiling must stop the walk"),
                Err(error) => break error,
            }
        };
        assert_eq!(search.stop(), Err(stop));
        assert_eq!(
            search.propose(&index, None, false, &mut budget).err(),
            Some(stop),
            "{engagement:?}"
        );
        assert_state(&search, engagement);
    }
}

/// The state a walk under `engagement` is in once it has begun: the
/// coordinator's under a threshold no test reaches, else engaged.
fn assert_state(search: &ParallelRegions, engagement: Engagement) {
    if engagement == Engagement::Immediate {
        assert!(
            matches!(search.record, WalkRecord::Engaged { launched: 2, .. }),
            "{:?}",
            search.record
        );
    } else {
        assert!(
            matches!(search.record, WalkRecord::Unengaged { .. }),
            "{:?}",
            search.record
        );
    }
}

#[test]
fn a_walk_closed_without_a_stop_answers_the_closed_enumerator_in_both_states() {
    for engagement in [LATE, Engagement::Immediate] {
        let (mut search, index) = walk(&tautologies(3), engagement);
        let cancellation = search.shared.cancellation.clone();
        let mut budget = caller(&search, &cancellation);
        search
            .propose_with(&index, None, false, &mut budget, &mut |_, _| false)
            .unwrap()
            .unwrap();
        search.stop().unwrap();
        let record = search.statistics().workers.unwrap();
        let counts = search.statistics().counts;
        assert_eq!(
            search
                .propose_with(&index, None, false, &mut budget, &mut |_, _| true)
                .err(),
            Some(Incomplete::ClosedEnumerator),
            "{engagement:?}"
        );
        assert_eq!(search.statistics().workers.unwrap(), record);
        assert_eq!(search.statistics().counts, counts, "no step");
        assert!(search.handles.is_empty());
        assert_state(&search, engagement);
    }
}

/// A spawn that starts a real worker for every slot below `refused`, and
/// refuses that slot.
fn refusing_at(
    refused: usize,
    index: &Arc<IndexedTheory>,
) -> impl FnMut(
    Arc<Shared>,
    usize,
    SyncSender<Interpretation>,
) -> std::io::Result<JoinHandle<Option<WorkerReport>>>
+ use<> {
    let index = Arc::clone(index);
    move |shared, slot, sender| {
        if slot == refused {
            return Err(std::io::Error::other("injected thread creation refusal"));
        }
        let original = Arc::clone(&index);
        std::thread::Builder::new()
            .spawn(move || contain_worker(&shared, || worker(&shared, &original, slot, &sender)))
    }
}

#[test]
fn a_refused_spawn_after_the_coordinator_phase_joins_the_launched_subset() {
    let (mut search, index) = walk(&tautologies(4), LATE);
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(&search, &cancellation);
    for _ in 0..2 {
        search
            .propose_with(&index, None, false, &mut budget, &mut |_, _| false)
            .unwrap()
            .unwrap();
    }
    let returned = search.merged().candidates;
    assert_eq!(
        search.engage_with(&mut budget, refusing_at(1, &index)),
        Err(Incomplete::Allocation)
    );
    assert!(search.handles.is_empty());
    assert!(frontier_released(&search));
    assert!(!search.exhausted);
    assert!(
        search.merged().candidates >= returned,
        "the returned models counted"
    );
    assert!(matches!(
        search.record,
        WalkRecord::Engaged { launched: 1, .. }
    ));
    assert_eq!(
        search.propose(&index, None, false, &mut budget).err(),
        Some(Incomplete::Allocation)
    );
}

#[test]
fn a_refused_first_spawn_records_no_launch() {
    let (mut search, index) = walk(&tautologies(4), LATE);
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(&search, &cancellation);
    search
        .propose_with(&index, None, false, &mut budget, &mut |_, _| false)
        .unwrap()
        .unwrap();
    assert_eq!(
        search.engage_with(&mut budget, refusing_at(0, &index)),
        Err(Incomplete::Allocation)
    );
    assert!(search.handles.is_empty());
    assert!(matches!(
        search.record,
        WalkRecord::Engaged { launched: 0, .. }
    ));
}

#[test]
fn a_failed_release_at_engagement_starts_no_thread() {
    let theory = tautologies(3);
    let (mut search, index) = walk(&theory, LATE);
    search
        .set_refuter(crate::constraint_refutation::ConstraintRefuter::new(
            crate::constraint_refutation::Source::Fixture(Arc::new(Faulty {
                theory: theory.clone(),
                panic_on_drop: true,
                panic_at: Arc::new(AtomicUsize::new(0)),
            })),
        ))
        .unwrap();
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(&search, &cancellation);
    search
        .propose_with(&index, None, false, &mut budget, &mut |_, _| false)
        .unwrap()
        .unwrap();
    assert_eq!(
        search
            .propose_with(&index, None, false, &mut budget, &mut |_, _| true)
            .err(),
        Some(Incomplete::WorkerPanicked)
    );
    assert!(search.handles.is_empty());
    assert!(matches!(search.record, WalkRecord::Unengaged { .. }));
    assert!(!search.exhausted);
}

/// A walk over the loop beside three choices whose refuter panics at its
/// check numbered `panic_at` (never while it is zero), its producers
/// omitted.
fn walk_with_a_faulty_refuter(
    panic_at: &Arc<AtomicUsize>,
) -> (ParallelRegions, Arc<IndexedTheory>) {
    let theory = loop_beside_choices(3);
    let (mut search, index) = walk(&theory, LATE);
    omit_producers_for_membership_test(&mut search);
    search
        .set_refuter(crate::constraint_refutation::ConstraintRefuter::new(
            crate::constraint_refutation::Source::Fixture(Arc::new(Faulty {
                theory,
                panic_on_drop: false,
                panic_at: Arc::clone(panic_at),
            })),
        ))
        .unwrap();
    (search, index)
}

/// A threshold test that never answers and, once the walk has decided a
/// nonminimal leaf beyond `countermodels`, arms `panic_at` for the
/// refuter's next check. The number of earlier split checks depends on atom
/// and branch ordering; the boundary under test is the same in either
/// schedule.
fn arming_after_a_leaf<'t>(
    shared: &'t Shared,
    panic_at: &'t AtomicUsize,
    countermodels: u64,
) -> impl FnMut(u64, u64) -> bool + 't {
    move |_, _| {
        if Live::read(&shared.live.countermodels) > countermodels {
            let checks = shared.filter.as_ref().unwrap().statistics().checks;
            panic_at.store(usize::try_from(checks).unwrap() + 1, Ordering::SeqCst);
        }
        false
    }
}

#[test]
fn a_panic_in_a_coordinator_step_merges_nothing_of_its_pull() {
    let panic_at = Arc::new(AtomicUsize::new(0));
    let (mut search, index) = walk_with_a_faulty_refuter(&panic_at);
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(&search, &cancellation);
    search
        .propose_with(&index, None, false, &mut budget, &mut |_, _| false)
        .unwrap()
        .unwrap();
    let merged = search.merged();
    let shared = Arc::clone(&search.shared);
    let leaves = Live::read(&shared.live.leaves);
    let countermodels = Live::read(&shared.live.countermodels);
    let walked = walking(&search);
    assert_eq!(
        search
            .propose_with(
                &index,
                None,
                false,
                &mut budget,
                &mut arming_after_a_leaf(&shared, &panic_at, countermodels)
            )
            .err(),
        Some(Incomplete::WorkerPanicked)
    );
    assert!(Live::read(&shared.live.countermodels) > countermodels);
    // The leaf reached the live counters as it was decided; the pull's
    // report, which holds its reduct receipts, merged nothing.
    assert!(Live::read(&search.shared.live.leaves) > leaves);
    let after = search.merged();
    assert!(after.countermodel_queries > merged.countermodel_queries);
    assert_eq!(after.reduct, merged.reduct);
    assert_eq!(after.certified, merged.certified);
    let mut spent = SearchStatistics::default();
    search.shared.budget.record(&mut spent);
    assert_eq!(budget.statistics.work, spent.work, "the pull was accounted");
    assert!(matches!(search.record, WalkRecord::Unengaged { .. }));
    assert!(walking(&search) > walked);
    assert!(search.shared.frontier.termination.is_closed());
    assert!(!search.exhausted);
    assert!(frontier_released(&search));
    assert!(search.coordinator.is_none());
}

#[test]
fn a_panicked_pull_records_the_work_its_ledger_settled() {
    let panic_at = Arc::new(AtomicUsize::new(0));
    let (mut search, index) = walk_with_a_faulty_refuter(&panic_at);
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(&search, &cancellation);
    let base = budget.statistics.work;
    search
        .propose_with(&index, None, false, &mut budget, &mut |_, _| false)
        .unwrap()
        .unwrap();
    let shared = Arc::clone(&search.shared);
    let countermodels = Live::read(&shared.live.countermodels);
    let mut arming = arming_after_a_leaf(&shared, &panic_at, countermodels);
    assert!(
        search
            .propose_with(&index, None, false, &mut budget, &mut arming)
            .is_err()
    );
    assert_eq!(recorded_work(&search), settled_since(&search, base));
}

#[test]
fn a_failed_merge_at_a_pull_holding_a_model_stops_on_the_next_pull() {
    let theory = tautologies(2);
    let certificate = tight(&theory);
    let (mut search, index) = walk(&theory, Engagement::Never);
    // At the counter's width: the next leaf's certificate check overflows it.
    search.merged.certified = Some(super::super::super::certified::CertifiedStatistics {
        checks: u64::MAX,
        ..Default::default()
    });
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(&search, &cancellation);
    assert!(
        search
            .propose(&index, Some(&certificate), false, &mut budget)
            .unwrap()
            .is_some()
    );
    assert_eq!(
        search
            .propose(&index, Some(&certificate), false, &mut budget)
            .err(),
        Some(Incomplete::CounterOverflow)
    );
    assert!(!search.exhausted);
    assert!(matches!(search.record, WalkRecord::Unengaged { .. }));
}

#[test]
fn cancellation_on_the_calling_thread_returns_after_the_models() {
    let theory = tautologies(3);
    let (mut search, index) = walk(&theory, LATE);
    let cancellation = Cancellation::default();
    let mut budget = caller(&search, &cancellation);
    assert!(
        search
            .propose_with(&index, None, false, &mut budget, &mut |_, _| false)
            .unwrap()
            .is_some()
    );
    cancellation.cancel();
    assert_eq!(
        search
            .propose_with(&index, None, false, &mut budget, &mut |_, _| true)
            .err(),
        Some(Incomplete::Cancelled)
    );
    assert!(search.handles.is_empty());
    assert!(matches!(search.record, WalkRecord::Unengaged { .. }));
}

#[test]
fn configuration_is_refused_once_the_walk_has_begun() {
    let theory = tautologies(3);
    let (mut search, index) = walk(&theory, LATE);
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(&search, &cancellation);
    search
        .propose_with(&index, None, false, &mut budget, &mut |_, _| false)
        .unwrap()
        .unwrap();
    assert_eq!(
        search.set_refuter(crate::constraint_refutation::ConstraintRefuter::new(
            crate::constraint_refutation::Source::Fixture(Arc::new(Pass {
                theory: theory.clone(),
                live: Arc::new(AtomicUsize::new(0)),
            }))
        )),
        Err(Incomplete::LateConstraintRefuter)
    );
    let candidate = Interpretation::new(&theory, []).unwrap();
    assert_eq!(
        search.permits_determined(&candidate, &mut budget, &mut None),
        Err(Incomplete::LateCertificate)
    );
    // A restriction charges the shared allowance the walk draws on, without
    // resynchronizing it.
    let before = search.search_statistics().work;
    let restriction = Theory::new(
        3,
        FormulaParts::new(vec![Node::atom(0)], vec![]).unwrap(),
        vec![0],
        AdmissionLimits::default(),
    )
    .unwrap();
    search.restrict(&restriction, &mut budget).unwrap();
    assert!(search.search_statistics().work > before);
    assert!(matches!(search.record, WalkRecord::Unengaged { .. }));
}

#[test]
fn an_unengaged_walk_keeps_its_record_once_it_ends() {
    let (mut search, index) = walk(&tautologies(3), Engagement::Never);
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(&search, &cancellation);
    drain(&mut search, &index, None, &mut budget);
    let statistics = search.statistics().workers.unwrap();
    let RegionWalkEngagement::Unengaged {
        elapsed, walking, ..
    } = statistics.engagement
    else {
        panic!("{statistics:?}");
    };
    assert!(walking <= elapsed);
    assert!(
        search
            .propose(&index, None, false, &mut budget)
            .unwrap()
            .is_none()
    );
    assert_eq!(search.statistics().workers.unwrap(), statistics);
    search.stop().unwrap();
    assert_eq!(search.statistics().workers.unwrap(), statistics);
}

#[test]
fn an_engaged_walk_launches_every_configured_worker() {
    let (mut search, index) =
        walk_with(&tautologies(3), 3, Engagement::Immediate, Limits::default());
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(&search, &cancellation);
    assert_eq!(drain(&mut search, &index, None, &mut budget).len(), 8);
    let statistics = search.statistics().workers.unwrap();
    assert_eq!(statistics.configured, 3);
    assert!(matches!(
        statistics.engagement,
        RegionWalkEngagement::Engaged { launched: 3, .. }
    ));
    assert_eq!(statistics.engagement_work, Some(0));
}

#[test]
fn a_walk_that_never_engages_reports_no_threshold() {
    let (search, _) = walk(&tautologies(1), Engagement::Never);
    let statistics = search.statistics().workers.unwrap();
    assert_eq!(statistics.engagement_work, None);
    assert_eq!(statistics.engagement, RegionWalkEngagement::NotBegun);
}

#[test]
fn the_default_threshold_is_the_engagement_work_per_configured_worker() {
    let (search, _) = walk_with(&tautologies(1), 4, Engagement::default(), Limits::default());
    let statistics = search.statistics().workers.unwrap();
    assert_eq!(
        statistics.engagement_work,
        Some(ENGAGEMENT_WORK_PER_WORKER * 4)
    );
    assert_eq!(statistics.engagement, RegionWalkEngagement::NotBegun);
}

#[test]
fn engagement_states_keep_their_machine_identifiers() {
    for (state, expected) in [
        (RegionWalkEngagement::NotBegun, "not_begun"),
        (
            RegionWalkEngagement::Unengaged {
                elapsed: Duration::ZERO,
                walking: Duration::ZERO,
                work: 0,
            },
            "unengaged",
        ),
        (
            RegionWalkEngagement::Engaged {
                after: Duration::ZERO,
                walking: Duration::ZERO,
                work: 0,
                launched: 2,
                spawn: Duration::ZERO,
            },
            "engaged",
        ),
    ] {
        assert_eq!(state.label(), expected);
    }
}

#[test]
fn stable_models_with_a_coordinator_state_stay_send() {
    fn send<T: Send>() {}
    send::<crate::StableModels>();
    send::<ParallelRegions>();
}

#[test]
fn frozen_positive_receipts_survive_every_worker_route() {
    let theory = positive_loops(2);
    for (workers, engagement) in [
        (1, Engagement::Immediate),
        (2, Engagement::Immediate),
        (2, Engagement::Never),
    ] {
        let mut models = crate::StableModels::with_region_workers_engaging(
            &theory,
            NonZeroUsize::new(workers).unwrap(),
            engagement,
            Limits::default(),
            Cancellation::default(),
        )
        .unwrap();
        // Exercise both the scalar combined receipt and worker receipt merges
        // with all four classical leaves reaching membership checking.
        match &mut models.proposer {
            crate::ferraris::Proposer::Regions(search) => {
                search.omit_producers_for_membership_test();
            }
            crate::ferraris::Proposer::Parallel(search) => {
                omit_producers_for_membership_test(search);
            }
            crate::ferraris::Proposer::Proposals(_) | crate::ferraris::Proposer::Refuted(_) => {
                panic!("expected an active scalar or parallel region proposer")
            }
        }
        assert_eq!(models.next().unwrap().unwrap().atoms().count(), 0);
        assert!(models.next().is_none());
        assert!(models.exhausted());
        let statistics = models.statistics();
        assert_eq!(statistics.countermodels, 3);
        assert_eq!(statistics.reduct.frozen_positive_attempts, 4);
        assert_eq!(statistics.reduct.frozen_positive_completed, 4);
        assert!(statistics.reduct.frozen_positive_preparation_work > 0);
        assert!(
            statistics.reduct.frozen_positive_work
                > statistics.reduct.frozen_positive_preparation_work
        );
        assert_eq!(statistics.reduct.regions.regions, 0);
        if workers > 1 {
            let actual = statistics.regions.unwrap().workers.unwrap().engagement;
            if engagement == Engagement::Immediate {
                assert!(matches!(actual, RegionWalkEngagement::Engaged { .. }));
            } else {
                assert!(matches!(actual, RegionWalkEngagement::Unengaged { .. }));
            }
        }
        assert_eq!(models.statistics().reduct, statistics.reduct);
    }
}

/// A walk over `theory` on two workers, as [`walk_with`] makes it, that
/// delivers what it learns to a store of its own.
fn learning_walk(
    theory: &Theory,
    engagement: Engagement,
    limits: Limits,
) -> (ParallelRegions, Arc<IndexedTheory>) {
    let (mut search, index) = walk_with(theory, 2, engagement, limits);
    search
        .set_learned_store(Arc::new(crate::LearnedStore::new()))
        .unwrap();
    (search, index)
}

/// Pull a walk over `theory` that never engages and learns, under `limits`,
/// to its end: how it ended (exhausted, or stopped), its record's
/// coordinator work, and the work its ledger settled since it began.
fn pulled_to_its_end(theory: &Theory, limits: Limits) -> (Result<(), Incomplete>, u64, u64) {
    let (mut search, index) = learning_walk(theory, Engagement::Never, limits);
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(&search, &cancellation);
    let base = budget.statistics.work;
    let ended = loop {
        match search.propose(&index, None, false, &mut budget) {
            Ok(Some(_)) => {}
            Ok(None) => break Ok(()),
            Err(error) => break Err(error),
        }
    };
    (ended, recorded_work(&search), settled_since(&search, base))
}

#[test]
fn an_exhausted_walk_records_its_coordinators_delivery() {
    // The coordinator captures the loop's absence and delivers it to the
    // store when the walk ends on the calling thread, a charge outside its
    // steps.
    let (ended, recorded, settled) =
        pulled_to_its_end(&loop_of_three_beside_choices(3), Limits::default());
    assert_eq!(ended, Ok(()));
    assert_eq!(recorded, settled);
}

#[test]
fn a_walk_stopped_at_its_work_limit_records_what_its_ledger_settled() {
    // Every limit below the walk's whole work stops it, in a step or in the
    // coordinator's delivery at the end; a refused charge leaves the permits
    // it had already taken in the ledger.
    let theory = loop_of_three_beside_choices(1);
    let opened = learning_walk(&theory, Engagement::Never, Limits::default())
        .0
        .search_statistics()
        .work;
    let (_, _, whole) = pulled_to_its_end(&theory, Limits::default());
    for allowance in 0..whole {
        let mut limits = Limits::default();
        limits.search.max_work = opened + allowance;
        let (ended, recorded, settled) = pulled_to_its_end(&theory, limits);
        assert_eq!(ended, Err(Incomplete::WorkLimit), "allowance {allowance}");
        assert_eq!(recorded, settled, "allowance {allowance}");
    }
}

#[test]
fn an_engaged_walk_records_its_coordinators_delivery() {
    let (mut search, index) =
        learning_walk(&loop_of_three_beside_choices(3), LATE, Limits::default());
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(&search, &cancellation);
    let base = budget.statistics.work;
    search
        .propose_with(&index, None, false, &mut budget, &mut |_, _| false)
        .unwrap()
        .unwrap();
    // Workers that walk nothing, so the ledger holds only the coordinator's
    // work, its delivery at the handover included.
    search
        .engage_with(&mut budget, |_, _, _| {
            std::thread::Builder::new().spawn(|| None)
        })
        .unwrap();
    assert_eq!(recorded_work(&search), settled_since(&search, base));
}

#[test]
fn the_coordinator_delivers_its_rows_when_it_engages() {
    // The root's pass captures the loop's absence on the calling thread. The
    // workers inherit the loop cut, so they never capture it themselves: the
    // store can hold it only from the coordinator's handover.
    let theory = loop_of_three_beside_choices(3);
    let (mut search, index) = walk(&theory, LATE);
    let store = Arc::new(crate::LearnedStore::new());
    search.set_learned_store(Arc::clone(&store)).unwrap();
    let cancellation = search.shared.cancellation.clone();
    let mut budget = caller(&search, &cancellation);
    let mut answers = 0;
    while search
        .propose_with(&index, None, false, &mut budget, &mut |_, _| answers > 0)
        .unwrap()
        .is_some()
    {
        answers += 1;
        if answers == 1 {
            assert!(store.lock().is_empty());
        }
    }
    assert_eq!(answers, 8);
    assert!(matches!(
        search.statistics().workers.unwrap().engagement,
        RegionWalkEngagement::Engaged { .. }
    ));
    assert_eq!(store.lock().len(), 1);
    assert_eq!(search.statistics().counts.support_explanations.certified, 1);
}
