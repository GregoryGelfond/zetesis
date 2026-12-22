use crate::partial_interpretation::{Narrowing, RefinementOutcome};

#[test]
fn completed_subject_progress_preserves_its_refutation_and_change() {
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
