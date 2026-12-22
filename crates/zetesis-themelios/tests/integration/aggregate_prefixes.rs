//! Source aggregates expose prefix consequences before candidate branching.

mod preservation;

use zetesis_algebra::Cancellation;
use zetesis_ferraris::{
    Narrower, Narrowing, NarrowingScratch, OriginalSubject, PartialInterpretation, RegionLimits,
};
use zetesis_reference_support::formula;

fn observer(source: &str, native_guards: usize) -> Option<bool> {
    let program = formula(source);
    // The expected guards must reach the native path. Boolean expansion could
    // otherwise satisfy this regression through connective propagation alone.
    assert_eq!(program.theory().parts().thresholds().len(), native_guards);
    let narrower = Narrower::new(program.theory());
    let mut region = PartialInterpretation::new(program.atoms().len());
    let outcome = narrower
        .narrow_known(
            OriginalSubject::new(program.theory(), None),
            &mut region,
            &mut narrower.knowledge(),
            &mut NarrowingScratch::default(),
            RegionLimits::default(),
            &Cancellation::default(),
        )
        .result
        .unwrap();
    assert_ne!(outcome, Narrowing::Inconsistent);
    let mut observer = None;
    for (atom, value) in program.atoms().iter().enumerate() {
        if value.predicate().name() == "z" {
            observer = Some(region.value(atom));
        } else {
            assert!(
                region.is_undefined(atom),
                "contributions must remain undecided"
            );
        }
    }
    observer.expect("the source declares z")
}

#[test]
fn false_extended_count_excludes_prefix_count() {
    assert_eq!(
        observer(
            "{a;b;c;d;z}. \
             :- #count{1:a;2:b;3:c;4:d} >= 2. \
             :- z, not #count{1:a;2:b;3:c} >= 2.",
            2
        ),
        Some(false)
    );
}

#[test]
fn true_prefix_count_requires_extended_count() {
    assert_eq!(
        observer(
            "{a;b;c;d;z}. \
             :- #count{1:a;2:b;3:c} < 2. \
             :- not z, #count{1:a;2:b;3:c;4:d} >= 2.",
            2
        ),
        Some(true)
    );
}

#[test]
fn false_native_count_excludes_boolean_endpoint() {
    assert_eq!(
        observer(
            "{a;b;c;z}. :- #count{1:a;2:b;3:c} >= 2. \
         :- z, not #count{1:a;2:b} >= 2.",
            1
        ),
        Some(false)
    );
}
