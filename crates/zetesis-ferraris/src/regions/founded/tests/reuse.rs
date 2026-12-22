//! Only successfully closed inherited knowledge can omit a foundation pass.

use super::*;
use crate::regions::Width;
use crate::{Knowledge, NarrowingStatistics};
use std::collections::BTreeSet;

mod cyclic;
mod output;
mod projection;
mod subjects;

struct Program {
    owner: Theory,
    learning: crate::LearningOwner,
    index: Narrower,
    producers: Producers,
}

impl Program {
    fn new(owner: Theory) -> Self {
        Self {
            index: Narrower::new(&owner),
            producers: producers(&owner),
            learning: crate::test_support::learning(&owner),
            owner,
        }
    }

    fn attempt(
        &self,
        region: &mut PartialInterpretation,
        knowledge: &mut Knowledge,
        scratch: &mut NarrowingScratch,
        quota: &mut dyn zetesis_algebra::Quota<Error = Stop>,
    ) -> NarrowingAttempt {
        crate::test_support::stop_narrowing(&self.index.propagate_known_reserved(
            OriginalSubject::carrier(&self.learning, Some(&self.producers)),
            region,
            knowledge,
            scratch,
            &Cancellation::default(),
            &mut zetesis_algebra::Meter::reserved(quota),
        ))
    }

    fn close(
        &self,
        region: &mut PartialInterpretation,
        knowledge: &mut Knowledge,
        scratch: &mut NarrowingScratch,
    ) -> (Narrowing, NarrowingStatistics) {
        let attempt = self.attempt(region, knowledge, scratch, &mut Allowance(u64::MAX));
        (attempt.result.unwrap(), attempt.statistics)
    }

    fn closed(&self) -> (PartialInterpretation, Knowledge, NarrowingScratch) {
        let mut region = PartialInterpretation::new(self.owner.atom_count());
        let mut knowledge = self.index.knowledge();
        let mut scratch = NarrowingScratch::default();
        assert!(matches!(
            self.close(&mut region, &mut knowledge, &mut scratch).0,
            Narrowing::Fixed { .. }
        ));
        assert!(completed(&knowledge));
        (region, knowledge, scratch)
    }

    fn candidates(&self, force_recomputation: bool) -> (BTreeSet<usize>, usize) {
        let mut pending = vec![(
            PartialInterpretation::new(self.owner.atom_count()),
            self.index.knowledge(),
        )];
        let mut scratch = NarrowingScratch::default();
        let mut candidates = BTreeSet::new();
        while let Some((mut region, mut knowledge)) = pending.pop() {
            if force_recomputation {
                invalidate(&mut knowledge);
            }
            if self.close(&mut region, &mut knowledge, &mut scratch).0 == Narrowing::Inconsistent {
                continue;
            }
            let open = region.open().next();
            if let Some(atom) = open {
                let (cut, held) = region.choose(atom);
                pending.push((cut, knowledge.clone()));
                pending.push((held, knowledge));
            } else {
                let mask = (0..self.owner.atom_count())
                    .filter(|&atom| region.is_true(atom))
                    .fold(0, |mask, atom| mask | (1 << atom));
                assert!(candidates.insert(mask));
            }
        }
        (candidates, scratch.common.founded.passes)
    }
}

fn completed(knowledge: &Knowledge) -> bool {
    match &knowledge.width {
        Width::Compact16(known) => known.founded_closed,
        Width::Compact32(known) => known.founded_closed,
        Width::Native(known) => known.founded_closed,
    }
}

fn invalidate(knowledge: &mut Knowledge) {
    match &mut knowledge.width {
        Width::Compact16(known) => known.founded_closed = false,
        Width::Compact32(known) => known.founded_closed = false,
        Width::Native(known) => known.founded_closed = false,
    }
}

/// a or b; a <- b; b <- a. Holding an atom learns only true nodes.
fn seeded_cycle() -> Theory {
    theory(
        2,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::or_pair([0, 1]),
            Node::implies(0, 1),
            Node::implies(1, 0),
        ],
        vec![2, 3, 4],
    )
}

/// {c}; a <- b; b <- a; a <- not c. Holding c falsifies the only
/// external body but cuts no atom until possible-foundedness runs again.
fn negative_seed() -> Theory {
    theory(
        3,
        vec![
            Node::atom(0),
            Node::atom(1),
            Node::atom(2),
            Node::falsum(),
            Node::implies(2, 3),
            Node::or_pair([2, 4]),
            Node::implies(1, 0),
            Node::implies(0, 1),
            Node::implies(4, 0),
        ],
        vec![5, 6, 7, 8],
    )
}

#[test]
fn unchanged_knowledge_omits_repeated_passes() {
    let program = Program::new(seeded_cycle());
    let (mut region, mut knowledge, mut scratch) = program.closed();
    assert_eq!(scratch.common.founded.passes, 1);
    let bytes = knowledge.retained_bytes();
    for _ in 0..3 {
        let (result, statistics) = program.close(&mut region, &mut knowledge, &mut scratch);
        assert_eq!(result, Narrowing::Fixed { changed: false });
        assert_eq!(statistics.work, 0);
        assert_eq!(scratch.common.founded.passes, 1);
    }
    let mut child = region;
    assert!(child.assign(0, true));
    let mut inherited = knowledge.clone();
    let mut other_worker = NarrowingScratch::default();
    program.close(&mut child, &mut inherited, &mut other_worker);
    assert!(child.is_true(0) && child.is_true(1));
    assert_eq!(other_worker.common.founded.passes, 0);
    assert_eq!(other_worker.common.founded.retained_bytes(), 0);
    assert_eq!(inherited.retained_bytes(), bytes);
}

#[test]
fn a_held_atom_can_invalidate_completed_foundation() {
    let program = Program::new(negative_seed());
    let (mut child, mut knowledge, mut scratch) = program.closed();
    assert_eq!(scratch.common.founded.passes, 1);
    assert!(child.assign(2, true));
    let (result, _) = program.close(&mut child, &mut knowledge, &mut scratch);
    assert_eq!(result, Narrowing::Fixed { changed: true });
    assert!(child.is_false(0) && child.is_false(1) && child.is_true(2));
    // The first changed pass cuts the cycle; a second pass completes after
    // ordinary propagation incorporates those cuts and their false nodes.
    assert_eq!(scratch.common.founded.passes, 3);
    assert!(completed(&knowledge));
}

#[test]
fn recycled_siblings_receive_only_parent_authority() {
    let program = Program::new(negative_seed());
    let (parent, knowledge, mut scratch) = program.closed();
    let mut recycled = knowledge.clone();
    for held in [true, false, true] {
        let mut child = parent.clone();
        if held {
            child.assign(2, true);
        } else {
            child.assign(2, false);
        }
        recycled.clone_from(&knowledge);
        let before = scratch.common.founded.passes;
        program.close(&mut child, &mut recycled, &mut scratch);
        if held {
            assert!(scratch.common.founded.passes > before);
        } else {
            assert_eq!(scratch.common.founded.passes, before);
        }
        assert_eq!(child.value(0), Some(!held));
        assert_eq!(child.value(1), Some(!held));
        assert_eq!(child.value(2), Some(held));
        assert!(completed(&knowledge) && completed(&recycled));
    }
}

#[test]
fn foreign_worker_scratch_supplies_no_completion() {
    let first = Program::new(seeded_cycle());
    let (mut first_region, first_known, mut scratch) = first.closed();
    let second = Program::new(cycle());
    let mut second_region = PartialInterpretation::new(2);
    let mut recycled = first_known.clone();
    recycled.clone_from(&second.index.knowledge());
    assert!(!completed(&recycled));
    let before = scratch.common.founded.passes;
    second.close(&mut second_region, &mut recycled, &mut scratch);
    assert!(second_region.is_false(0) && second_region.is_false(1));
    assert_eq!(scratch.common.founded.passes, before + 2);
    assert!(
        scratch
            .common
            .founded
            .owner
            .as_ref()
            .unwrap()
            .same_instance(&second.owner)
    );
    // Restoring the first subject's inherited knowledge needs no support
    // values from a worker whose last completed pass belonged to the second.
    recycled.clone_from(&first_known);
    first_region.assign(0, true);
    let before = scratch.common.founded.passes;
    first.close(&mut first_region, &mut recycled, &mut scratch);
    assert!(first_region.is_true(0) && first_region.is_true(1));
    assert_eq!(scratch.common.founded.passes, before);
    // The new narrowing discards foreign projection authority even though
    // inherited completion itself survives and needs no foundation pass.
    assert!(scratch.common.founded.owner.is_none());
}

#[test]
fn inherited_families_match_forced_recomputation() {
    let mut saved = 0;
    for owner in [seeded_cycle(), negative_seed(), projected_bodies(), cycle()] {
        let program = Program::new(owner);
        let (actual, passes) = program.candidates(false);
        let (reference, repeated) = program.candidates(true);
        assert_eq!(actual, reference);
        assert!(passes <= repeated);
        saved += repeated - passes;
        let expected: BTreeSet<_> = (0..1 << program.owner.atom_count())
            .filter(|&mask| accepted(&program.owner, mask))
            .collect();
        let answers: BTreeSet<_> = actual
            .into_iter()
            .filter(|&mask| accepted(&program.owner, mask))
            .collect();
        assert_eq!(answers, expected);
    }
    assert!(saved > 0, "the family comparison exercised an omitted pass");
}

struct RefuseAfter {
    remaining: u64,
    failure: Stop,
}

impl zetesis_algebra::Quota for RefuseAfter {
    type Error = Stop;
    fn reserve(&mut self, _wanted: u64) -> Result<u64, Stop> {
        if self.remaining == 0 {
            return Err(self.failure);
        }
        self.remaining -= 1;
        Ok(1)
    }

    fn refund(&mut self, unspent: u64) {
        self.remaining += unspent;
    }
}

#[test]
fn refused_passes_do_not_publish_completion() {
    let program = Program::new(negative_seed());
    let (parent, inherited, mut scratch) = program.closed();
    let mut expected = parent.clone();
    expected.assign(2, true);
    let mut expected_known = inherited.clone();
    let (expected_result, statistics) =
        program.close(&mut expected, &mut expected_known, &mut scratch);
    let mut interrupted_passes = 0;
    for failure in [Stop::WorkLimit, Stop::Cancelled, Stop::Deadline] {
        for ceiling in 0..statistics.work {
            let (_, _, mut scratch) = program.closed();
            let before = scratch.common.founded.passes;
            let mut input = parent.clone();
            input.assign(2, true);
            let mut partial = inherited.clone();
            let attempt = program.attempt(
                &mut input,
                &mut partial,
                &mut scratch,
                &mut RefuseAfter {
                    remaining: ceiling,
                    failure,
                },
            );
            assert_eq!(attempt.result, Err(failure));
            assert_eq!(attempt.statistics.work, ceiling);
            if scratch.common.founded.passes > before {
                assert!(!completed(&partial));
                interrupted_passes += 1;
            }
            // Failed knowledge is discarded. Scratch retains capacity only;
            // a complete retry starts from the parent's successful knowledge.
            let mut retry = parent.clone();
            retry.assign(2, true);
            partial.clone_from(&inherited);
            let (actual, _) = program.close(&mut retry, &mut partial, &mut scratch);
            assert_eq!(actual, expected_result);
            assert_eq!(retry, expected);
            assert!(completed(&partial));
        }
    }
    assert!(interrupted_passes > 0);
}

#[test]
fn inherited_completion_still_polls_cancellation() {
    let program = Program::new(seeded_cycle());
    let (mut region, mut knowledge, mut scratch) = program.closed();
    let cancellation = Cancellation::default();
    cancellation.cancel();
    let attempt = crate::test_support::stop_narrowing(&program.index.propagate_known_reserved(
        OriginalSubject::carrier(&program.learning, Some(&program.producers)),
        &mut region,
        &mut knowledge,
        &mut scratch,
        &cancellation,
        &mut zetesis_algebra::Meter::reserved(&mut Allowance(0)),
    ));
    assert_eq!(attempt.result, Err(Stop::Cancelled));
    assert_eq!(attempt.statistics.work, 0);
    assert_eq!(scratch.common.founded.passes, 1);
}

#[test]
fn interrupted_projection_publishes_neither_index() {
    let program = Program::new(negative_seed());
    let mut prepared = Scratch::default();
    prepared
        .prepare_bodies(
            &program.owner,
            &program.index,
            &program.producers,
            &mut Meter::local(u64::MAX),
        )
        .map_err(zetesis_algebra::Failure::into_stop)
        .unwrap();
    let mut complete = Meter::local(u64::MAX);
    prepared
        .prepare_bodies(
            &program.owner,
            &program.index,
            &program.producers,
            &mut complete,
        )
        .map_err(zetesis_algebra::Failure::into_stop)
        .unwrap();
    assert!(prepared.projected.is_some());
    for failure in [Stop::Cancelled, Stop::Deadline] {
        for ceiling in 0..complete.charged() {
            let mut scratch = Scratch::default();
            scratch
                .prepare_bodies(
                    &program.owner,
                    &program.index,
                    &program.producers,
                    &mut Meter::local(u64::MAX),
                )
                .map_err(zetesis_algebra::Failure::into_stop)
                .unwrap();
            let retained = scratch.retained_bytes();
            let mut quota = RefuseAfter {
                remaining: ceiling,
                failure,
            };
            let mut work = Meter::reserved(&mut quota);
            assert_eq!(
                scratch
                    .prepare_bodies(
                        &program.owner,
                        &program.index,
                        &program.producers,
                        &mut work
                    )
                    .map_err(zetesis_algebra::Failure::into_stop),
                Err(failure)
            );
            assert_eq!(work.charged(), ceiling);
            assert!(scratch.owner.is_none());
            assert!(scratch.projected.is_none());
            assert_eq!(scratch.retained_bytes(), retained);
            scratch.prepare_projected(&program.owner, &program.index, &program.producers);
            projected_parents::assert_rows(&scratch, &program.owner, &program.index);
            projected_heads::assert_rows(&scratch, &program.owner, &program.producers);
        }
    }
}
