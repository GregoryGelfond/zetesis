use crate::partial_interpretation::{Narrowing, RefinementOutcome};

#[test]
fn completed_refinement_outcome_preserves_its_inconsistency_and_refinement() {
    assert_eq!(
        RefinementOutcome::Inconsistent.narrowing(),
        Narrowing::Inconsistent
    );
    assert_eq!(
        RefinementOutcome::Refined.narrowing(),
        Narrowing::Fixed { changed: true }
    );
    assert_eq!(
        RefinementOutcome::Unchanged.narrowing(),
        Narrowing::Fixed { changed: false }
    );
}
