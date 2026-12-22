mod refinement_outcome;

use std::mem::{align_of, offset_of, size_of};

use super::PartialInterpretation;

#[test]
fn resetting_a_region_reuses_equal_length_masks_and_replaces_the_universe() {
    let mut source = PartialInterpretation::new(65);
    assert!(source.assign(64, true) && source.assign(2, false));
    let mut target = PartialInterpretation::new(127);
    assert!(target.assign(120, true));
    let held = target.held.as_ptr();
    let cut = target.cut.as_ptr();

    target.clone_from(&source);
    assert_eq!(target, source);
    assert_eq!(target.held.as_ptr(), held);
    assert_eq!(target.cut.as_ptr(), cut);

    let smaller = PartialInterpretation::new(1);
    target.clone_from(&smaller);
    assert_eq!(target, smaller);
}

#[test]
fn region_keeps_the_original_two_mask_record_layout() {
    struct Original {
        held: Box<[u64]>,
        cut: Box<[u64]>,
        atoms: usize,
    }
    assert_eq!(size_of::<PartialInterpretation>(), size_of::<Original>());
    assert_eq!(align_of::<PartialInterpretation>(), align_of::<Original>());
    assert_eq!(
        offset_of!(PartialInterpretation, held),
        offset_of!(Original, held)
    );
    assert_eq!(
        offset_of!(PartialInterpretation, cut),
        offset_of!(Original, cut)
    );
    assert_eq!(
        offset_of!(PartialInterpretation, atoms),
        offset_of!(Original, atoms)
    );
}
