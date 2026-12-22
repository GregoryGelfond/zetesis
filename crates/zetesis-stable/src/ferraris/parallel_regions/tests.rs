//! Fault injection at the production worker accounting and failure boundaries.
use super::*;
use zetesis_algebra::partial_interpretation::Narrowing;

/// Test-only observation of actual joined candidate workers.
pub(super) fn record_candidate_worker(report: &WorkerReport) {
    engagement_tests::record_candidate_worker(report);
}

/// Install the eligible outer inspections for tests of their work and ownership.
fn with_region_checks(
    (mut search, index): (ParallelRegions, Arc<IndexedTheory>),
) -> (ParallelRegions, Arc<IndexedTheory>) {
    search.enable_region_checks();
    (search, index)
}

impl ParallelRegions {
    pub(in crate::ferraris) fn enable_region_checks(&mut self) {
        assert!(matches!(self.record, WalkRecord::NotBegun));
        Arc::get_mut(&mut self.shared)
            .expect("the unbegun walk exclusively owns its shared state")
            .parts
            .enable_region_checks(&self.statistics);
    }
}

/// The original index the enumeration would build and hand the workers.
fn original(theory: &Theory) -> Arc<IndexedTheory> {
    let mut owner = super::super::OriginalIndex::new(theory, u64::MAX);
    Arc::clone(
        owner
            .ensure(&crate::Cancellation::default(), |_| Ok(()))
            .unwrap(),
    )
}

#[test]
fn shared_narrowing_never_executes_an_unleased_read() {
    let cancellation =
        Cancellation::with_deadline(std::time::Instant::now() + Duration::from_secs(2)).unwrap();
    let theory = Theory::new(
        1,
        zetesis_ferraris::FormulaParts::new(
            vec![
                zetesis_ferraris::Node::falsum(),
                zetesis_ferraris::Node::atom(0),
                zetesis_ferraris::Node::implies(1, 0),
                zetesis_ferraris::Node::or_pair([1, 2]),
            ],
            vec![],
        )
        .unwrap(),
        vec![3],
        zetesis_ferraris::AdmissionLimits::default(),
    )
    .unwrap();
    let shared = SharedBudget::new(
        crate::SearchLimits {
            max_work: 1,
            ..Default::default()
        },
        SearchStatistics::default(),
    );
    let mut budget = Budget {
        quota: shared.lease(&cancellation),
        // Worker-local work is only a delta; the shared owner has the
        // authoritative one-permit remainder of the whole search.
        limits: crate::SearchLimits::default(),
        cancellation: &cancellation,
        statistics: SearchStatistics::default(),
    };
    let narrower = Narrower::new(&theory);
    let mut entry = Entry::new(
        PartialInterpretation::all_open(theory.atom_count()),
        CandidateKnowledge::default(),
    );
    let mut counts = RegionCounts::default();
    let result = super::super::regions::narrow(
        super::super::regions::CandidateReading {
            original: zetesis_ferraris::OriginalSubject::new(&theory, None),
            narrower: &narrower,
            arithmetic: None,
            bound_learning: None,
        },
        &Conditions::<(Theory, Narrower)>::default(),
        &mut entry,
        &mut zetesis_ferraris::NarrowingScratch::default(),
        &mut budget,
        &mut counts,
        None,
    );
    assert!(matches!(result, Err(Incomplete::WorkLimit)));
    assert_eq!(
        counts.work, 1,
        "the primitive must stop before a second read"
    );
    assert_eq!(budget.statistics.work, 1);
    drop(budget);
    let mut spent = SearchStatistics::default();
    shared.record(&mut spent);
    assert_eq!(spent.work, 1);
}

#[test]
fn a_panicked_worker_keeps_coverage_incomplete() {
    let cancellation =
        Cancellation::with_deadline(std::time::Instant::now() + Duration::from_secs(2)).unwrap();
    let theory = Theory::new(
        0,
        zetesis_ferraris::FormulaParts::new(vec![], vec![]).unwrap(),
        vec![],
        zetesis_ferraris::AdmissionLimits::default(),
    )
    .unwrap();
    let limits = Limits::default();
    let mut budget = Budget {
        quota: crate::budget::LocalQuota,
        limits: limits.search,
        cancellation: &cancellation,
        statistics: SearchStatistics::default(),
    };
    let mut search = ParallelRegions::new(
        crate::ferraris::regions::open(
            &theory,
            limits.max_reduct_bytes,
            limits.learning,
            &mut budget,
        )
        .unwrap(),
        NonZeroUsize::new(2).unwrap(),
        Engagement::Immediate,
        limits,
        cancellation.clone(),
        &mut budget,
    )
    .unwrap();
    let setup = budget.statistics.work;
    // Another worker waits for stealable work that never comes (the root is
    // held here, outside the queues). The panic closes the run, and the
    // waiter exits rather than hanging.
    search.record = engaged(2);
    let _root = search.shared.frontier.take_local(0).unwrap();
    let idle_shared = Arc::clone(&search.shared);
    let index = original(&theory);
    // The waiter owns the only remaining sender, so the channel disconnects
    // when it exits, letting the coordinator join and report the panic.
    let sender = search.sender.take().unwrap();
    search.handles.push(std::thread::spawn(move || {
        contain_worker(&idle_shared, || worker(&idle_shared, &index, 0, &sender))
    }));
    let failed_shared = Arc::clone(&search.shared);
    search.handles.push(std::thread::spawn(move || {
        contain_worker(&failed_shared, || {
            let mut lease = failed_shared.budget.lease(&failed_shared.cancellation);
            let _reservation = lease.reserve(4).unwrap();
            panic!("injected failure while a worker owns a kernel allowance");
        })
    }));
    assert!(matches!(
        search.propose(&original(&theory), None, false, &mut budget),
        Err(Incomplete::WorkerPanicked),
    ));
    assert!(!search.exhausted);
    assert_eq!(budget.statistics.work, setup + 4);
}

/// A walk that has engaged its workers, as the in-crate tests build one by
/// hand: an engaged walk never begins again.
fn engaged(launched: usize) -> WalkRecord {
    WalkRecord::Engaged {
        after: Duration::ZERO,
        walking: Duration::ZERO,
        work: 0,
        launched,
        spawn: Duration::ZERO,
    }
}

#[test]
fn a_refused_certificate_refunds_its_reserved_work() {
    // Under `Engagement::Never` the failing pull is the coordinator's,
    // whose receipts are merged when its pull ends.
    for engagement in [Engagement::Immediate, Engagement::Never] {
        refused_certificate_refunds_its_reserved_work(engagement);
    }
}

fn refused_certificate_refunds_its_reserved_work(engagement: Engagement) {
    let cancellation =
        Cancellation::with_deadline(std::time::Instant::now() + Duration::from_secs(2)).unwrap();
    let theory = Theory::new(
        1,
        zetesis_ferraris::FormulaParts::new(vec![zetesis_ferraris::Node::atom(0)], vec![]).unwrap(),
        vec![0],
        zetesis_ferraris::AdmissionLimits::default(),
    )
    .unwrap();
    let plan = zetesis_ferraris::TightPlan::compile(
        &theory,
        zetesis_ferraris::TightPlanLimits::default(),
        &cancellation,
    )
    .unwrap();
    // Inject a lowered checking-storage allowance after valid construction:
    // the entered kernel refuses before consuming any of its reserved work.
    let certificate = Arc::new(Certification::Tight {
        plan: Arc::new(plan),
        max_bytes: 0,
    });
    let limits = Limits::default();
    let mut budget = Budget {
        quota: crate::budget::LocalQuota,
        limits: limits.search,
        cancellation: &cancellation,
        statistics: SearchStatistics::default(),
    };
    let mut search = ParallelRegions::new(
        crate::ferraris::regions::open(
            &theory,
            limits.max_reduct_bytes,
            limits.learning,
            &mut budget,
        )
        .unwrap(),
        NonZeroUsize::new(2).unwrap(),
        engagement,
        limits,
        cancellation.clone(),
        &mut budget,
    )
    .unwrap();
    assert!(matches!(
        search.propose(&original(&theory), Some(&certificate), false, &mut budget),
        Err(Incomplete::Certificate(crate::CertificateError::Tight(
            zetesis_ferraris::TightError::Limit(zetesis_ferraris::TightResource::Bytes),
        ))),
    ));
    let checked = search.merged().certified.unwrap();
    assert_eq!(
        (checked.checks, checked.failed, checked.checking_work),
        (1, 1, 0)
    );
    assert_eq!(budget.statistics.work, search.statistics().counts.work);
    assert!(!search.exhausted);
    // The route the claim was made on.
    match engagement {
        Engagement::Immediate => {
            assert!(matches!(
                search.record,
                WalkRecord::Engaged { launched: 2, .. }
            ));
        }
        _ => assert!(matches!(search.record, WalkRecord::Unengaged { .. })),
    }
}

mod cancellation_tests;
mod coordination_tests;
mod engagement_tests;
mod timing_tests;

#[test]
fn live_explanation_receipts_add_only_worker_deltas() {
    let live = Live::default();
    let first = SupportExplanationStatistics {
        attempts: 2,
        certified: 1,
        matched: 3,
        cut: 4,
        forced: 2,
        refuted: 1,
        declined: 1,
        work: 19,
        peak_bytes: 17,
    };
    let second = SupportExplanationStatistics {
        attempts: 5,
        certified: 2,
        matched: 8,
        cut: 9,
        forced: 7,
        refuted: 2,
        declined: 3,
        work: 47,
        peak_bytes: 23,
    };
    let other_worker = SupportExplanationStatistics {
        attempts: 1,
        certified: 1,
        matched: 2,
        cut: 3,
        forced: 5,
        refuted: 1,
        declined: 0,
        work: 13,
        peak_bytes: 37,
    };
    let coordinator = SupportExplanationStatistics {
        attempts: 1,
        certified: 0,
        matched: 1,
        cut: 1,
        forced: 3,
        refuted: 0,
        declined: 1,
        work: 7,
        peak_bytes: 29,
    };
    live.add_support_explanations(&SupportExplanationStatistics::default(), &first);
    live.add_support_explanations(&first, &second);
    live.add_support_explanations(&second, &second);
    live.add_support_explanations(&SupportExplanationStatistics::default(), &other_worker);
    let expected = SupportExplanationStatistics {
        attempts: 7,
        certified: 3,
        matched: 11,
        cut: 13,
        forced: 15,
        refuted: 3,
        declined: 4,
        work: 67,
        peak_bytes: 37,
    };
    assert_eq!(live.support_explanations(&coordinator), expected);
    assert_eq!(live.support_explanations(&coordinator), expected);
}

/// A worker's learning occupancy; the type admits no literal outside its crate.
fn occupancy(
    theory_rows: u64,
    bound_rows: u64,
    evicted: u64,
    peak_bytes: u128,
) -> LearningOccupancy {
    let mut occupancy = LearningOccupancy::default();
    occupancy.theory_rows = theory_rows;
    occupancy.bound_rows = bound_rows;
    occupancy.evicted = evicted;
    occupancy.peak_bytes = peak_bytes;
    occupancy
}

/// Two workers' occupancy publications and the coordinator's receipt, as the
/// live counters report them. The first worker's rows fall as its ledger
/// evicts, so its second snapshot holds fewer theory rows than its first.
fn published_occupancy() -> LearningOccupancy {
    let live = Live::default();
    let first = occupancy(3, 1, 2, 40);
    let second = occupancy(2, 4, 5, 40);
    let other_worker = occupancy(5, 0, 1, 24);
    live.add_learning_occupancy(&LearningOccupancy::default(), &first);
    live.add_learning_occupancy(&first, &second);
    live.add_learning_occupancy(&second, &second);
    live.add_learning_occupancy(&LearningOccupancy::default(), &other_worker);
    live.learning_occupancy(occupancy(4, 2, 1, 32))
}

#[test]
fn live_occupancy_maxima_keep_the_largest_observation() {
    let published = published_occupancy();
    assert_eq!(
        (
            published.theory_rows,
            published.bound_rows,
            published.peak_bytes
        ),
        (5, 4, 40)
    );
}

#[test]
fn live_occupancy_adds_each_workers_evictions() {
    // The first worker evicts 2 and then 3, the other 1, the coordinator 1.
    assert_eq!(published_occupancy().evicted, 7);
}

#[test]
fn unchanged_learning_occupancy_preserves_its_absolute_peak() {
    let live = Live::default();
    let empty = LearningOccupancy::default();
    live.add_learning_occupancy(&empty, &empty);
    assert_eq!(live.learning_occupancy(empty), empty);

    let retained = occupancy(0, 0, 0, 112);
    live.add_learning_occupancy(&retained, &retained);
    assert_eq!(live.learning_occupancy(empty), retained);
}

#[test]
fn unchanged_learning_occupancy_preserves_its_row_maxima() {
    let live = Live::default();
    let empty = LearningOccupancy::default();
    // A nonzero peak keeps an unchanged snapshot from returning early, so its
    // rows are published too.
    let retained = occupancy(2, 1, 0, 112);
    live.add_learning_occupancy(&retained, &retained);
    let published = live.learning_occupancy(empty);
    assert_eq!((published.theory_rows, published.bound_rows), (2, 1));
}

#[test]
fn raising_a_live_maximum_never_lowers_it() {
    let counter = AtomicU64::new(0);
    for (value, expected) in [(5, 5), (3, 5), (5, 5), (9, 9)] {
        Live::raise(&counter, value);
        assert_eq!(Live::read(&counter), expected);
    }
}

#[test]
fn unchanged_explanation_counts_preserve_absolute_peaks() {
    let live = Live::default();
    let empty = SupportExplanationStatistics::default();
    live.add_support_explanations(&empty, &empty);
    assert_eq!(live.support_explanations(&empty), empty);

    let retained = SupportExplanationStatistics {
        peak_bytes: 37,
        ..empty
    };
    live.add_support_explanations(&retained, &retained);
    assert_eq!(live.support_explanations(&empty), retained);

    let larger = SupportExplanationStatistics {
        peak_bytes: 41,
        ..retained
    };
    live.add_support_explanations(&retained, &larger);
    assert_eq!(live.support_explanations(&empty), larger);
}

mod arithmetic_receipts;
