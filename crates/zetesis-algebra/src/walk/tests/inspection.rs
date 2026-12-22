//! Shared classification preserves refutation's precedence and the entry's
//! split policy.

use super::super::{Step, inspect};
use crate::partial_interpretation::{Entry, Narrowing, PartialInterpretation};

fn region(mut ternary: usize, atoms: usize) -> PartialInterpretation {
    let mut region = PartialInterpretation::all_open(atoms);
    for atom in 0..atoms {
        match ternary % 3 {
            0 => {}
            1 => assert!(region.cut(atom)),
            2 => assert!(region.hold(atom)),
            _ => unreachable!(),
        }
        ternary /= 3;
    }
    region
}

#[test]
fn refutation_precedes_every_region_shape() {
    for atoms in 0_usize..=3 {
        for code in 0..3_usize.pow(u32::try_from(atoms).unwrap()) {
            let entry = Entry::new(region(code, atoms), ());
            assert_eq!(
                inspect(&entry, Narrowing::Refuted),
                Step::Refuted,
                "{atoms} atoms, region code {code}"
            );
        }
    }
}

#[test]
fn a_fixed_region_is_classified_by_its_open_atoms() {
    // Without a preference the highest open atom splits the region, and a
    // region with no open atom is a leaf, whether or not narrowing changed it.
    for code in 0..27 {
        let entry = Entry::new(region(code, 3), ());
        let highest_open = (0..3).rev().find(|&atom| entry.region.is_open(atom));
        let expected = highest_open.map_or(Step::Leaf, Step::Split);
        for changed in [false, true] {
            assert_eq!(
                inspect(&entry, Narrowing::Fixed { changed }),
                expected,
                "region code {code}, changed {changed}"
            );
        }
    }
}

#[test]
fn inspection_uses_the_existing_open_preference() {
    let mut entry = Entry::new(PartialInterpretation::all_open(5), ());
    assert!(entry.region.cut(3));
    entry.prefer(1);
    for changed in [false, true] {
        assert_eq!(
            inspect(&entry, Narrowing::Fixed { changed }),
            Step::Split(1),
            "changed {changed}"
        );
    }
    // Deciding the preference changes the interval, not the policy's fallback.
    assert!(entry.region.hold(1));
    assert_eq!(
        inspect(&entry, Narrowing::Fixed { changed: true }),
        Step::Split(4)
    );
}
