//! An aggregate equality assigns its variable only when the aggregate's own
//! elements do not read that variable. These cases fix what counts as such a
//! read when the target or the reading literal involves an anonymous variable.

use crate::support::finite_bindings::{exhaustive, expected, native};
use crate::support::sourced_admission::input;
use zetesis_themelios::{AdmissionFailure, ExpansionFailure, FormulaFailure, ProfileFeature};

// The assignment needs a named target: an anonymous one has no other
// occurrence that could read the value, and admission refuses it as outside
// the aggregate-assignment profile rather than treating it as a test.
#[test]
fn an_anonymous_variable_cannot_receive_an_aggregate_value() {
    let error = input("d(1..3). p :- _ = #count{X:d(X)}.").unwrap_err();
    assert!(
        matches!(
            error,
            FormulaFailure::Expansion(ExpansionFailure::Admission(AdmissionFailure::Profile {
                feature: ProfileFeature::AggregateAssignment,
                ..
            }))
        ),
        "{error}"
    );
}

// The element's `not r(f(_),X)` reads its local `X` and an anonymous
// witness, never the target `N`; the equality therefore assigns `N`. Only
// `X = 1` lacks an `r(f(_),X)` atom, so the count is one.
#[test]
fn a_negated_anonymous_pattern_does_not_read_the_target() {
    let admitted = input("s(1..2). r(f(1),2). h(N) :- N = #count{X:s(X), not r(f(_),X)}.")
        .unwrap_or_else(|error| panic!("{error}"));
    let answer = expected(&[&["h(1)", "r(f(1),2)", "s(1)", "s(2)"]]);
    assert_eq!(native(&admitted), answer);
    assert_eq!(exhaustive(&admitted), answer);
}
