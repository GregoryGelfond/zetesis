//! The guard of an aggregate equality binds its variable only when no other
//! element of the body does. A body is a set of literals: which element binds
//! a variable does not depend on the order in which the body is written.

use crate::support::finite_bindings::{Models, exhaustive, native};
use crate::support::sourced_admission::input;
use zetesis_themelios::FormulaFailure;

use std::collections::BTreeSet;

const DIVISORS: &str = "d(1,6).d(2,6).d(3,6).d(1,4).d(2,4).";

/// The facts of [`DIVISORS`] and the atoms `shown`, as the one answer set.
fn one_answer(shown: &[&str]) -> Models {
    let facts = ["d(1,6)", "d(2,6)", "d(3,6)", "d(1,4)", "d(2,4)"];
    BTreeSet::from([facts
        .iter()
        .chain(shown)
        .map(|atom| (*atom).to_owned())
        .collect()])
}

/// Every order of `literals`, as rule bodies.
fn orders(literals: &[&str]) -> Vec<String> {
    if literals.len() <= 1 {
        return vec![literals.concat()];
    }
    let mut bodies = Vec::new();
    for (index, first) in literals.iter().enumerate() {
        let mut rest = literals.to_vec();
        rest.remove(index);
        for tail in orders(&rest) {
            bodies.push(format!("{first},{tail}"));
        }
    }
    bodies
}

fn answers_of_every_order(literals: &[&str]) -> Vec<(String, Models, Models)> {
    orders(literals)
        .into_iter()
        .map(|body| {
            let source = format!("{DIVISORS}p(N):-{body}.");
            let admitted = input(&source).unwrap_or_else(|error| panic!("{source}: {error}"));
            (source, native(&admitted), exhaustive(&admitted))
        })
        .collect()
}

// The perfect-number rule: `N` occurs in the aggregate's element, so the
// equality cannot give `N` its value. The interval does.
#[test]
fn an_interval_binds_the_guard_of_an_aggregate_that_reads_it() {
    let literals = ["N=1..6", "N=#sum{D:d(D,N)}"];
    for (source, native, exhaustive) in answers_of_every_order(&literals) {
        assert_eq!(native, one_answer(&["p(6)"]), "{source}");
        assert_eq!(native, exhaustive, "{source}");
    }
}

#[test]
fn an_aggregate_on_the_left_of_its_guard_is_bound_the_same_way() {
    let literals = ["N=1..6", "#sum{D:d(D,N)}=N"];
    for (source, native, exhaustive) in answers_of_every_order(&literals) {
        assert_eq!(native, one_answer(&["p(6)"]), "{source}");
        assert_eq!(native, exhaustive, "{source}");
    }
}

// Nothing but the aggregate could bind `N`, and the aggregate reads it.
#[test]
fn a_guard_that_only_its_own_aggregate_could_bind_is_unsafe() {
    let source = format!("{DIVISORS}p(N):-N=#sum{{D:d(D,N)}}.");
    assert!(matches!(
        input(&source),
        Err(FormulaFailure::UnsafeVariable { variable: 0, .. })
    ));
}

// The aggregate still assigns a variable that nothing else binds, and a
// value computed from it follows.
#[test]
fn an_aggregate_assigns_a_guard_that_nothing_else_binds() {
    for body in ["S=#sum{D:d(D,6)},N=S+1", "N=S+1,S=#sum{D:d(D,6)}"] {
        let source = format!("{DIVISORS}p(N):-{body}.");
        let admitted = input(&source).unwrap_or_else(|error| panic!("{source}: {error}"));
        assert_eq!(native(&admitted), one_answer(&["p(7)"]), "{source}");
        assert_eq!(native(&admitted), exhaustive(&admitted), "{source}");
    }
}

// Each row reads `N` in a different place of the element: the tuple, an
// argument of an atom, a nested term, a pooled argument list, and either
// side of a comparison.
#[test]
fn an_element_reads_its_guard_wherever_the_variable_occurs() {
    for (facts, aggregate, shown) in [
        (
            &["d(1)"][..],
            "#sum{N,D:d(D)}",
            &["p(1)", "p(2)", "p(3)"][..],
        ),
        (&["d(2)", "d(5)"], "#max{N:d(N)}", &["p(2)"]),
        (
            &["d(1,2)", "d(2,2)", "d(1,3)"],
            "#count{D:d(D,N)}",
            &["p(2)"],
        ),
        (
            &["d(1,f(2))", "d(2,f(2))"],
            "#count{D:d(D,f(N))}",
            &["p(2)"],
        ),
        (
            &["d(1,2)", "d(2,2)", "d(1,3)"],
            "#count{D:d(D,N;D,N)}",
            &["p(2)"],
        ),
        (
            &["d(1)", "d(2)", "d(3)"],
            "#count{D:d(D),D<=N}",
            &["p(1)", "p(2)", "p(3)"],
        ),
        (
            &["d(1)", "d(2)", "d(3)"],
            "#count{D:d(D),N>=D}",
            &["p(1)", "p(2)", "p(3)"],
        ),
    ] {
        let source = format!("{}.p(N):-N=1..3,N={aggregate}.", facts.join("."));
        let admitted = input(&source).unwrap_or_else(|error| panic!("{source}: {error}"));
        let expected: Models = BTreeSet::from([facts
            .iter()
            .chain(shown)
            .map(|atom| (*atom).to_owned())
            .collect()]);
        assert_eq!(native(&admitted), expected, "{source}");
        assert_eq!(exhaustive(&admitted), expected, "{source}");
    }
}
