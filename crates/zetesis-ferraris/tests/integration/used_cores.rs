//! Used conflict cores through the public narrowing: the work allowance of a
//! capture attempt.

use zetesis_algebra::Cancellation;
use zetesis_ferraris::{
    ConflictLearningStatistics, LearningLimits, LearningOwner, Narrower, Narrowing,
    NarrowingScratch, Node, OriginalSubject, Region, RegionLimits, Theory,
};
use zetesis_test_support::thresholds::first_success;
use zetesis_theory_support::theories::theory;

/// The atoms of the implication `a -> b`.
const A: usize = 0;
const B: usize = 1;
/// The atoms of the implication `c -> d`.
const C: usize = 2;
const D: usize = 3;
/// Atoms no rule reads. A region that decides them has a longer replay.
const IDLE: std::ops::Range<usize> = 4..12;

/// An event byte allowance that no capture over these theories meets.
const EVENT_BYTES: u64 = 1 << 20;

/// The implications `a -> b` and `c -> d`, over their atoms and the idle ones.
fn implications() -> Theory {
    let atoms = IDLE.end;
    let nodes = (0..atoms)
        .map(Node::atom)
        .chain([Node::implies(A, B), Node::implies(C, D)])
        .collect();
    theory(atoms, nodes, vec![atoms, atoms + 1])
}

/// The region of `theory` that holds `held` and cuts `cut`.
fn region(theory: &Theory, held: &[usize], cut: &[usize]) -> Region {
    let mut region = Region::all_open(theory.atom_count());
    for &atom in held {
        assert!(region.hold(atom));
    }
    for &atom in cut {
        assert!(region.cut(atom));
    }
    region
}

/// Used cores whose attempts may spend `work` visits.
fn used_limits(work: u64) -> LearningLimits {
    LearningLimits {
        conflict_work: work,
        ..LearningLimits::DEFAULT.with_used_conflict_cores(EVENT_BYTES)
    }
}

/// Narrow `region` from fresh knowledge as `owner`'s carrier, with the tier
/// `scratch` holds: the verdict and the narrowing's conflict captures.
fn narrow(
    narrower: &Narrower,
    owner: &LearningOwner,
    mut region: Region,
    scratch: &mut NarrowingScratch,
) -> (Narrowing, ConflictLearningStatistics) {
    let attempt = narrower.narrow_known(
        OriginalSubject::carrier(owner, None),
        &mut region,
        &mut narrower.knowledge(),
        scratch,
        RegionLimits::default(),
        &Cancellation::default(),
    );
    (
        attempt.result.unwrap(),
        attempt.statistics.conflict_explanations,
    )
}

/// The region that holds `c` and cuts `d`, which `c -> d` refutes.
fn c_without_d(theory: &Theory) -> Region {
    region(theory, &[C], &[D])
}

/// The least allowance with which a Used attempt of a fresh tier keeps the
/// row that `c_without_d` gives.
fn least_used_allowance(theory: &Theory, narrower: &Narrower) -> u64 {
    first_success(LearningLimits::DEFAULT.conflict_work, |work| {
        let owner = LearningOwner::theory(theory, used_limits(work));
        let mut fresh = NarrowingScratch::default();
        let (_, counts) = narrow(narrower, &owner, c_without_d(theory), &mut fresh);
        counts.certified == 1
    })
}

#[test]
fn every_used_attempt_has_the_whole_work_allowance() {
    // A walk keeps one tier for its life; an allowance its attempts shared
    // would refuse every capture after one that spent it.
    let theory = implications();
    let narrower = Narrower::new(&theory);
    let owner = LearningOwner::theory(
        &theory,
        used_limits(least_used_allowance(&theory, &narrower)),
    );
    let mut scratch = NarrowingScratch::default();
    // The idle decisions lengthen this replay past the least allowance.
    let held: Vec<usize> = std::iter::once(A).chain(IDLE).collect();
    let costly = region(&theory, &held, &[B]);
    let (verdict, spent) = narrow(&narrower, &owner, costly, &mut scratch);
    assert_eq!(verdict, Narrowing::Refuted);
    assert_eq!((spent.attempts, spent.declined), (1, 1));
    let (verdict, next) = narrow(&narrower, &owner, c_without_d(&theory), &mut scratch);
    assert_eq!(verdict, Narrowing::Refuted);
    assert_eq!((next.attempts, next.certified), (1, 1));
}

#[test]
fn used_attempts_ignore_the_work_full_attempts_spent() {
    // An owner of the same class may change the tier's core between
    // narrowings; the tier keeps what its Full attempts spent.
    let theory = implications();
    let narrower = Narrower::new(&theory);
    // One read: a Full attempt's first word read spends all of it.
    let full = LearningOwner::theory(
        &theory,
        LearningLimits {
            conflict_work: 1,
            ..LearningLimits::DEFAULT
        },
    );
    let mut scratch = NarrowingScratch::default();
    let (verdict, spent) = narrow(&narrower, &full, c_without_d(&theory), &mut scratch);
    assert_eq!(verdict, Narrowing::Refuted);
    assert_eq!((spent.attempts, spent.declined), (1, 1));
    let used = LearningOwner::theory(
        &theory,
        used_limits(least_used_allowance(&theory, &narrower)),
    );
    let (verdict, next) = narrow(&narrower, &used, c_without_d(&theory), &mut scratch);
    assert_eq!(verdict, Narrowing::Refuted);
    assert_eq!((next.attempts, next.certified), (1, 1));
}
