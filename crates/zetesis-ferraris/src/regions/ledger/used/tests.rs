use super::*;
use crate::Node;
use crate::regions::ledger::{LearningLimits, LearningOwner};
use crate::test_support::theory;
use zetesis_algebra::LocalQuota;

fn input(bytes: u64) -> (Theory, Ledger, PartialInterpretation) {
    // Original implication a -> b. Holding a and cutting b is a conflict;
    // independent c is deliberately outside its Used cone.
    let theory = theory(
        3,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::implies(0, 1),
        ],
        vec![3],
    );
    let mut ledger = Ledger::default();
    ledger.prepare(&LearningOwner::theory(
        &theory,
        LearningLimits {
            conflict_conditions: 2,
            ..LearningLimits::DEFAULT.with_used_conflict_cores(bytes)
        },
    ));
    let mut region = PartialInterpretation::new(3);
    assert!(region.assign(0, true));
    assert!(region.assign(1, false));
    assert!(region.assign(2, true));
    (theory, ledger, region)
}

fn witness() -> Literals {
    Literals {
        conditions: vec![(0, true)],
        outputs: vec![(1, true)],
    }
}

fn workspace(capture: &mut UsedCapture) -> UsedWorkspace {
    let mut work = Meter::local(u64::MAX);
    let mut workspace = capture.allocate(3, &mut work).unwrap();
    workspace
        .log
        .assumption(0, 1, &mut capture.event(&mut work))
        .unwrap();
    workspace
        .log
        .assumption(1, 2, &mut capture.event(&mut work))
        .unwrap();
    workspace
        .log
        .rule(2, &[0, 1], &mut capture.event(&mut work))
        .unwrap();
    workspace
}

#[test]
fn no_log_outcome_settles_one_attempt_and_zero_byte_mode_does_not_start() {
    let (theory, mut ledger, _) = input(65_536);
    let mut counts = ConflictLearningStatistics::default();
    let before = ledger.conflict_remaining;
    let capture = ledger
        .begin_used_capture(&theory, &mut counts)
        .unwrap()
        .unwrap();
    assert_eq!(capture.remaining, ledger.limits().conflict_work);
    assert_eq!(ledger.conflict_remaining, before);
    assert_eq!(counts.attempts, 1);
    ledger
        .finish_used_capture(capture, Ok(None), &mut Meter::local(u64::MAX), &mut counts)
        .unwrap();
    assert_eq!(ledger.conflict_remaining, before);
    assert_eq!(ledger.rows.len(), 0);
    assert_eq!(
        counts,
        ConflictLearningStatistics {
            attempts: 1,
            declined: 1,
            ..Default::default()
        }
    );
    let (theory, mut ledger, _) = input(0);
    let mut counts = ConflictLearningStatistics::default();
    assert!(
        ledger
            .begin_used_capture(&theory, &mut counts)
            .unwrap()
            .is_none()
    );
    assert_eq!(counts, ConflictLearningStatistics::default());
}

#[test]
fn foreign_and_bound_owners_cannot_start_used_capture() {
    let (theory, mut ledger, _) = input(65_536);
    let (foreign, _, _) = input(65_536);
    let mut counts = ConflictLearningStatistics::default();
    assert!(
        ledger
            .begin_used_capture(&foreign, &mut counts)
            .unwrap()
            .is_none()
    );
    ledger.prepare(&LearningOwner::bound(
        &theory,
        LearningLimits::DEFAULT.with_used_conflict_cores(65_536),
    ));
    assert!(
        ledger
            .begin_used_capture(&theory, &mut counts)
            .unwrap()
            .is_none()
    );
    assert!(!ledger.can_capture_bound());
    assert_eq!(counts, ConflictLearningStatistics::default());
}

#[test]
fn off_suppresses_only_new_conflict_and_bound_capture() {
    let (theory, mut ledger, _) = input(65_536);
    ledger.prepare(&LearningOwner::theory(
        &theory,
        LearningLimits {
            conflict_core: ConflictCore::Off,
            ..LearningLimits::DEFAULT
        },
    ));
    assert!(!ledger.can_capture_conflict());
    assert!(!ledger.can_capture_bound());
    assert!(ledger.can_capture());
}

#[test]
fn log_allocation_visits_one_directory_entry_per_page() {
    // Two transfer reservations, the log's four reservations, then one zero
    // per run of 64 signed facts. No span is visited before its page is taken.
    for (facts, pages) in [(3, 1), (64, 1), (65, 2), (130, 3)] {
        let (theory, mut ledger, _) = input(1 << 20);
        let mut counts = ConflictLearningStatistics::default();
        let mut capture = ledger
            .begin_used_capture(&theory, &mut counts)
            .unwrap()
            .unwrap();
        let mut work = Meter::local(u64::MAX);
        let workspace = capture.allocate(facts, &mut work).unwrap();
        assert_eq!(work.charged(), 6 + pages);
        // The transfer buffers and the log coexist; the peak is their
        // actual capacities, as admitted.
        let transfer = size_of::<UsedCapture>() as u128
            + size_of::<Literals>() as u128
            + workspace.literals.retained_bytes();
        assert_eq!(capture.peak, transfer + workspace.log.retained_bytes());
        ledger
            .finish_used_capture(capture, Ok(None), &mut work, &mut counts)
            .unwrap();
    }
}

#[test]
fn complete_core_transfer_has_nine_independent_visits() {
    let (theory, mut ledger, region) = input(65_536);
    let mut counts = ConflictLearningStatistics::default();
    let mut capture = ledger
        .begin_used_capture(&theory, &mut counts)
        .unwrap()
        .unwrap();
    let workspace = workspace(&mut capture);
    // Span1, two (literal read + input-word read + copy) triples, pop1,
    // negated-output write1. No charge is inferred from a successful run.
    let mut work = Meter::local(9);
    let literals = workspace.core(2, &region, &mut capture, &mut work).unwrap();
    assert_eq!(work.charged(), 9);
    assert_eq!(literals.conditions, vec![(0, true)]);
    assert_eq!(literals.outputs, vec![(1, true)]);
    ledger
        .finish_used_capture(
            capture,
            Ok(Some(literals)),
            &mut Meter::local(u64::MAX),
            &mut counts,
        )
        .unwrap();
    assert_eq!(counts.attempts, 1);
    assert_eq!(counts.certified, 1);
    assert_eq!(counts.shrunk, 0);
    assert_eq!(
        ledger.rows[0].row.conditions().collect::<Vec<_>>(),
        vec![(0, true)]
    );
    assert_eq!(
        ledger.rows[0].row.outputs().collect::<Vec<_>>(),
        vec![(1, true)]
    );
}

/// Core extraction over `input`'s region after `explain` publishes fact 0.
fn core_of_fact_zero(
    explain: impl FnOnce(
        &mut PackedReasons,
        &mut Event<'_, '_, LocalQuota>,
    ) -> Result<(), Refusal<Stop>>,
) -> Result<(), Refusal<Stop>> {
    let (theory, mut ledger, region) = input(65_536);
    let mut counts = ConflictLearningStatistics::default();
    let mut capture = ledger
        .begin_used_capture(&theory, &mut counts)
        .unwrap()
        .unwrap();
    let mut work = Meter::local(u64::MAX);
    let mut workspace = capture.allocate(3, &mut work).unwrap();
    explain(&mut workspace.log, &mut capture.event(&mut work)).unwrap();
    workspace
        .core(0, &region, &mut capture, &mut work)
        .map(|_| ())
}

#[test]
fn a_contradiction_cone_naming_a_non_input_literal_declines() {
    // Literal 4 is atom 2 false, but the region holds atom 2.
    let result = core_of_fact_zero(|log, event| log.assumption(0, 4, event));
    assert_eq!(result, Err(Refusal::Declined(Decline::NotInput)));
}

#[test]
fn an_empty_contradiction_cone_declines_as_unconditional() {
    let result = core_of_fact_zero(|log, event| log.axiom(0, event));
    assert_eq!(result, Err(Refusal::Declined(Decline::Unconditional)));
}

#[test]
fn core_transfer_refusal_never_retains_a_partial_row() {
    for allowed in 0..9 {
        let (theory, mut ledger, region) = input(65_536);
        let mut counts = ConflictLearningStatistics::default();
        let tier = ledger.conflict_remaining;
        let mut capture = ledger
            .begin_used_capture(&theory, &mut counts)
            .unwrap()
            .unwrap();
        let workspace = workspace(&mut capture);
        let before = capture.remaining;
        let mut work = Meter::local(allowed);
        let result = workspace
            .core(2, &region, &mut capture, &mut work)
            .map(Some);
        assert!(matches!(
            result,
            Err(Refusal::Global(Failure::Stopped(Stop::WorkLimit)))
        ));
        assert_eq!(work.charged(), allowed);
        assert_eq!(capture.remaining, before - allowed);
        assert_eq!(
            ledger.finish_used_capture(capture, result, &mut work, &mut counts),
            Err(Failure::Stopped(Stop::WorkLimit))
        );
        assert_eq!(ledger.rows, [] as [crate::regions::ledger::Entry; 0]);
        assert_eq!(counts.certified, 0);
        assert_eq!(ledger.conflict_remaining, tier);
    }
}

#[test]
fn every_publication_prefix_preserves_old_owner_and_exact_optional_balance() {
    // Minimal scalar row: replacement-vector admission1, two word-count
    // visits2, new entry-vector admission1, founded recount1, publication1 =6.
    // The candidate remains scalar: two packed Word cells exceed two literals.
    for allowed in 0..6 {
        let (theory, mut ledger, _) = input(65_536);
        let mut counts = ConflictLearningStatistics::default();
        let tier = ledger.conflict_remaining;
        let mut capture = ledger
            .begin_used_capture(&theory, &mut counts)
            .unwrap()
            .unwrap();
        capture.remaining = allowed;
        let mut work = Meter::local(u64::MAX);
        ledger
            .finish_used_capture(capture, Ok(Some(witness())), &mut work, &mut counts)
            .unwrap();
        assert_eq!(work.charged(), allowed);
        assert_eq!(ledger.conflict_remaining, tier);
        assert_eq!(ledger.rows, [] as [crate::regions::ledger::Entry; 0]);
        assert_eq!(ledger.rows.capacity(), 0);
        assert_eq!(counts.certified, 0);
        assert_eq!(counts.declined, 1);
    }
    let (theory, mut ledger, _) = input(65_536);
    let mut counts = ConflictLearningStatistics::default();
    let mut capture = ledger
        .begin_used_capture(&theory, &mut counts)
        .unwrap()
        .unwrap();
    capture.remaining = 6;
    let mut work = Meter::local(6);
    ledger
        .finish_used_capture(capture, Ok(Some(witness())), &mut work, &mut counts)
        .unwrap();
    assert_eq!(work.charged(), 6);
    assert_eq!(ledger.rows.len(), 1);
    assert_eq!(counts.certified, 1);
}

#[test]
fn bytes_are_admitted_before_entry_owner_growth() {
    let (theory, mut ledger, _) = input(65_536);
    let mut counts = ConflictLearningStatistics::default();
    let mut capture = ledger
        .begin_used_capture(&theory, &mut counts)
        .unwrap()
        .unwrap();
    let literals = witness();
    // Everything preceding entry growth fits, but its requested Entry does not.
    let headers = size_of::<UsedCapture>() as u128
        + size_of::<Literals>() as u128
        + size_of::<Words<u64>>() as u128
        + size_of::<Entry>() as u128
        + size_of::<Vec<Entry>>() as u128;
    let live = size_of::<UsedCapture>() as u128
        + size_of::<Entry>() as u128
        + size_of::<Words<u64>>() as u128
        + size_of::<Vec<Entry>>() as u128
        + literals.retained_bytes();
    capture.byte_limit =
        (headers + literals.retained_bytes()).max(live + size_of::<Entry>() as u128 - 1);
    assert!(capture.byte_limit < live + size_of::<Entry>() as u128);
    let mut work = Meter::local(u64::MAX);
    ledger
        .finish_used_capture(capture, Ok(Some(literals)), &mut work, &mut counts)
        .unwrap();
    assert_eq!(work.charged(), 4);
    assert_eq!(ledger.rows.capacity(), 0);
    assert_eq!(ledger.rows, [] as [crate::regions::ledger::Entry; 0]);
    assert_eq!(counts.declined, 1);
}

#[test]
fn global_publication_refusal_retains_receipt_and_can_retry() {
    let (theory, mut ledger, _) = input(65_536);
    let mut counts = ConflictLearningStatistics::default();
    let before = ledger.conflict_remaining;
    let capture = ledger
        .begin_used_capture(&theory, &mut counts)
        .unwrap()
        .unwrap();
    let mut work = Meter::local(5);
    assert_eq!(
        ledger.finish_used_capture(capture, Ok(Some(witness())), &mut work, &mut counts),
        Err(Failure::Stopped(Stop::WorkLimit))
    );
    assert_eq!(work.charged(), 5);
    assert_eq!(ledger.conflict_remaining, before);
    assert_eq!(ledger.rows.capacity(), 0);
    let capture = ledger
        .begin_used_capture(&theory, &mut counts)
        .unwrap()
        .unwrap();
    ledger
        .finish_used_capture(
            capture,
            Ok(Some(witness())),
            &mut Meter::local(6),
            &mut counts,
        )
        .unwrap();
    assert_eq!(ledger.rows.len(), 1);
    assert_eq!(counts.attempts, 2);
    assert_eq!(counts.certified, 1);
    assert_eq!(ledger.conflict_remaining, before);
}

struct CancelPublication {
    cancellation: zetesis_algebra::Cancellation,
    admitted: u64,
}

impl Quota for CancelPublication {
    type Error = Stop;
    fn reserve(&mut self, _: u64) -> Result<u64, Stop> {
        if self.admitted == 5 {
            self.cancellation.cancel();
        }
        self.cancellation.poll()?;
        self.admitted += 1;
        Ok(1)
    }
    fn refund(&mut self, unused: u64) {
        self.admitted -= unused;
    }
}

#[test]
fn live_cancellation_at_publication_keeps_the_original_receipt_and_no_row() {
    let (theory, mut ledger, _) = input(65_536);
    let mut counts = ConflictLearningStatistics::default();
    let before = ledger.conflict_remaining;
    let capture = ledger
        .begin_used_capture(&theory, &mut counts)
        .unwrap()
        .unwrap();
    let mut quota = CancelPublication {
        cancellation: zetesis_algebra::Cancellation::default(),
        admitted: 0,
    };
    let mut work = Meter::reserved(&mut quota);
    assert_eq!(
        ledger.finish_used_capture(capture, Ok(Some(witness())), &mut work, &mut counts),
        Err(Failure::Refused(Stop::Cancelled))
    );
    assert_eq!(work.charged(), 5);
    assert_eq!(ledger.conflict_remaining, before);
    assert_eq!(ledger.rows.capacity(), 0);
    assert_eq!(counts.certified, 0);
    work.refund();
    assert_eq!(quota.admitted, 5);
    assert_eq!(quota.cancellation.poll(), Err(Stop::Cancelled));
}

fn primed_conflicts() -> (Theory, Ledger, ConflictLearningStatistics) {
    let theory = theory(
        4,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::atom(3),
            Node::implies(0, 1),
            Node::implies(2, 3),
        ],
        vec![4, 5],
    );
    let mut ledger = Ledger::default();
    ledger.prepare(&LearningOwner::theory(
        &theory,
        LearningLimits::DEFAULT.with_used_conflict_cores(65_536),
    ));
    let mut counts = ConflictLearningStatistics::default();
    let capture = ledger
        .begin_used_capture(&theory, &mut counts)
        .unwrap()
        .unwrap();
    ledger
        .finish_used_capture(
            capture,
            Ok(Some(witness())),
            &mut Meter::local(6),
            &mut counts,
        )
        .unwrap();
    // Fixture setup gives the existing owner exactly its length, independently
    // of allocator over-allocation. The next distinct row must stage growth.
    ledger.rows = std::mem::take(&mut ledger.rows)
        .into_boxed_slice()
        .into_vec();
    assert_eq!(ledger.rows.len(), 1);
    assert_eq!(ledger.rows.capacity(), 1);
    (theory, ledger, counts)
}

fn other_witness() -> Literals {
    Literals {
        conditions: vec![(2, true)],
        outputs: vec![(3, true)],
    }
}

#[test]
fn nonempty_publication_refusal_preserves_old_row_owner_and_retry() {
    let (theory, mut complete, mut counts) = primed_conflicts();
    let capture = complete
        .begin_used_capture(&theory, &mut counts)
        .unwrap()
        .unwrap();
    let mut work = Meter::local(u64::MAX);
    complete
        .finish_used_capture(capture, Ok(Some(other_witness())), &mut work, &mut counts)
        .unwrap();
    assert_eq!(complete.rows.len(), 2);
    // A completed run selects coverage only. Each independent local quota
    // fixes the refused run's expected debit; no successful count is asserted
    // as an oracle for the tariff (the separate6-visit test does that).
    let visits = work.charged();
    for allowed in 0..visits {
        let (theory, mut ledger, mut counts) = primed_conflicts();
        let remaining = ledger.conflict_remaining;
        let metadata = (ledger.born, ledger.epoch, ledger.evicted, ledger.founded);
        let bytes = ledger.retained_bytes();
        let capture = ledger
            .begin_used_capture(&theory, &mut counts)
            .unwrap()
            .unwrap();
        let mut work = Meter::local(allowed);
        assert_eq!(
            ledger.finish_used_capture(capture, Ok(Some(other_witness())), &mut work, &mut counts),
            Err(Failure::Stopped(Stop::WorkLimit))
        );
        assert_eq!(work.charged(), allowed);
        assert_eq!(ledger.conflict_remaining, remaining);
        assert_eq!(ledger.rows.len(), 1);
        assert_eq!(ledger.rows.capacity(), 1);
        assert_eq!(ledger.retained_bytes(), bytes);
        assert_eq!(
            (ledger.born, ledger.epoch, ledger.evicted, ledger.founded),
            metadata
        );
        assert_eq!(
            ledger.rows[0].row.conditions().collect::<Vec<_>>(),
            vec![(0, true)]
        );
        assert_eq!(
            ledger.rows[0].row.outputs().collect::<Vec<_>>(),
            vec![(1, true)]
        );
        assert_eq!(counts.attempts, 2);
        assert_eq!(counts.certified, 1);
        let capture = ledger
            .begin_used_capture(&theory, &mut counts)
            .unwrap()
            .unwrap();
        ledger
            .finish_used_capture(
                capture,
                Ok(Some(other_witness())),
                &mut Meter::local(u64::MAX),
                &mut counts,
            )
            .unwrap();
        assert_eq!(ledger.rows.len(), 2);
        assert_eq!(counts.attempts, 3);
        assert_eq!(counts.certified, 2);
    }
}

fn started(bytes: u64) -> (Ledger, UsedCapture) {
    let (theory, mut ledger, _) = input(bytes);
    let mut counts = ConflictLearningStatistics::default();
    let capture = ledger
        .begin_used_capture(&theory, &mut counts)
        .unwrap()
        .unwrap();
    (ledger, capture)
}

#[test]
fn tag_admission_fits_the_token_and_requested_words_exactly() {
    // 130 chains need three tag words beside the token header.
    let exact = size_of::<UsedCapture>() as u128 + 3 * 8;
    let (_ledger, mut capture) = started(u64::try_from(exact).unwrap());
    let mut work = Meter::local(u64::MAX);
    capture.admit_initialized(130, &mut work).unwrap();
    assert_eq!(work.charged(), 1);
    assert_eq!(capture.initialized.words_mut().as_slice(), [] as [u64; 0]);
    assert_eq!(capture.initialized.allocated_bytes(), 3 * 8);
    assert_eq!(capture.peak, exact);
}

#[test]
fn tag_admission_refuses_a_requested_excess_before_allocation() {
    let header = size_of::<UsedCapture>() as u128;
    let (_ledger, mut capture) = started(u64::try_from(header + 3 * 8 - 1).unwrap());
    let mut work = Meter::local(u64::MAX);
    assert!(matches!(
        capture.admit_initialized(130, &mut work),
        Err(Refusal::Declined(Decline::Bytes))
    ));
    assert_eq!(work.charged(), 1);
    assert_eq!(capture.initialized.allocated_bytes(), 0);
    // The token observation is retained; the refused request never was held.
    assert_eq!(capture.peak, header);
}

#[test]
fn a_chainless_admission_observes_only_the_token() {
    let header = size_of::<UsedCapture>() as u128;
    let (_ledger, mut capture) = started(1 << 20);
    let mut work = Meter::local(u64::MAX);
    capture.admit_initialized(0, &mut work).unwrap();
    assert_eq!(work.charged(), 0);
    assert_eq!(capture.initialized.allocated_bytes(), 0);
    assert_eq!(capture.peak, header);
}

#[test]
fn log_allocation_leaves_room_for_live_tags() {
    let limit = 4_096;
    let (_ledger, mut capture) = started(limit);
    let mut work = Meter::local(u64::MAX);
    capture.admit_initialized(130, &mut work).unwrap();
    let tags = capture.initialized.allocated_bytes();
    let workspace = capture.allocate(3, &mut work).unwrap();
    let held = size_of::<UsedCapture>() as u128
        + size_of::<Literals>() as u128
        + tags
        + workspace.literals.retained_bytes()
        + workspace.log.retained_bytes();
    assert!(held <= u128::from(limit));
    assert!(capture.peak <= u128::from(limit));
    assert!(capture.peak >= held);
}

#[test]
fn releasing_tags_keeps_the_observed_peak() {
    let (_ledger, mut capture) = started(1 << 20);
    let mut work = Meter::local(u64::MAX);
    capture.admit_initialized(130, &mut work).unwrap();
    let peak = capture.peak;
    capture.release_initialized();
    assert_eq!(capture.initialized.allocated_bytes(), 0);
    assert_eq!(capture.peak, peak);
}
