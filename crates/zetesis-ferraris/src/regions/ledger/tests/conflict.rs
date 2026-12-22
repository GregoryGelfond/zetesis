//! Refuted-region cores are a ledger source of the carrier's theory class.

use super::{Program, region};
use crate::{ConflictCore, LearningLimits, LearningOwner, Narrowing};

use crate::regions::ledger::{ConflictInput, Ledger};
use crate::test_support::Allowance;
use zetesis_algebra::{Failure, Meter, Stop};

fn program(limits: LearningLimits) -> Program {
    let mut program = Program::new(false);
    program.owner = LearningOwner::theory(&program.theory, limits);
    program
}

fn founding_disabled(core: ConflictCore) -> LearningLimits {
    LearningLimits {
        founded_attempts: 0,
        conflict_core: core,
        ..LearningLimits::default()
    }
}

/// The same decisions the founded collector uses; without that source, the
/// conflict source records the region's decided literals.
fn dead_end() -> [(usize, bool); 4] {
    [(0, true), (2, false), (3, true), (4, false)]
}

#[test]
fn a_refuted_carrier_region_certifies_a_conflict_row() {
    let program = program(founding_disabled(ConflictCore::Full));
    let mut scratch = crate::NarrowingScratch::default();
    let (result, counts) = program.close(
        &mut region(&dead_end()),
        &mut program.index.knowledge(),
        &mut scratch,
    );
    assert_eq!(result, Narrowing::Inconsistent);
    assert_eq!(counts.support_explanations.certified, 0);
    assert_eq!(counts.conflict_explanations.attempts, 1);
    assert_eq!(counts.conflict_explanations.certified, 1);
    assert_eq!(scratch.learning.explanations.len(), 1);
    let row = &scratch.learning.explanations.rows[0].row;
    let conditions: Vec<_> = row.conditions().collect();
    let outputs: Vec<_> = row.outputs().collect();
    // One decided literal is the negated output; the rest are conditions.
    assert_eq!(conditions.len() + outputs.len(), dead_end().len());
    assert_eq!(outputs.len(), 1);
}

#[test]
fn a_fresh_sibling_reuses_the_conflict_row() {
    let program = program(founding_disabled(ConflictCore::Full));
    let mut scratch = crate::NarrowingScratch::default();
    let (result, counts) = program.close(
        &mut region(&dead_end()),
        &mut program.index.knowledge(),
        &mut scratch,
    );
    assert_eq!(result, Narrowing::Inconsistent);
    assert_eq!(counts.conflict_explanations.certified, 1);
    let (again, counts) = program.close(
        &mut region(&dead_end()),
        &mut program.index.knowledge(),
        &mut scratch,
    );
    assert_eq!(again, Narrowing::Inconsistent);
    assert_eq!(counts.support_explanations.refuted, 1);
    assert_eq!(counts.support_explanations.matched, 1);
    assert_eq!(counts.conflict_explanations.attempts, 0);
    assert_eq!(scratch.learning.explanations.len(), 1);
}

#[test]
fn minimization_drops_a_literal_the_theory_does_not_need() {
    let full = program(founding_disabled(ConflictCore::Full));
    let mut scratch = crate::NarrowingScratch::default();
    let (_, full_counts) = full.close(
        &mut region(&dead_end()),
        &mut full.index.knowledge(),
        &mut scratch,
    );
    assert_eq!(full_counts.conflict_explanations.certified, 1);
    let full_width = scratch.learning.explanations.rows[0]
        .row
        .conditions()
        .count()
        + 1;

    let minimized = program(founding_disabled(ConflictCore::Minimized));
    let mut scratch = crate::NarrowingScratch::default();
    let (_, counts) = minimized.close(
        &mut region(&dead_end()),
        &mut minimized.index.knowledge(),
        &mut scratch,
    );
    assert_eq!(counts.conflict_explanations.certified, 1);
    let narrow_width = scratch.learning.explanations.rows[0]
        .row
        .conditions()
        .count()
        + 1;
    assert!(
        narrow_width < full_width,
        "minimized core {narrow_width} should be tighter than the full decided set {full_width}"
    );
    assert!(counts.conflict_explanations.shrunk > 0);
}

#[test]
fn the_conflict_attempt_cap_declines_further_rows() {
    let program = program(LearningLimits {
        founded_attempts: 0,
        conflict_attempts: 0,
        ..LearningLimits::default()
    });
    let mut scratch = crate::NarrowingScratch::default();
    let (result, counts) = program.close(
        &mut region(&dead_end()),
        &mut program.index.knowledge(),
        &mut scratch,
    );
    assert_eq!(result, Narrowing::Inconsistent);
    assert_eq!(counts.conflict_explanations.attempts, 0);
    assert_eq!(counts.conflict_explanations.certified, 0);
    assert_eq!(scratch.learning.explanations.len(), 0);
}

#[test]
fn full_core_width_refusal_allocates_no_literal_storage() {
    let mut ledger = Ledger::default();
    let mut region = crate::PartialInterpretation::new(65);
    for atom in 0..18 {
        assert!(region.assign(atom, true));
    }
    let mut counts = crate::ConflictLearningStatistics::default();
    let mut quota = Allowance {
        remaining: u64::MAX,
        failure: Stop::WorkLimit,
    };
    let mut work = Meter::reserved(&mut quota);
    ledger
        .capture_conflict(
            ConflictInput::PartialInterpretation(&region),
            &mut work,
            &mut counts,
        )
        .unwrap();
    assert_eq!(counts.attempts, 1);
    assert_eq!(counts.declined, 1);
    assert_eq!(counts.certified, 0);
    assert_eq!(work.charged(), 1);
    assert_eq!(
        ledger.conflict_remaining,
        LearningLimits::DEFAULT.conflict_work - 1
    );
    assert_eq!(ledger.peak_bytes(), 0);
    assert_eq!(ledger.len(), 0);
}

#[test]
fn full_core_discovery_obeys_its_source_allowance() {
    let mut ledger = Ledger {
        conflict_remaining: 1,
        ..Ledger::default()
    };
    let mut region = crate::PartialInterpretation::new(65);
    assert!(region.assign(64, true));
    let mut counts = crate::ConflictLearningStatistics::default();
    let mut quota = Allowance {
        remaining: u64::MAX,
        failure: Stop::WorkLimit,
    };
    let mut work = Meter::reserved(&mut quota);
    ledger
        .capture_conflict(
            ConflictInput::PartialInterpretation(&region),
            &mut work,
            &mut counts,
        )
        .unwrap();
    assert_eq!(counts.attempts, 1);
    assert_eq!(counts.declined, 1);
    assert_eq!(ledger.conflict_remaining, 0);
    assert_eq!(work.charged(), 1);
    assert_eq!(ledger.peak_bytes(), 0);
    assert_eq!(ledger.len(), 0);
}

#[test]
fn full_core_copy_refusal_retains_its_allocation_peak() {
    let mut ledger = Ledger::default();
    let mut region = crate::PartialInterpretation::new(65);
    assert!(region.assign(0, true));
    assert!(region.assign(64, false));
    let mut counts = crate::ConflictLearningStatistics::default();
    let mut quota = Allowance {
        remaining: 3,
        failure: Stop::WorkLimit,
    };
    let mut work = Meter::reserved(&mut quota);
    let result = ledger.capture_conflict(
        ConflictInput::PartialInterpretation(&region),
        &mut work,
        &mut counts,
    );
    assert_eq!(result.map_err(Failure::into_stop), Err(Stop::WorkLimit));
    assert_eq!(counts.attempts, 1);
    assert_eq!(counts.certified, 0);
    assert_eq!(work.charged(), 3);
    assert_eq!(
        ledger.conflict_remaining,
        LearningLimits::DEFAULT.conflict_work - 3
    );
    assert!(ledger.peak_bytes() >= 2 * size_of::<(usize, bool)>() as u128);
    assert_eq!(ledger.len(), 0);
}

#[test]
fn full_core_optional_copy_decline_retains_its_allocation_peak() {
    let mut ledger = Ledger {
        conflict_remaining: 3,
        ..Ledger::default()
    };
    let mut region = crate::PartialInterpretation::new(65);
    assert!(region.assign(0, true));
    assert!(region.assign(64, false));
    let mut counts = crate::ConflictLearningStatistics::default();
    let mut quota = Allowance {
        remaining: u64::MAX,
        failure: Stop::WorkLimit,
    };
    let mut work = Meter::reserved(&mut quota);
    ledger
        .capture_conflict(
            ConflictInput::PartialInterpretation(&region),
            &mut work,
            &mut counts,
        )
        .unwrap();
    assert_eq!(counts.attempts, 1);
    assert_eq!(counts.declined, 1);
    assert_eq!(ledger.conflict_remaining, 0);
    assert_eq!(work.charged(), 3);
    assert!(ledger.peak_bytes() >= 2 * size_of::<(usize, bool)>() as u128);
    assert_eq!(ledger.len(), 0);
}

#[test]
fn packed_full_core_keeps_signed_literal_identity() {
    let mut ledger = Ledger::default();
    let mut region = crate::PartialInterpretation::new(130);
    for (atom, value) in [(0, true), (63, false), (64, true), (129, false)] {
        assert!(if value {
            region.assign(atom, true)
        } else {
            region.assign(atom, false)
        });
    }
    let mut counts = crate::ConflictLearningStatistics::default();
    let mut quota = Allowance {
        remaining: u64::MAX,
        failure: Stop::WorkLimit,
    };
    let mut work = Meter::reserved(&mut quota);
    ledger
        .capture_conflict(
            ConflictInput::PartialInterpretation(&region),
            &mut work,
            &mut counts,
        )
        .unwrap();
    assert_eq!(counts.certified, 1);
    assert_eq!(
        ledger.rows[0].row.conditions().collect::<Vec<_>>(),
        [(0, true), (63, false), (64, true)]
    );
    assert_eq!(
        ledger.rows[0].row.outputs().collect::<Vec<_>>(),
        [(129, true)]
    );
}

fn direct_minimized(
    source_work: u64,
    global_work: u64,
    bound: bool,
) -> (
    Result<(), Failure<Stop>>,
    u64,
    u64,
    crate::NarrowingStatistics,
    crate::NarrowingScratch,
) {
    let mut limits = founding_disabled(ConflictCore::Minimized);
    limits.conflict_work = source_work;
    limits.bound_work = source_work;
    let mut program = program(limits);
    if bound {
        program.owner = LearningOwner::bound(&program.theory, limits);
    }
    let mut scratch = crate::NarrowingScratch::default();
    scratch.learning.explanations.prepare(&program.owner);
    let mut counts = crate::NarrowingStatistics::default();
    let mut work = Meter::local(global_work);
    let result = program.index.capture_minimized(
        crate::OriginalSubject::carrier(&program.owner, Some(&program.producers)),
        &region(&dead_end()),
        &mut scratch,
        &mut work,
        &mut counts,
        bound,
    );
    let remaining = if bound {
        scratch.learning.explanations.bound_remaining
    } else {
        scratch.learning.explanations.conflict_remaining
    };
    (result, work.charged(), remaining, counts, scratch)
}

#[test]
fn minimized_attempt_spends_one_source_and_the_same_global_prefix() {
    for bound in [false, true] {
        let (result, complete, remaining, counts, _) = direct_minimized(u64::MAX, u64::MAX, bound);
        assert_eq!(result, Ok(()));
        assert_eq!(remaining, u64::MAX - complete);
        assert_eq!(
            if bound {
                counts.bound_explanations.certified
            } else {
                counts.conflict_explanations.certified
            },
            1
        );
        for source in [0, 1, 7, complete / 2, complete - 1, complete] {
            let (result, charged, remaining, counts, scratch) =
                direct_minimized(source, u64::MAX, bound);
            assert_eq!(result, Ok(()));
            assert_eq!(
                source - remaining,
                charged,
                "one source debit for each global operation"
            );
            assert!(charged <= source);
            assert_eq!(
                if bound {
                    counts.bound_explanations.attempts
                } else {
                    counts.conflict_explanations.attempts
                },
                u64::from(source != 0)
            );
            assert_eq!(
                scratch.learning.explanations.len(),
                usize::from(source == complete)
            );
            assert!(!scratch.learning.skip_capture);
            if source > 1 {
                assert!(scratch.learning_peak_bytes() > 0);
            }
        }
        for global in [0, 1, 7, complete / 2, complete - 1] {
            let (result, charged, remaining, _, scratch) =
                direct_minimized(u64::MAX, global, bound);
            assert_eq!(result, Err(Failure::Stopped(Stop::WorkLimit)));
            assert_eq!(u64::MAX - remaining, charged);
            assert!(charged <= global);
            assert_eq!(scratch.learning.explanations.len(), 0);
            assert!(!scratch.learning.skip_capture);
        }
    }
}

#[test]
fn minimized_decline_keeps_the_original_refutation() {
    for allowance in [0, 1, 7] {
        let program = program(LearningLimits {
            conflict_work: allowance,
            ..founding_disabled(ConflictCore::Minimized)
        });
        let mut scratch = crate::NarrowingScratch::default();
        let (result, _) = program.close(
            &mut region(&dead_end()),
            &mut program.index.knowledge(),
            &mut scratch,
        );
        assert_eq!(result, Narrowing::Inconsistent);
        assert_eq!(scratch.learning.explanations.len(), 0);
    }
}

#[test]
fn minimized_and_off_keep_the_same_complete_candidate_family() {
    let mut expected = Vec::new();
    for core in [
        ConflictCore::Off,
        ConflictCore::Full,
        ConflictCore::Used,
        ConflictCore::Minimized,
    ] {
        let program = program(LearningLimits {
            conflict_event_bytes: 1 << 20,
            ..founding_disabled(core)
        });
        let mut scratch = crate::NarrowingScratch::default();
        let mut family = Vec::new();
        for mask in 0..1usize << program.theory.atom_count() {
            let decisions: Vec<_> = (0..program.theory.atom_count())
                .map(|atom| (atom, mask & (1 << atom) != 0))
                .collect();
            let (result, _) = program.close(
                &mut region(&decisions),
                &mut program.index.knowledge(),
                &mut scratch,
            );
            if result != Narrowing::Inconsistent {
                family.push(mask);
            }
        }
        if core == ConflictCore::Off {
            expected = family;
        } else {
            assert_eq!(family, expected, "{core:?}");
        }
    }
    assert_ne!(expected, [] as [usize; 0]);
}

#[test]
fn minimized_preserves_caller_refusal_prefix_and_prior_skip_flag() {
    let program = program(founding_disabled(ConflictCore::Minimized));
    let mut scratch = crate::NarrowingScratch::default();
    scratch.learning.explanations.prepare(&program.owner);
    scratch.learning.skip_capture = true;
    let mut counts = crate::NarrowingStatistics::default();
    let mut quota = Allowance {
        remaining: 9,
        failure: Stop::WrongProgram,
    };
    let mut work = Meter::reserved(&mut quota);
    let result = program.index.capture_minimized(
        crate::OriginalSubject::carrier(&program.owner, Some(&program.producers)),
        &region(&dead_end()),
        &mut scratch,
        &mut work,
        &mut counts,
        false,
    );
    assert_eq!(result, Err(Failure::Refused(Stop::WrongProgram)));
    assert_eq!(
        program.owner.limits().conflict_work - scratch.learning.explanations.conflict_remaining,
        work.charged()
    );
    assert!(work.charged() > 0 && work.charged() <= 9);
    assert_eq!(counts.conflict_explanations.attempts, 1);
    assert_eq!(scratch.learning.explanations.len(), 0);
    assert!(scratch.learning.skip_capture);
    work.refund();
}

#[test]
fn minimized_control_refusal_settles_the_attempt_and_restores_capture() {
    let program = program(founding_disabled(ConflictCore::Minimized));
    let mut scratch = crate::NarrowingScratch::default();
    scratch.learning.explanations.prepare(&program.owner);
    let cancellation = zetesis_algebra::Cancellation::default();
    cancellation.cancel();
    let mut counts = crate::NarrowingStatistics::default();
    let attempt = cancellation.metered(u64::MAX, |work| {
        program.index.capture_minimized(
            crate::OriginalSubject::carrier(&program.owner, Some(&program.producers)),
            &region(&dead_end()),
            &mut scratch,
            work,
            &mut counts,
            false,
        )
    });
    assert_eq!(attempt.result, Err(Failure::Stopped(Stop::Cancelled)));
    assert_eq!(attempt.charged, 0);
    assert_eq!(
        scratch.learning.explanations.conflict_remaining,
        program.owner.limits().conflict_work
    );
    assert_eq!(counts.conflict_explanations.attempts, 1);
    assert_eq!(scratch.learning.explanations.len(), 0);
    assert!(!scratch.learning.skip_capture);
}
