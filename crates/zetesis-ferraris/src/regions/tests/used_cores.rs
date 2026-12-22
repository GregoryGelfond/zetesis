//! Used rows must follow original truth and omit irrelevant input decisions.

use crate::regions::ledger::{Deduction, OutputCursor};
use crate::test_support::{SinglePermits, constructed_theory, push, theory, world};
use crate::{
    ConflictCore, EvaluationLimits, EvaluationWorkspace, FrozenSubject, LearningLimits,
    LearningOwner, Narrower, Narrowing, NarrowingScratch, NarrowingStatistics, Node, NodeView,
    OriginalSubject, PartialInterpretation, RegionLimits, Theory, Threshold,
};
use zetesis_algebra::{Cancellation, Failure, Meter, Stop};

const EVENT_BYTES: u64 = 1 << 20;

fn limits(core: ConflictCore) -> LearningLimits {
    LearningLimits {
        founded_attempts: 0,
        conflict_core: core,
        ..LearningLimits::DEFAULT.with_used_conflict_cores(EVENT_BYTES)
    }
}

fn region(atoms: usize, decisions: &[(usize, bool)]) -> PartialInterpretation {
    let mut region = PartialInterpretation::new(atoms);
    for &(atom, value) in decisions {
        assert!(if value {
            region.assign(atom, true)
        } else {
            region.assign(atom, false)
        });
    }
    region
}

fn close(
    index: &Narrower,
    owner: &LearningOwner,
    region: &mut PartialInterpretation,
    scratch: &mut NarrowingScratch,
) -> (Narrowing, NarrowingStatistics) {
    let attempt = index.narrow_known(
        OriginalSubject::carrier(owner, None),
        region,
        &mut index.knowledge(),
        scratch,
        RegionLimits::default(),
        &Cancellation::default(),
    );
    (attempt.result.unwrap(), attempt.statistics)
}

fn model(theory: &Theory, mask: usize) -> bool {
    EvaluationWorkspace::default()
        .evaluate(
            &world(theory, mask),
            EvaluationLimits::default(),
            &Cancellation::default(),
        )
        .result
        .unwrap()
        .is_model()
}

/// The only root is not (a and b); all remaining atom nodes are unreferenced.
fn incompatible_pair(atoms: usize) -> Theory {
    let mut nodes: Vec<_> = (0..atoms).map(Node::atom).collect();
    let conjunction = nodes.len();
    nodes.push(Node::and_pair([0, 1]));
    let falsum = nodes.len();
    nodes.push(Node::falsum());
    let root = nodes.len();
    nodes.push(Node::implies(conjunction, falsum));
    theory(atoms, nodes, vec![root])
}

/// Apply the actual retained row through the existing ledger primitive.
/// Mandatory closure can refute first, so scheduler hit counts cannot prove
/// this row's applicability. These checks require exactly the essential core.
fn essential_row(scratch: &mut NarrowingScratch, atoms: usize, essential: &[(usize, bool)]) {
    let ledger = scratch.learning.current();
    assert_eq!(ledger.len(), 1);
    assert_eq!(ledger.output_count(0), 1);
    let input = region(atoms, essential);
    let (held, cut) = input.decision_words();
    let mut work = Meter::local(u64::MAX);
    assert_eq!(
        ledger.deduction(0, held, cut, &mut work).unwrap(),
        Deduction::ForceOutputs
    );
    let mut cursor = OutputCursor::default();
    let output = ledger
        .next_publication_output(0, &mut cursor, held, cut, &mut work)
        .unwrap()
        .unwrap();
    assert!(essential.contains(&(output.0, !output.1)));
    assert!(
        ledger
            .next_publication_output(0, &mut cursor, held, cut, &mut work)
            .unwrap()
            .is_none()
    );
    // Removing each essential input leaves exactly that missing premise (or
    // the row's output). This excludes an unjustified smaller/empty core too.
    for &(atom, value) in essential {
        let remaining: Vec<_> = essential
            .iter()
            .copied()
            .filter(|&(other, _)| other != atom)
            .collect();
        let input = region(atoms, &remaining);
        let (held, cut) = input.decision_words();
        let expected = if atom == output.0 {
            Deduction::ForceOutputs
        } else {
            Deduction::Require {
                atom,
                value: !value,
            }
        };
        assert_eq!(ledger.deduction(0, held, cut, &mut work).unwrap(), expected);
    }
}

/// Certification is not enough: the retained row must apply with only the
/// essential inputs. Full fallback cannot satisfy this proposition.
fn capture_essential_row(
    theory: &Theory,
    decisions: &[(usize, bool)],
    essential: &[(usize, bool)],
) {
    let index = Narrower::new(theory);
    let owner = LearningOwner::theory(theory, limits(ConflictCore::Used));
    let mut scratch = NarrowingScratch::default();
    let (verdict, first) = close(
        &index,
        &owner,
        &mut region(theory.atom_count(), decisions),
        &mut scratch,
    );
    assert_eq!(verdict, Narrowing::Inconsistent);
    assert_eq!(first.conflict_explanations.attempts, 1);
    assert_eq!(first.conflict_explanations.certified, 1);
    assert_eq!(first.conflict_explanations.declined, 0);
    assert_eq!(first.conflict_explanations.shrunk, 0);
    assert_eq!(first.support_explanations.certified, 0);
    assert_eq!(scratch.learned_rows(), 1);
    essential_row(&mut scratch, theory.atom_count(), essential);
    let (verdict, _) = close(
        &index,
        &owner,
        &mut region(theory.atom_count(), essential),
        &mut scratch,
    );
    assert_eq!(verdict, Narrowing::Inconsistent);
    assert_eq!(scratch.learned_rows(), 1);
}

#[test]
fn used_keeps_the_two_essential_inputs_among_twenty_two_irrelevant_decisions() {
    let theory = incompatible_pair(24);
    let decisions: Vec<_> = (0..24).map(|atom| (atom, true)).collect();
    let index = Narrower::new(&theory);
    let full = LearningOwner::theory(&theory, limits(ConflictCore::Full));
    let mut scratch = NarrowingScratch::default();
    let (verdict, counts) = close(&index, &full, &mut region(24, &decisions), &mut scratch);
    assert_eq!(verdict, Narrowing::Inconsistent);
    assert_eq!(counts.conflict_explanations.attempts, 1);
    assert_eq!(counts.conflict_explanations.certified, 0);
    assert_eq!(counts.conflict_explanations.declined, 1);
    assert_eq!(scratch.learned_rows(), 0);
    capture_essential_row(&theory, &decisions, &[(0, true), (1, true)]);
    // The two-literal core is minimal by actual original truth. Extra atom
    // nodes have no path to the sole root; toggling each cannot affect it.
    for relevant in 0..4 {
        assert_eq!(model(&theory, relevant), relevant != 3);
        for irrelevant in 2..24 {
            assert_eq!(model(&theory, relevant | (1 << irrelevant)), relevant != 3);
        }
    }
}

#[test]
fn log_installation_visits_one_directory_entry_per_page() {
    // Transfer conditions and output reservations (2), the log's four
    // reservations (4), then one zero per page of 64 signed facts. The pair
    // theory over n atoms has n + 3 nodes and no threshold rows, hence
    // F = 2(n + 3) + 2n + 1 = 4n + 7 facts: 15, 63, 67 and 287 below.
    for (atoms, pages) in [(2, 1), (14, 1), (15, 2), (70, 5)] {
        let theory = incompatible_pair(atoms);
        let index = Narrower::new(&theory);
        assert_eq!(index.parents.len(), atoms + 3);
        assert_eq!(index.thresholds.rows.len(), 0);
        let owner = LearningOwner::theory(&theory, limits(ConflictCore::Used));
        super::super::used_capture::take_trace();
        let (_, counts) = close(
            &index,
            &owner,
            &mut region(atoms, &[(0, true), (1, true)]),
            &mut NarrowingScratch::default(),
        );
        let trace = super::super::used_capture::take_trace();
        assert_eq!(counts.conflict_explanations.certified, 1);
        assert_eq!(trace.logs_installed, 1);
        assert_eq!(trace.work[2], 6 + pages);
    }
}

#[test]
fn opposed_derivations_require_both_disjoint_input_cones() {
    // a -> x and b -> not x. Each input alone has a classical completion.
    let theory = theory(
        3,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::falsum(),
            Node::implies(2, 3),
            Node::implies(0, 2),
            Node::implies(1, 4),
        ],
        vec![5, 6],
    );
    for mask in 0..8 {
        let (a, b, x) = (mask & 1 != 0, mask & 2 != 0, mask & 4 != 0);
        assert_eq!(model(&theory, mask), (!a || x) && (!b || !x));
    }
    assert!(model(&theory, 0b101));
    assert!(model(&theory, 0b010));
    capture_essential_row(&theory, &[(0, true), (1, true)], &[(0, true), (1, true)]);
}

#[test]
fn transported_threshold_bounds_keep_both_guard_assumptions() {
    // p -> (a+b >= 1); q -> not(a+b+c >= 1). The smaller row's required
    // lower bound and larger row's forbidden upper have different origins.
    let theory = constructed_theory(5, |nodes| {
        let low = push(
            nodes,
            NodeView::Threshold(Threshold {
                conditions: &[2, 3],
                weights: &[1, 1],
                bound: 1,
            }),
        );
        let high = push(
            nodes,
            NodeView::Threshold(Threshold {
                conditions: &[2, 3, 4],
                weights: &[1, 1, 1],
                bound: 1,
            }),
        );
        let falsum = push(nodes, NodeView::False);
        let absent = push(nodes, NodeView::Implies(high, falsum));
        vec![
            push(nodes, NodeView::Implies(0, low)),
            push(nodes, NodeView::Implies(1, absent)),
        ]
    });
    for mask in 0..32 {
        let (p, q) = (mask & 1 != 0, mask & 2 != 0);
        let small = mask & 0b01100 != 0;
        let large = mask & 0b11100 != 0;
        assert_eq!(model(&theory, mask), (!p || small) && (!q || !large));
    }
    assert!(model(&theory, 0b00101));
    assert!(model(&theory, 0b00010));
    capture_essential_row(&theory, &[(0, true), (1, true)], &[(0, true), (1, true)]);
}

#[test]
fn weighted_condition_failure_keeps_the_false_condition_and_required_guard() {
    // p -> (2*a + 2*b >= 3). p and not b refute; neither does alone.
    let theory = constructed_theory(3, |nodes| {
        let sum = push(
            nodes,
            NodeView::Threshold(Threshold {
                conditions: &[1, 2],
                weights: &[2, 2],
                bound: 3,
            }),
        );
        vec![push(nodes, NodeView::Implies(0, sum))]
    });
    for mask in 0..8 {
        let (p, a, b) = (mask & 1 != 0, mask & 2 != 0, mask & 4 != 0);
        assert_eq!(model(&theory, mask), !p || (a && b));
    }
    assert!(model(&theory, 0b111));
    assert!(model(&theory, 0b010));
    capture_essential_row(&theory, &[(0, true), (2, false)], &[(0, true), (2, false)]);
}

#[test]
fn used_rows_do_not_cross_original_theory_identity() {
    let first = incompatible_pair(2);
    let first_index = Narrower::new(&first);
    let first_owner = LearningOwner::theory(&first, limits(ConflictCore::Used));
    let mut scratch = NarrowingScratch::default();
    let (_, counts) = close(
        &first_index,
        &first_owner,
        &mut region(2, &[(0, true), (1, true)]),
        &mut scratch,
    );
    assert_eq!(counts.conflict_explanations.certified, 1);
    // Equal content still has a different original owner. A reused row would
    // suppress the new capture, so these observations require a fresh ledger.
    let equal_content = incompatible_pair(2);
    let equal_index = Narrower::new(&equal_content);
    let equal_owner = LearningOwner::theory(&equal_content, limits(ConflictCore::Used));
    let (_, counts) = close(
        &equal_index,
        &equal_owner,
        &mut region(2, &[(0, true), (1, true)]),
        &mut scratch,
    );
    assert_eq!(counts.support_explanations.matched, 0);
    assert_eq!(counts.conflict_explanations.attempts, 1);
    assert_eq!(counts.conflict_explanations.certified, 1);
    assert_eq!(scratch.learned_rows(), 1);
    let unrelated = theory(2, vec![Node::atom(0), Node::atom(1)], vec![]);
    assert!(model(&unrelated, 3));
    let next_index = Narrower::new(&unrelated);
    let next_owner = LearningOwner::theory(&unrelated, limits(ConflictCore::Used));
    let (verdict, counts) = close(
        &next_index,
        &next_owner,
        &mut region(2, &[(0, true), (1, true)]),
        &mut scratch,
    );
    assert!(matches!(verdict, Narrowing::Fixed { .. }));
    assert_eq!(counts.support_explanations.matched, 0);
    assert_eq!(counts.conflict_explanations.attempts, 0);
    assert_eq!(scratch.learned_rows(), 0);
}

#[test]
fn used_capture_is_absent_from_bound_and_frozen_subjects() {
    let theory = incompatible_pair(2);
    let index = Narrower::new(&theory);
    let bound = LearningOwner::bound(&theory, limits(ConflictCore::Used));
    let mut scratch = NarrowingScratch::default();
    let (verdict, counts) = close(
        &index,
        &bound,
        &mut region(2, &[(0, true), (1, true)]),
        &mut scratch,
    );
    assert_eq!(verdict, Narrowing::Inconsistent);
    assert_eq!(counts.conflict_explanations.attempts, 0);
    assert_eq!(counts.bound_explanations.attempts, 0);
    assert_eq!(scratch.learned_rows(), 0);
    // A positive root survives the frozen mask under its true candidate.
    // Cutting it is a genuine frozen contradiction, unlike a constraint
    // whose already-false antecedent is masked to falsum.
    let frozen_theory = crate::test_support::theory(1, vec![Node::atom(0)], vec![0]);
    let frozen_index = Narrower::new(&frozen_theory);
    let candidate = world(&frozen_theory, 1);
    let mut evaluation = EvaluationWorkspace::default();
    let evaluated = evaluation
        .evaluate(
            &candidate,
            EvaluationLimits::default(),
            &Cancellation::default(),
        )
        .result
        .unwrap();
    assert!(evaluated.is_model());
    let attempt = frozen_index.narrow_frozen_known(
        FrozenSubject::new(&frozen_theory, evaluated.truth()),
        &mut region(1, &[(0, false)]),
        &mut frozen_index.frozen_knowledge(),
        &mut scratch,
        RegionLimits::default(),
        &Cancellation::default(),
    );
    assert_eq!(attempt.result.unwrap(), Narrowing::Inconsistent);
    assert_eq!(attempt.statistics.conflict_explanations.attempts, 0);
    assert_eq!(attempt.statistics.bound_explanations.attempts, 0);
    assert_eq!(scratch.learned_rows(), 0);
}

#[test]
fn every_global_refusal_prefix_is_preserved_and_a_fresh_retry_certifies() {
    let theory = incompatible_pair(2);
    let index = Narrower::new(&theory);
    let owner = LearningOwner::theory(&theory, limits(ConflictCore::Used));
    let (_, complete) = close(
        &index,
        &owner,
        &mut region(2, &[(0, true), (1, true)]),
        &mut NarrowingScratch::default(),
    );
    assert_eq!(complete.conflict_explanations.certified, 1);
    // The complete trace determines how many prefixes to test, not their
    // expected debit. One-permit native quota independently fixes each debit.
    for admitted in 0..complete.work {
        let mut quota = SinglePermits::new(7 + admitted, Stop::StorageLimit);
        {
            let mut work = Meter::reserved(&mut quota);
            for _ in 0..7 {
                work.tick().unwrap();
            }
            let attempt = index.narrow_known_reserved(
                OriginalSubject::carrier(&owner, None),
                &mut region(2, &[(0, true), (1, true)]),
                &mut index.knowledge(),
                &mut NarrowingScratch::default(),
                &Cancellation::default(),
                &mut work,
            );
            assert_eq!(attempt.result, Err(Failure::Refused(Stop::StorageLimit)));
            assert_eq!(attempt.statistics.work, admitted);
            assert_eq!(work.charged(), 7 + admitted);
            work.refund();
        }
        assert_eq!(quota.remaining, 0);
    }
    let (_, retried) = close(
        &index,
        &owner,
        &mut region(2, &[(0, true), (1, true)]),
        &mut NarrowingScratch::default(),
    );
    assert_eq!(retried.conflict_explanations.certified, 1);
    assert_eq!(retried.work, complete.work);
}

/// `a -> a` holds under both classical interpretations; only the founded pass
/// refutes a region holding `a`, whose truth has no stable support.
fn founded_only_refutation() -> (Theory, Narrower, crate::regions::Producers) {
    let theory = theory(1, vec![Node::atom(0), Node::implies(0, 0)], vec![1]);
    assert!(model(&theory, 0));
    assert!(model(&theory, 1));
    let index = Narrower::new(&theory);
    let producers = crate::regions::unmarked_producers(
        &theory,
        RegionLimits::default(),
        &Cancellation::default(),
    )
    .unwrap()
    .producers
    .unwrap();
    (theory, index, producers)
}

#[test]
fn a_region_refuted_after_its_classical_fixed_point_makes_no_used_attempt() {
    let (theory, index, producers) = founded_only_refutation();
    let owner = LearningOwner::theory(&theory, limits(ConflictCore::Used));
    let mut scratch = NarrowingScratch::default();
    let (classical, _) = close(&index, &owner, &mut region(1, &[(0, true)]), &mut scratch);
    assert!(matches!(classical, Narrowing::Fixed { .. }));
    super::super::used_capture::take_trace();
    let attempt = index.narrow_known(
        OriginalSubject::carrier(&owner, Some(&producers)),
        &mut region(1, &[(0, true)]),
        &mut index.knowledge(),
        &mut NarrowingScratch::default(),
        RegionLimits::default(),
        &Cancellation::default(),
    );
    let trace = super::super::used_capture::take_trace();
    assert_eq!(attempt.result.unwrap(), Narrowing::Inconsistent);
    assert_eq!(attempt.statistics.support_explanations.certified, 0);
    // The classical closure was already a fixed point without contradiction,
    // so a fresh classical replay could only survive: nothing is spent on it.
    assert_eq!(attempt.statistics.conflict_explanations.attempts, 0);
    assert_eq!(attempt.statistics.conflict_explanations.declined, 0);
    assert_eq!(trace, super::super::used_capture::Trace::default());
}

#[test]
fn a_later_classical_refutation_still_attempts_capture() {
    // The worker's scratch carries the skipped narrowing's state forward; the
    // next narrowing must judge its own closure.
    let (theory, index, producers) = founded_only_refutation();
    let owner = LearningOwner::theory(&theory, limits(ConflictCore::Used));
    let mut scratch = NarrowingScratch::default();
    let skipped = index.narrow_known(
        OriginalSubject::carrier(&owner, Some(&producers)),
        &mut region(1, &[(0, true)]),
        &mut index.knowledge(),
        &mut scratch,
        RegionLimits::default(),
        &Cancellation::default(),
    );
    assert_eq!(skipped.statistics.conflict_explanations.attempts, 0);
    let pair = incompatible_pair(2);
    let pair_index = Narrower::new(&pair);
    let pair_owner = LearningOwner::theory(&pair, limits(ConflictCore::Used));
    let (verdict, counts) = close(
        &pair_index,
        &pair_owner,
        &mut region(2, &[(0, true), (1, true)]),
        &mut scratch,
    );
    assert_eq!(verdict, Narrowing::Inconsistent);
    assert_eq!(counts.conflict_explanations.attempts, 1);
    assert_eq!(counts.conflict_explanations.certified, 1);
}

/// Holding `a`, which no rule produces, is refuted by its support recheck in
/// the first drain, before any classical fixed point; `a -> b` alone derives
/// only `b`, so the classical replay finds no contradiction.
fn unproduced_held_atom() -> (Theory, Narrower, crate::regions::Producers) {
    let theory = theory(
        2,
        vec![Node::atom(0), Node::atom(1), Node::implies(0, 1)],
        vec![2],
    );
    assert!(model(&theory, 0b11));
    let index = Narrower::new(&theory);
    let producers = crate::regions::unmarked_producers(
        &theory,
        RegionLimits::default(),
        &Cancellation::default(),
    )
    .unwrap()
    .producers
    .unwrap();
    (theory, index, producers)
}

#[test]
fn a_surviving_probe_ends_the_attempt_before_any_log() {
    let (theory, index, producers) = unproduced_held_atom();
    let owner = LearningOwner::theory(&theory, limits(ConflictCore::Used));
    super::super::used_capture::take_trace();
    let attempt = index.narrow_known(
        OriginalSubject::carrier(&owner, Some(&producers)),
        &mut region(2, &[(0, true)]),
        &mut index.knowledge(),
        &mut NarrowingScratch::default(),
        RegionLimits::default(),
        &Cancellation::default(),
    );
    let trace = super::super::used_capture::take_trace();
    assert_eq!(attempt.result.unwrap(), Narrowing::Inconsistent);
    assert_eq!(attempt.statistics.conflict_explanations.attempts, 1);
    assert_eq!(attempt.statistics.conflict_explanations.declined, 1);
    assert_eq!(trace.cheap_completed, 1);
    assert_eq!(trace.cheap_contradictions, 0);
    // Only a probe contradiction permits the log: nothing is allocated,
    // replayed or extracted after the probe.
    assert_eq!(trace.logs_installed, 0);
    assert_eq!(&trace.work[2..], &[0; 5]);
}

/// `p` requires a sum of at least 300 and `q` one below 301 over the weights
/// 200, 201, 202 and 203, so holding both requires exactly 300, which no
/// subset reaches: the sums cluster near multiples of 200. Ordinary bounds
/// and residual forcing admit it; only the possible-sum check could refute
/// it, and its optional allowance, one visit per word of the row's payload,
/// runs out first. Every atom supports only itself, so the foundedness pass
/// refutes a region holding `p`, `q` and `a`.
fn declined_possible_sum() -> (Theory, Narrower, crate::regions::Producers) {
    let theory = constructed_theory(7, |nodes| {
        let guards = nodes
            .push_threshold_family(
                &[2, 3, 4, 5],
                &[200, 201, 202, 203],
                &[300, 301],
                usize::MAX,
                usize::MAX,
            )
            .unwrap();
        // The requirements are constraints, so every root keeps a rule shape
        // and the producers are known: p and not sum >= 300, q and sum >= 301.
        let falsum = push(nodes, NodeView::False);
        let below = push(nodes, NodeView::Implies(guards[0], falsum));
        let short = push(nodes, NodeView::And(&[0, below]));
        let over = push(nodes, NodeView::And(&[1, guards[1]]));
        let mut roots = vec![
            push(nodes, NodeView::Implies(short, falsum)),
            push(nodes, NodeView::Implies(over, falsum)),
        ];
        for atom in 0..7 {
            roots.push(push(nodes, NodeView::Implies(atom, atom)));
        }
        roots
    });
    assert!(
        (0..1_usize << 7)
            .filter(|mask| mask & 3 == 3)
            .all(|mask| !model(&theory, mask))
    );
    let index = Narrower::new(&theory);
    let producers = crate::regions::unmarked_producers(
        &theory,
        RegionLimits::default(),
        &Cancellation::default(),
    )
    .unwrap()
    .producers
    .unwrap();
    (theory, index, producers)
}

/// The narrowing of `declined_possible_sum`'s region holding `p`, `q` and
/// `a`, with its knowledge and scratch kept for a forced replay.
fn declined_check_narrowing() -> (
    Theory,
    Narrower,
    crate::Knowledge,
    NarrowingScratch,
    NarrowingStatistics,
) {
    let (theory, index, producers) = declined_possible_sum();
    let owner = LearningOwner::theory(&theory, limits(ConflictCore::Used));
    let mut knowledge = index.knowledge();
    let mut scratch = NarrowingScratch::default();
    let attempt = index.narrow_known(
        OriginalSubject::carrier(&owner, Some(&producers)),
        &mut region(7, &[(0, true), (1, true), (6, true)]),
        &mut knowledge,
        &mut scratch,
        RegionLimits::default(),
        &Cancellation::default(),
    );
    assert_eq!(attempt.result.unwrap(), Narrowing::Inconsistent);
    (theory, index, knowledge, scratch, attempt.statistics)
}

#[test]
fn a_declined_possible_sum_check_does_not_force_a_replay() {
    let (_, _, _, scratch, statistics) = declined_check_narrowing();
    // The narrowing ran the check: it allocated the mask. Had the check
    // refuted, the region would have fallen before its classical fixed point
    // and capture would have been attempted; the foundedness pass refuted it
    // afterwards instead, so the check declined.
    assert!(scratch.common.possible_sums.capacity() > 0);
    assert_eq!(statistics.conflict_explanations.attempts, 0);
}

#[test]
fn a_forced_replay_after_a_declined_check_finds_no_contradiction() {
    // The skip lost no core here: replaying the region on its abandoned
    // knowledge completes the probe without contradiction.
    let (theory, index, mut knowledge, mut scratch, _) = declined_check_narrowing();
    super::super::used_capture::take_trace();
    index
        .capture_used(
            &theory,
            &region(7, &[(0, true), (1, true), (6, true)]),
            super::compact_known(&mut knowledge),
            &mut scratch,
            &mut Meter::local(u64::MAX),
            &mut NarrowingStatistics::default(),
        )
        .unwrap();
    let trace = super::super::used_capture::take_trace();
    assert_eq!((trace.cheap_completed, trace.cheap_contradictions), (1, 0));
}

/// Each visit gets one permit; cancellation refuses the next native grant.
struct CancelAt {
    cancellation: Cancellation,
    at: u64,
    granted: u64,
    refunded: u64,
}

impl zetesis_algebra::Quota for CancelAt {
    type Error = Stop;

    fn reserve(&mut self, _wanted: u64) -> Result<u64, Stop> {
        if self.granted == self.at {
            self.cancellation.cancel();
        }
        self.cancellation.poll()?;
        self.granted += 1;
        Ok(1)
    }

    fn refund(&mut self, unused: u64) {
        self.refunded += unused;
    }
}

#[test]
fn cancellation_inside_logged_replay_retains_the_exact_caller_prefix() {
    let theory = incompatible_pair(2);
    let index = Narrower::new(&theory);
    let owner = LearningOwner::theory(&theory, limits(ConflictCore::Used));
    super::super::used_capture::take_trace();
    let (_, complete) = close(
        &index,
        &owner,
        &mut region(2, &[(0, true), (1, true)]),
        &mut NarrowingScratch::default(),
    );
    let complete_trace = super::super::used_capture::take_trace();
    assert_eq!(complete.conflict_explanations.certified, 1);
    assert_eq!(complete_trace.logged_contradictions, 1);
    assert!(complete_trace.work[4] >= 2);
    // Discovery chooses an interior interruption point, not an expected
    // tariff. The quota independently fixes the failed run's exact debit.
    let after_logged_start: u64 = complete_trace.work[4..].iter().sum();
    let admitted = complete.work - after_logged_start + complete_trace.work[4] / 2;
    let cancellation = Cancellation::default();
    let mut quota = CancelAt {
        cancellation: cancellation.clone(),
        at: 7 + admitted,
        granted: 0,
        refunded: 0,
    };
    {
        let mut work = Meter::reserved(&mut quota);
        for _ in 0..7 {
            work.tick().unwrap();
        }
        let mut scratch = NarrowingScratch::default();
        let attempt = index.narrow_known_reserved(
            OriginalSubject::carrier(&owner, None),
            &mut region(2, &[(0, true), (1, true)]),
            &mut index.knowledge(),
            &mut scratch,
            &cancellation,
            &mut work,
        );
        let trace = super::super::used_capture::take_trace();
        assert_eq!(attempt.result, Err(Failure::Refused(Stop::Cancelled)));
        assert_eq!(attempt.statistics.work, admitted);
        assert_eq!(work.charged(), 7 + admitted);
        assert_eq!(trace.logs_installed, 1);
        assert_eq!(trace.logged_contradictions, 0);
        assert!(trace.work[4] > 0 && trace.work[4] < complete_trace.work[4]);
        assert_eq!(scratch.learned_rows(), 0);
        work.refund();
    }
    assert_eq!(quota.granted - quota.refunded, 7 + admitted);
    assert_eq!(cancellation.poll(), Err(Stop::Cancelled));
    let (_, retry) = close(
        &index,
        &owner,
        &mut region(2, &[(0, true), (1, true)]),
        &mut NarrowingScratch::default(),
    );
    assert_eq!(retry.conflict_explanations.certified, 1);
    assert_eq!(retry.work, complete.work);
}

fn used_sum_gap_theory() -> Theory {
    constructed_theory(6, |nodes| {
        let guards = nodes
            .push_threshold_family(
                &[2, 3, 4, 5],
                &[6, 7, 9, 10],
                &[11, 12],
                usize::MAX,
                usize::MAX,
            )
            .unwrap();
        let falsum = push(nodes, NodeView::False);
        let upper = push(nodes, NodeView::Implies(guards[1], falsum));
        vec![
            push(nodes, NodeView::Implies(0, guards[0])),
            push(nodes, NodeView::Implies(1, upper)),
        ]
    })
}

#[test]
fn used_possible_sum_refutation_retains_both_interval_inputs() {
    // p requires sum >= 11; q requires sum < 12. Each input alone has a model.
    // Ordinary bounds and every complement lattice admit 11. The companion
    // direct Logged test checks that the actual possible-sum hook supplies the
    // contradictory cone, instead of inferring that route from an allocation.
    let theory = used_sum_gap_theory();
    for mask in 0..64 {
        let sum: u64 = [6, 7, 9, 10]
            .iter()
            .enumerate()
            .filter(|&(position, _)| mask & (1 << (position + 2)) != 0)
            .map(|(_, weight)| *weight)
            .sum();
        let expected = (mask & 1 == 0 || sum >= 11) && (mask & 2 == 0 || sum < 12);
        assert_eq!(model(&theory, mask), expected);
        assert!(!(mask & 3 == 3 && expected));
    }
    assert!(model(&theory, 0b00_1101));
    assert!(model(&theory, 0b00_0010));
    capture_essential_row(&theory, &[(0, true), (1, true)], &[(0, true), (1, true)]);
}

#[test]
fn used_replay_ignores_poisoned_support_cursors() {
    use crate::regions::support::Progress;
    let theory = incompatible_pair(2);
    let index = Narrower::new(&theory);
    let owner = LearningOwner::theory(&theory, limits(ConflictCore::Used));
    let mut baseline = None;
    for progress in [
        Progress::Vacant,
        Progress::Small(vec![[u16::MAX; 2]; 2]),
        Progress::Medium(vec![[u32::MAX; 2]; 2]),
        Progress::Wide(vec![[usize::MAX; 2]; 2]),
    ] {
        let saved = progress.clone();
        let bytes = progress.allocated_bytes();
        let mut knowledge = index.knowledge();
        *super::compact_mut(&mut knowledge).support_progress = progress;
        let mut scratch = NarrowingScratch::default();
        super::super::used_capture::take_trace();
        let attempt = index.narrow_known(
            OriginalSubject::carrier(&owner, None),
            &mut region(2, &[(0, true), (1, true)]),
            &mut knowledge,
            &mut scratch,
            RegionLimits::default(),
            &Cancellation::default(),
        );
        let trace = super::super::used_capture::take_trace();
        assert_eq!(attempt.result, Ok(Narrowing::Inconsistent));
        assert_eq!(attempt.statistics.conflict_explanations.certified, 1);
        assert_eq!(trace.cheap_contradictions, 1);
        assert_eq!(trace.logs_installed, 1);
        assert_eq!(trace.logged_contradictions, 1);
        assert!(trace.work[0] > 0 && trace.work[3] > 0);
        assert_eq!(super::compact(&knowledge).support_progress, saved);
        assert_eq!(
            super::compact(&knowledge)
                .support_progress
                .allocated_bytes(),
            bytes
        );
        essential_row(&mut scratch, 2, &[(0, true), (1, true)]);
        // Both complete resets retain these unreachable cursors. All seven
        // actual phase receipts and the entire narrowing receipt are equal to
        // Vacant, rather than merely fitting a larger allowance. Previously
        // two rows * two cells * two resets added eight visits to this path.
        let observed = (trace, attempt.statistics.work);
        assert_eq!(observed, *baseline.get_or_insert(observed));
    }
}

fn primed_implication_row() -> (Theory, Narrower, LearningOwner, NarrowingScratch) {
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
    let index = Narrower::new(&theory);
    let owner = LearningOwner::theory(&theory, limits(ConflictCore::Used));
    let mut scratch = NarrowingScratch::default();
    let (verdict, counts) = close(
        &index,
        &owner,
        &mut region(4, &[(0, true), (1, false)]),
        &mut scratch,
    );
    assert_eq!(verdict, Narrowing::Inconsistent);
    assert_eq!(counts.conflict_explanations.certified, 1);
    assert_eq!(scratch.learned_rows(), 1);
    (theory, index, owner, scratch)
}

/// A -> B under all 3^4 partial inputs, including every irrelevant decision.
fn original_implication_row(scratch: &mut NarrowingScratch) {
    let ledger = scratch.learning.current();
    assert_eq!(ledger.output_count(0), 1);
    let mut work = Meter::local(u64::MAX);
    for code in 0..81 {
        let mut remaining = code;
        let mut input = PartialInterpretation::new(4);
        for atom in 0..4 {
            match remaining % 3 {
                1 => assert!(input.assign(atom, true)),
                2 => assert!(input.assign(atom, false)),
                _ => (),
            }
            remaining /= 3;
        }
        let expected = match (input.value(0), input.value(1)) {
            (Some(true), _) => Deduction::ForceOutputs,
            (None, Some(false)) => Deduction::Require {
                atom: 0,
                value: false,
            },
            _ => Deduction::None,
        };
        let (held, cut) = input.decision_words();
        assert_eq!(ledger.deduction(0, held, cut, &mut work).unwrap(), expected);
    }
    let input = region(4, &[(0, true), (1, false)]);
    let (held, cut) = input.decision_words();
    let mut cursor = OutputCursor::default();
    assert_eq!(
        ledger
            .next_publication_output(0, &mut cursor, held, cut, &mut work)
            .unwrap(),
        Some((1, true))
    );
    assert!(
        ledger
            .next_publication_output(0, &mut cursor, held, cut, &mut work)
            .unwrap()
            .is_none()
    );
}

fn poisoned_support(index: &Narrower) -> crate::Knowledge {
    let mut knowledge = index.knowledge();
    *super::compact_mut(&mut knowledge).support_progress =
        crate::regions::support::Progress::Wide(vec![[usize::MAX; 2]; 4]);
    knowledge
}

#[test]
fn reset_cancellation_preserves_the_old_row_and_fresh_retry() {
    let (theory, index, owner, mut scratch) = primed_implication_row();
    for mask in 0..16 {
        let expected = (mask & 1 == 0 || mask & 2 != 0) && (mask & 4 == 0 || mask & 8 != 0);
        assert_eq!(model(&theory, mask), expected);
    }
    super::super::used_capture::take_trace();
    let complete = index.narrow_known(
        OriginalSubject::carrier(&owner, None),
        &mut region(4, &[(2, true), (3, false)]),
        &mut poisoned_support(&index),
        &mut scratch,
        RegionLimits::default(),
        &Cancellation::default(),
    );
    let trace = super::super::used_capture::take_trace();
    assert_eq!(complete.result, Ok(Narrowing::Inconsistent));
    assert_eq!(complete.statistics.conflict_explanations.certified, 1);
    assert_eq!(scratch.learned_rows(), 2);
    original_implication_row(&mut scratch);
    // The successful trace selects boundaries only. The one-permit quota
    // independently fixes every failing run's expected admitted debit.
    let capture_start = complete.statistics.work - trace.work.iter().sum::<u64>();
    let mut prefixes = vec![0, complete.statistics.work - 1];
    for phase in [0, 3] {
        let start = capture_start + trace.work[..phase].iter().sum::<u64>();
        let end = start + trace.work[phase];
        assert!(end > start);
        prefixes.extend([start, start + trace.work[phase] / 2, end - 1, end]);
    }
    prefixes.sort_unstable();
    prefixes.dedup();
    for admitted in prefixes {
        let (_, index, owner, mut scratch) = primed_implication_row();
        let retained = scratch.learning.current().retained_bytes();
        let mut knowledge = poisoned_support(&index);
        let saved = super::compact(&knowledge).support_progress.clone();
        let cancellation = Cancellation::default();
        let mut quota = CancelAt {
            cancellation: cancellation.clone(),
            at: 7 + admitted,
            granted: 0,
            refunded: 0,
        };
        let mut work = Meter::reserved(&mut quota);
        for _ in 0..7 {
            work.tick().unwrap();
        }
        let attempt = index.narrow_known_reserved(
            OriginalSubject::carrier(&owner, None),
            &mut region(4, &[(2, true), (3, false)]),
            &mut knowledge,
            &mut scratch,
            &cancellation,
            &mut work,
        );
        assert_eq!(attempt.result, Err(Failure::Refused(Stop::Cancelled)));
        assert_eq!(attempt.statistics.work, admitted);
        assert_eq!(work.charged(), 7 + admitted);
        assert_eq!(super::compact(&knowledge).support_progress, saved);
        assert_eq!(scratch.learned_rows(), 1);
        assert_eq!(scratch.learning.current().retained_bytes(), retained);
        original_implication_row(&mut scratch);
        work.refund();
        assert_eq!(quota.granted - quota.refunded, 7 + admitted);
        assert_eq!(cancellation.poll(), Err(Stop::Cancelled));
        // The interrupted Known is discarded, as the public contract requires.
        // The same scratch/ledger accepts a fresh original knowledge instead.
        let retry = index.narrow_known(
            OriginalSubject::carrier(&owner, None),
            &mut region(4, &[(2, true), (3, false)]),
            &mut poisoned_support(&index),
            &mut scratch,
            RegionLimits::default(),
            &Cancellation::default(),
        );
        assert_eq!(retry.result, Ok(Narrowing::Inconsistent));
        assert_eq!(retry.statistics.conflict_explanations.certified, 1);
        assert_eq!(scratch.learned_rows(), 2);
        original_implication_row(&mut scratch);
    }
}

fn capture_with_learned_queue(empty_capacity: bool) -> [u64; 7] {
    // a -> x and b -> not x force a new atom before the conflict. Neither
    // single input is contradictory; the exact retained core must be a,b.
    let theory = theory(
        3,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::falsum(),
            Node::implies(2, 3),
            Node::implies(0, 2),
            Node::implies(1, 4),
        ],
        vec![5, 6],
    );
    assert!(model(&theory, 0b101));
    assert!(model(&theory, 0b010));
    let index = Narrower::new(&theory);
    let mut knowledge = index.knowledge();
    let mut scratch = NarrowingScratch::default();
    let mut input = region(3, &[(0, true), (1, true)]);
    let off = LearningOwner::theory(&theory, limits(ConflictCore::Off));
    // Populate only the ordinary reusable closure buffers before the actual
    // capture. This warmup cannot install a conflict row.
    let attempt = index.narrow_known(
        OriginalSubject::carrier(&off, None),
        &mut input,
        &mut knowledge,
        &mut scratch,
        RegionLimits::default(),
        &Cancellation::default(),
    );
    assert_eq!(attempt.result.unwrap(), Narrowing::Inconsistent);
    assert_eq!(scratch.learned_rows(), 0);
    assert!(scratch.common.learned.capacity() > 0);
    scratch.common.learned.clear();
    if empty_capacity {
        scratch.common.learned = Vec::new();
    }
    let capacity = scratch.common.learned.capacity();
    let owner = LearningOwner::theory(&theory, limits(ConflictCore::Used));
    scratch.learning.current().prepare(&owner);
    let crate::regions::Width::Compact16(known) = &mut knowledge.width else {
        panic!("the small fixture uses compact counters");
    };
    crate::regions::used_capture::take_trace();
    let mut statistics = NarrowingStatistics::default();
    let mut work = Meter::local(u64::MAX);
    index
        .capture_used(
            &theory,
            &input,
            known,
            &mut scratch,
            &mut work,
            &mut statistics,
        )
        .unwrap();
    let trace = crate::regions::used_capture::take_trace();
    assert_eq!((trace.cheap_completed, trace.cheap_contradictions), (1, 1));
    assert_eq!((trace.logs_installed, trace.logged_contradictions), (1, 1));
    assert_eq!(trace.work.iter().sum::<u64>(), work.charged());
    assert_eq!(statistics.conflict_explanations.attempts, 1);
    assert_eq!(statistics.conflict_explanations.certified, 1);
    assert_eq!(statistics.conflict_explanations.declined, 0);
    assert_eq!(scratch.common.learned, [] as [usize; 0]);
    assert_eq!(scratch.common.learned.capacity(), capacity);
    essential_row(&mut scratch, 3, &[(0, true), (1, true)]);
    trace.work
}

#[test]
fn used_replays_need_no_learned_atom_publication_capacity() {
    // Capacity changes neither replay nor exact phase receipts: a Used replay
    // never publishes a learned atom, so the publication queue's capacity is
    // never read.
    assert_eq!(
        capture_with_learned_queue(true),
        capture_with_learned_queue(false)
    );
}

#[test]
fn full_narrowing_still_publishes_new_atom_decisions() {
    let theory = theory(
        2,
        vec![Node::atom(0), Node::atom(1), Node::implies(0, 1)],
        vec![2],
    );
    let index = Narrower::new(&theory);
    let owner = LearningOwner::theory(&theory, limits(ConflictCore::Full));
    let mut input = region(2, &[(0, true)]);
    let mut scratch = NarrowingScratch::default();
    assert!(input.is_undefined(1));
    let (verdict, counts) = close(&index, &owner, &mut input, &mut scratch);
    assert_eq!(verdict, Narrowing::Fixed { changed: true });
    assert_eq!(input.decision_words().0[0] & 3, 3);
    assert_eq!(counts.held, 1);
    assert_eq!(counts.cut, 0);
    assert_eq!(scratch.common.learned, [] as [usize; 0]);
    assert!(scratch.common.learned.capacity() > 0);
    assert_eq!(counts.conflict_explanations.attempts, 0);
}

/// Decisions d, e, a, b, c (atoms 0 to 4) all held. `a and b and c -> x`
/// forces x with a three-literal cone; `d and e -> false` refutes the region
/// with a two-literal one. The replay meets x's wider cone first.
fn wide_intermediate_narrow_conflict() -> (Theory, PartialInterpretation) {
    let theory = theory(
        6,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::atom(3),
            Node::atom(4),
            Node::atom(5),
            Node::and_pair([2, 3]),
            Node::and_pair([6, 4]),
            Node::implies(7, 5),
            Node::and_pair([0, 1]),
            Node::falsum(),
            Node::implies(9, 10),
        ],
        vec![8, 11],
    );
    let held = region(6, &[(0, true), (1, true), (2, true), (3, true), (4, true)]);
    (theory, held)
}

#[test]
fn a_narrow_conflict_is_kept_past_a_wider_intermediate_cone() {
    let (theory, mut input) = wide_intermediate_narrow_conflict();
    assert!(!model(&theory, 0b01_1111));
    let index = Narrower::new(&theory);
    // One condition plus the output: x's three-literal cone is too wide.
    let owner = LearningOwner::theory(
        &theory,
        LearningLimits {
            conflict_conditions: 1,
            ..limits(ConflictCore::Used)
        },
    );
    let mut scratch = NarrowingScratch::default();
    let (verdict, counts) = close(&index, &owner, &mut input, &mut scratch);
    assert_eq!(verdict, Narrowing::Inconsistent);
    assert_eq!(counts.conflict_explanations.attempts, 1);
    assert_eq!(counts.conflict_explanations.certified, 1);
    essential_row(&mut scratch, 6, &[(0, true), (1, true)]);
}

mod ranking;
mod neutral;
