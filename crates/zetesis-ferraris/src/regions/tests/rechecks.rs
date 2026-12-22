//! A support recheck is queued at most once until it runs, and a support that
//! falls after an atom's recheck has it rechecked again.

use crate::test_support::theory;
use zetesis_algebra::{Cancellation, Stop};

use super::super::{Meter, NarrowingState, Step, support::Progress};

use crate::{
    AdmissionLimits, Narrower, Narrowing, NarrowingScratch, NarrowingStatistics, Node,
    OriginalSubject, PartialInterpretation, Producers, RegionLimits, Theory,
};

/// Atom 0 with one producer per body atom `1..=bodies`, `a ← b_i`, each body
/// a free choice `{b_i}`, written `b_i ∨ ¬b_i`.
fn shared_head(bodies: usize) -> Theory {
    let mut nodes: Vec<Node> = (0..=bodies).map(Node::atom).collect();
    nodes.push(Node::falsum());
    let falsum = nodes.len() - 1;
    let mut roots = Vec::new();
    for body in 1..=bodies {
        nodes.push(Node::implies(body, 0));
        roots.push(nodes.len() - 1);
        nodes.push(Node::implies(body, falsum));
        nodes.push(Node::or_pair([body, nodes.len() - 1]));
        roots.push(nodes.len() - 1);
    }
    Theory::new(
        bodies + 1,
        crate::FormulaParts::new(nodes, vec![]).unwrap(),
        roots,
        AdmissionLimits::default(),
    )
    .unwrap()
}

fn producers(theory: &Theory) -> Producers {
    super::super::producers(theory, RegionLimits::default(), &Cancellation::default())
        .unwrap()
        .producers
        .expect("every root is a rule of the support fragment")
}

fn narrow(
    theory: &Theory,
    producers: &Producers,
    narrower: &Narrower,
    region: &mut PartialInterpretation,
    knowledge: &mut crate::Knowledge,
    scratch: &mut NarrowingScratch,
) -> (Narrowing, NarrowingStatistics) {
    let attempt = narrower.narrow_known(
        OriginalSubject::new(theory, Some(producers)),
        region,
        knowledge,
        scratch,
        RegionLimits::default(),
        &Cancellation::default(),
    );
    (attempt.result.unwrap(), attempt.statistics)
}

/// The work of narrowing a held head with `bodies` producers, all but two of
/// whose bodies fail: each failure queues the head's recheck, which reads
/// every producer before reaching its two surviving witnesses.
fn held_head_work(bodies: usize) -> u64 {
    let theory = shared_head(bodies);
    let producers = producers(&theory);
    let narrower = Narrower::new(&theory);
    let mut region = PartialInterpretation::new(theory.atom_count());
    region.assign(0, true);
    // Keep the surviving witnesses last so each recheck needs the full scan.
    for body in 1..=bodies - 2 {
        region.assign(body, false);
    }
    let (narrowing, statistics) = narrow(
        &theory,
        &producers,
        &narrower,
        &mut region,
        &mut narrower.knowledge(),
        &mut NarrowingScratch::default(),
    );
    assert_eq!(narrowing, Narrowing::Fixed { changed: false });
    statistics.work
}

#[test]
fn a_repeatedly_queued_recheck_runs_once() {
    // One recheck per failed body makes the work quadratic in the bodies
    // (doubling them multiplies it by about 3.4 here); queued once, the
    // head's rechecks keep it linear.
    let (small, large) = (held_head_work(20), held_head_work(40));
    assert!(
        large * 2 < small * 5,
        "work {small} at 20 bodies, {large} at 40"
    );
}

#[test]
fn a_support_that_falls_after_a_recheck_is_rechecked() {
    let theory = shared_head(2);
    let producers = producers(&theory);
    let narrower = Narrower::new(&theory);
    let mut scratch = NarrowingScratch::default();
    let mut knowledge = narrower.knowledge();
    let mut region = PartialInterpretation::new(theory.atom_count());
    // The first narrowing rechecks the head: two producers support it.
    narrow(
        &theory,
        &producers,
        &narrower,
        &mut region,
        &mut knowledge,
        &mut scratch,
    );
    assert_eq!(region.value(0), None);
    // Both bodies then fail, with the same scratch: the head loses its
    // support and must be rechecked again, and so cut.
    region.assign(1, false);
    region.assign(2, false);
    let (narrowing, _) = narrow(
        &theory,
        &producers,
        &narrower,
        &mut region,
        &mut knowledge,
        &mut scratch,
    );
    assert_eq!(narrowing, Narrowing::Fixed { changed: true });
    assert_eq!(region.value(0), Some(false));
}

/// Isolate one support reduction from the surrounding formula propagation.
/// Atom nodes in these fixtures have their atom's index. A refused scan must
/// preserve every learned flag and publish no pending propagation.
fn support_attempt<Q: zetesis_algebra::Quota<Error = Stop> + ?Sized>(
    theory: &Theory,
    held: &[usize],
    failed: &[usize],
    work: &mut Meter<'_, Q>,
) -> (Result<Step, Stop>, Vec<(usize, bool)>) {
    let index = Narrower::new(theory);
    let producers = producers(theory);
    let mut knowledge = index.knowledge();
    let mut lists = NarrowingScratch::default();
    lists.common.prepare(theory.atom_count());
    let mut closure = NarrowingState::<_, zetesis_algebra::AnswerSetsSought> {
        hooks: crate::regions::reason_hooks::NoLog,
        known: super::compact_mut(&mut knowledge),
        lists: &mut lists.common,
        learning: &mut lists.learning,
    };
    // These tests measure only producer reads. Prepare empty positions outside
    // that receipt; support::tests separately checks charged initialization and
    // refusal before publication. Every fixture's complete population fits u16.
    let positions = vec![[0; 2]; theory.atom_count()];
    *closure.known.support_progress = Progress::Small(positions);
    for &atom in held {
        assert!(matches!(
            closure
                .atom(&index, None, None, atom, true, &mut Meter::local(0))
                .unwrap(),
            Step::Changed
        ));
    }
    for &body in failed {
        assert!(matches!(closure.never(body), Step::Changed));
    }
    closure.lists.nodes.clear();
    closure.lists.learned.clear();
    let before = [
        closure.known.sure.to_vec(),
        closure.known.never.to_vec(),
        closure.known.atom_sure.to_vec(),
        closure.known.atom_never.to_vec(),
    ];
    let result = closure
        .recheck(&index, &producers, 0, work)
        .map_err(zetesis_algebra::Failure::into_stop);
    if result.is_err() {
        assert_eq!(&*closure.known.sure, before[0].as_slice());
        assert_eq!(&*closure.known.never, before[1].as_slice());
        assert_eq!(&*closure.known.atom_sure, before[2].as_slice());
        assert_eq!(&*closure.known.atom_never, before[3].as_slice());
        assert_eq!(closure.lists.nodes, [] as [(usize, bool); 0]);
        assert_eq!(closure.lists.learned, [] as [usize; 0]);
        assert_eq!(closure.lists.heads, [] as [usize; 0]);
        assert!(closure.lists.pending.iter().all(|word| *word == 0));
    }
    (result, std::mem::take(&mut closure.lists.nodes))
}

#[test]
fn an_open_head_stops_at_its_first_supporter() {
    let mut work = Meter::local(1);
    let (result, learned) = support_attempt(&shared_head(8), &[], &[], &mut work);
    assert!(matches!(result, Ok(Step::Unchanged)));
    assert_eq!(learned, [] as [(usize, bool); 0]);
    assert_eq!(work.charged(), 1);
}

#[test]
fn a_held_head_stops_at_its_second_supporter() {
    let mut work = Meter::local(2);
    let (result, learned) = support_attempt(&shared_head(8), &[0], &[], &mut work);
    assert!(matches!(result, Ok(Step::Unchanged)));
    assert_eq!(learned, [] as [(usize, bool); 0]);
    assert_eq!(work.charged(), 2);
}

#[test]
fn sole_support_requires_the_complete_scan() {
    let mut work = Meter::local(4);
    let (result, learned) = support_attempt(&shared_head(4), &[0], &[1, 2, 3], &mut work);
    assert!(matches!(result, Ok(Step::Changed)));
    assert_eq!(learned, [(4, true)]);
    assert_eq!(work.charged(), 4);
}

#[test]
fn an_unsupported_cut_requires_the_complete_scan() {
    let mut work = Meter::local(4);
    let (result, learned) = support_attempt(&shared_head(4), &[], &[1, 2, 3, 4], &mut work);
    assert!(matches!(result, Ok(Step::Changed)));
    assert_eq!(learned, [(0, false)]);
    assert_eq!(work.charged(), 4);
}

#[test]
fn a_held_unsupported_head_refutes_the_region() {
    let mut work = Meter::local(4);
    let (result, learned) = support_attempt(&shared_head(4), &[0], &[1, 2, 3, 4], &mut work);
    assert!(matches!(result, Ok(Step::Contradiction)));
    assert_eq!(learned, [] as [(usize, bool); 0]);
    assert_eq!(work.charged(), 4);
}

#[test]
fn duplicate_producers_remain_distinct_supporters() {
    let theory = theory(
        2,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::implies(1, 0),
            Node::implies(1, 0),
        ],
        vec![2, 3],
    );
    let mut work = Meter::local(2);
    let (result, learned) = support_attempt(&theory, &[0], &[], &mut work);
    assert!(matches!(result, Ok(Step::Unchanged)));
    assert_eq!(learned, [] as [(usize, bool); 0]);
    assert_eq!(work.charged(), 2);
}

#[test]
fn a_competing_head_cannot_supply_support() {
    // c -> (a or b), d -> a: held b blocks the first producer of held a.
    let theory = theory(
        4,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::atom(3),
            Node::or_pair([0, 1]),
            Node::implies(2, 4),
            Node::implies(3, 0),
        ],
        vec![5, 6],
    );
    let mut work = Meter::local(2);
    let (result, learned) = support_attempt(&theory, &[0, 1], &[], &mut work);
    assert!(matches!(result, Ok(Step::Changed)));
    assert_eq!(learned, [(3, true)]);
    assert_eq!(work.charged(), 2);
}

#[test]
fn choice_support_prevents_a_spurious_sole_body() {
    // {a}, b -> a: the bodyless choice and ordinary rule both support a.
    let theory = theory(
        2,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::falsum(),
            Node::implies(0, 2),
            Node::or_pair([0, 3]),
            Node::implies(1, 0),
        ],
        vec![4, 5],
    );
    let mut work = Meter::local(2);
    let (result, learned) = support_attempt(&theory, &[0], &[], &mut work);
    assert!(matches!(result, Ok(Step::Unchanged)));
    assert_eq!(learned, [] as [(usize, bool); 0]);
    assert_eq!(work.charged(), 2);
}

#[test]
fn a_bodyless_sole_support_forces_no_body() {
    let theory = theory(
        2,
        vec![Node::atom(0), Node::atom(1), Node::implies(1, 0)],
        vec![0, 2],
    );
    let mut work = Meter::local(2);
    let (result, learned) = support_attempt(&theory, &[0], &[1], &mut work);
    assert!(matches!(result, Ok(Step::Unchanged)));
    assert_eq!(learned, [] as [(usize, bool); 0]);
    assert_eq!(work.charged(), 2);
}

#[test]
fn a_newly_held_head_rechecks_its_sole_support() {
    let theory = shared_head(3);
    let producers = producers(&theory);
    let narrower = Narrower::new(&theory);
    let mut region = PartialInterpretation::new(theory.atom_count());
    let mut knowledge = narrower.knowledge();
    let mut scratch = NarrowingScratch::default();
    region.assign(1, false);
    region.assign(2, false);
    narrow(
        &theory,
        &producers,
        &narrower,
        &mut region,
        &mut knowledge,
        &mut scratch,
    );
    assert_eq!(region.value(0), None);
    assert_eq!(region.value(3), None);
    region.assign(0, true);
    narrow(
        &theory,
        &producers,
        &narrower,
        &mut region,
        &mut knowledge,
        &mut scratch,
    );
    assert_eq!(region.value(3), Some(true));
}

#[test]
fn later_support_withdrawal_forces_the_remaining_body() {
    let theory = shared_head(3);
    let producers = producers(&theory);
    let narrower = Narrower::new(&theory);
    let mut region = PartialInterpretation::new(theory.atom_count());
    let mut knowledge = narrower.knowledge();
    let mut scratch = NarrowingScratch::default();
    region.assign(0, true);
    narrow(
        &theory,
        &producers,
        &narrower,
        &mut region,
        &mut knowledge,
        &mut scratch,
    );
    assert_eq!(region.value(3), None);
    region.assign(1, false);
    region.assign(2, false);
    narrow(
        &theory,
        &producers,
        &narrower,
        &mut region,
        &mut knowledge,
        &mut scratch,
    );
    assert_eq!(region.value(3), Some(true));
}

#[test]
fn a_new_competing_head_rechecks_remaining_support() {
    // a or b; c -> a; {b}; {c}. Initially held a has two possible
    // producers. Holding b withdraws the disjunctive support and forces c.
    let theory = theory(
        3,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::falsum(),
            Node::or_pair([0, 1]),
            Node::implies(2, 0),
            Node::implies(1, 3),
            Node::or_pair([1, 6]),
            Node::implies(2, 3),
            Node::or_pair([2, 8]),
        ],
        vec![4, 5, 7, 9],
    );
    let producers = producers(&theory);
    let narrower = Narrower::new(&theory);
    let mut region = PartialInterpretation::new(theory.atom_count());
    let mut knowledge = narrower.knowledge();
    let mut scratch = NarrowingScratch::default();
    region.assign(0, true);
    narrow(
        &theory,
        &producers,
        &narrower,
        &mut region,
        &mut knowledge,
        &mut scratch,
    );
    assert_eq!(region.value(1), None);
    assert_eq!(region.value(2), None);
    region.assign(1, true);
    narrow(
        &theory,
        &producers,
        &narrower,
        &mut region,
        &mut knowledge,
        &mut scratch,
    );
    assert_eq!(region.value(2), Some(true));
}

#[test]
fn support_refusal_retains_the_exact_charged_prefix() {
    let theory = shared_head(4);
    let cases: &[(&[usize], &[usize], u64)] = &[
        (&[], &[], 1),
        (&[0], &[], 2),
        (&[], &[1, 2, 3], 4),
        (&[0], &[1, 2, 3], 4),
        (&[], &[1, 2, 3, 4], 4),
    ];
    for &(held, failed, needed) in cases {
        for limit in 0..=needed {
            let mut work = Meter::local(limit);
            let (result, _) = support_attempt(&theory, held, failed, &mut work);
            assert_eq!(work.charged(), limit);
            if limit == needed {
                assert!(result.is_ok());
            } else {
                assert!(matches!(result, Err(Stop::WorkLimit)));
            }
        }
    }
}

struct SupportQuota {
    remaining: u64,
    batch: u64,
    failure: Stop,
    refunded: u64,
}

impl zetesis_algebra::Quota for SupportQuota {
    type Error = Stop;
    fn reserve(&mut self, wanted: u64) -> Result<u64, Stop> {
        if self.remaining == 0 {
            return Err(self.failure);
        }
        let granted = wanted.min(self.batch).min(self.remaining);
        self.remaining -= granted;
        Ok(granted)
    }

    fn refund(&mut self, unspent: u64) {
        self.refunded += unspent;
    }
}

#[test]
fn support_quota_stops_before_the_next_producer() {
    let theory = shared_head(4);
    for failure in [Stop::Cancelled, Stop::Deadline] {
        for permitted in 0..4 {
            let mut quota = SupportQuota {
                remaining: permitted,
                batch: 1,
                failure,
                refunded: 0,
            };
            let mut work = Meter::reserved(&mut quota);
            let (result, _) = support_attempt(&theory, &[0], &[1, 2, 3], &mut work);
            assert!(matches!(result, Err(stop) if stop == failure));
            assert_eq!(work.charged(), permitted);
            work.refund();
            assert_eq!(quota.remaining, 0);
            assert_eq!(quota.refunded, 0);
        }
    }
}

#[test]
fn support_saturation_refunds_unvisited_permits() {
    let theory = shared_head(8);
    for held in [&[][..], &[0][..]] {
        let mut quota = SupportQuota {
            remaining: 64,
            batch: 64,
            failure: Stop::WorkLimit,
            refunded: 0,
        };
        let mut work = Meter::reserved(&mut quota);
        let (result, learned) = support_attempt(&theory, held, &[], &mut work);
        assert!(matches!(result, Ok(Step::Unchanged)));
        assert_eq!(learned, [] as [(usize, bool); 0]);
        let spent = work.charged();
        work.refund();
        assert_eq!(quota.refunded, 64 - spent);
        assert_eq!(quota.remaining, 0);
    }
}

#[test]
fn sibling_support_prefixes_never_cross_branches() {
    let theory = shared_head(4);
    let producers = producers(&theory);
    let narrower = Narrower::new(&theory);
    let mut region = PartialInterpretation::new(theory.atom_count());
    let mut parent = narrower.knowledge();
    let mut scratch = NarrowingScratch::default();
    region.assign(0, true);
    region.assign(1, false);
    narrow(
        &theory,
        &producers,
        &narrower,
        &mut region,
        &mut parent,
        &mut scratch,
    );
    let original_progress = super::compact(&parent).support_progress.clone();
    assert!(matches!(original_progress, Progress::Small(_)));
    let mut child = parent.clone();
    let mut left = region.clone();
    left.assign(2, false);
    left.assign(3, false);
    narrow(
        &theory,
        &producers,
        &narrower,
        &mut left,
        &mut child,
        &mut scratch,
    );
    assert_eq!(left.value(4), Some(true));
    assert_eq!(super::compact(&parent).support_progress, original_progress);
    assert_ne!(super::compact(&child).support_progress, original_progress);

    // Restore the parent's truth and support authority before visiting the
    // sibling. Carrying the left child's skipped positions would cut held a.
    child.clone_from(&parent);
    assert_eq!(super::compact(&child).support_progress, original_progress);
    let mut right = region.clone();
    right.assign(3, false);
    right.assign(4, false);
    narrow(
        &theory,
        &producers,
        &narrower,
        &mut right,
        &mut child,
        &mut scratch,
    );
    assert_eq!(right.value(2), Some(true));
    let mut fresh = region;
    fresh.assign(3, false);
    fresh.assign(4, false);
    narrow(
        &theory,
        &producers,
        &narrower,
        &mut fresh,
        &mut parent.clone(),
        &mut scratch,
    );
    for atom in 0..theory.atom_count() {
        assert_eq!(right.value(atom), fresh.value(atom));
    }
}

#[test]
fn retained_witnesses_recheck_competing_heads_and_choices() {
    // (a or b); c -> a; {a}. The first two witnesses are ordinary.
    // Holding b and cutting c withdraws both, leaving the choice of a.
    let theory = theory(
        3,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::falsum(),
            Node::or_pair([0, 1]),
            Node::implies(2, 0),
            Node::implies(0, 3),
            Node::or_pair([0, 6]),
            Node::implies(1, 3),
            Node::or_pair([1, 8]),
            Node::implies(2, 3),
            Node::or_pair([2, 10]),
        ],
        vec![4, 5, 7, 9, 11],
    );
    let producers = producers(&theory);
    let narrower = Narrower::new(&theory);
    let mut region = PartialInterpretation::new(theory.atom_count());
    let mut knowledge = narrower.knowledge();
    let mut scratch = NarrowingScratch::default();
    region.assign(0, true);
    narrow(
        &theory,
        &producers,
        &narrower,
        &mut region,
        &mut knowledge,
        &mut scratch,
    );
    assert!(matches!(
        super::compact(&knowledge).support_progress,
        Progress::Small(_)
    ));
    assert_eq!(region.value(1), None);
    assert_eq!(region.value(2), None);
    region.assign(1, true);
    region.assign(2, false);
    let (outcome, _) = narrow(
        &theory,
        &producers,
        &narrower,
        &mut region,
        &mut knowledge,
        &mut scratch,
    );
    assert!(matches!(outcome, Narrowing::Fixed { .. }));
    assert_eq!(region.value(0), Some(true));
    assert_eq!(region.value(1), Some(true));
    assert_eq!(region.value(2), Some(false));
    let Progress::Small(rows) = &super::compact(&knowledge).support_progress else {
        unreachable!();
    };
    assert_eq!(rows[0], [2, 3], "only the choice remains possible");
}
