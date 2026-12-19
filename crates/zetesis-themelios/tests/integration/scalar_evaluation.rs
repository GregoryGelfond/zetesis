//! Scalar data evaluation retains complete original and frozen source semantics.
use crate::support::admission;
use crate::support::finite_bindings as reference;
use crate::support::warnings::zero_divisor_statement_in;

use themelios_base::source::SourceId;
use themelios_program::term::EvalError;
use zetesis_reference_support::formula;
use zetesis_themelios::{ExpansionFailure, FormulaFailure};

const CASES: &[(&str, &str)] = &[
    (
        "d(-3;2). p(X+2,X*3,X/2,X\\2,X**2,~X,|X|):-d(X).",
        "d(-3;2). p(-1,-9,-1,-1,9,2,3):-d(-3). p(4,6,1,0,4,-3,2):-d(2).",
    ),
    (
        "d(1..2). {p(X)}:-d(X). q:-p(X),((X+2)*3)/2=4.",
        "d(1..2). {p(1)}:-d(1). {p(2)}:-d(2). q:-p(1).",
    ),
    (
        "d(-7;7). p(X/(-3),X\\(-3)):-d(X).",
        "d(-7;7). p(2,-1):-d(-7). p(-2,1):-d(7).",
    ),
    // The remainder by -1 is 0 for every dividend; only the quotient of the
    // least integer by -1 overflows.
    (
        "d(-2147483647-1). p(X\\(-1)):-d(X).",
        "d(-2147483647-1). p(0):-d(-2147483647-1).",
    ),
    (
        "d(0;1). p(X**0,(X+1)**31):-d(X),X=0.",
        "d(0;1). p(1,1):-d(0).",
    ),
    (
        "d(2). p(f(X+1,(X*X,)),~X):-d(X).",
        "d(2). p(f(3,(4,)),-3):-d(2).",
    ),
    (
        "d(#inf;\"x\"). p(f(X,()),(X,)):-d(X).",
        "d(#inf;\"x\"). p(f(#inf,()),(#inf,)):-d(#inf). p(f(\"x\",()),(\"x\",)):-d(\"x\").",
    ),
    (
        "d(-f(1)). p(g(X,X),(X,)):-d(X).",
        "d(-f(1)). p(g(-f(1),-f(1)),(-f(1),)):-d(-f(1)).",
    ),
];

/// A closed remainder of the least integer by -1 in a fact, in a constant's
/// definition, beside a constant, in an equality and beside a variable that
/// the equality must bind, each with the answer set clingo gives it: the
/// remainder is 0 there, as it is after a substitution.
const CLOSED_REMAINDERS: &[(&str, &[&str])] = &[
    ("p((-2147483647-1)\\(-1)).", &["p(0)"]),
    ("#const c=(-2147483647-1)\\(-1). p(c).", &["p(0)"]),
    ("#const m=-2147483647-1. p(m\\(-1)).", &["p(0)"]),
    ("p(X):-X=(-2147483647-1)\\(-1).", &["p(0)"]),
    ("p(X):-X+(-2147483647-1)\\(-1)=5.", &["p(5)"]),
];

/// The same programs with a quotient for each remainder. The quotient of the
/// least integer by -1 overflows, so each is still refused.
const CLOSED_QUOTIENTS: &[&str] = &[
    "p((-2147483647-1)/(-1)).",
    "#const c=(-2147483647-1)/(-1). p(c).",
    "#const m=-2147483647-1. p(m/(-1)).",
    "p(X):-X=(-2147483647-1)/(-1).",
    "p(X):-X+(-2147483647-1)/(-1)=5.",
];

#[test]
fn scalar_sources_keep_complete_models() {
    for &(source, expanded) in CASES {
        let admitted = formula(source);
        assert_eq!(
            reference::native(&admitted),
            reference::native(&formula(expanded)),
            "{source}"
        );
        assert_eq!(
            reference::native(&admitted),
            reference::exhaustive(&admitted),
            "{source}"
        );
    }
}

#[test]
fn scalar_sources_keep_every_frozen_pair() {
    for &(source, expanded) in CASES {
        let left = formula(source);
        let right = formula(expanded);
        assert_eq!(left.atoms().len(), right.atoms().len());
        let right_indices: Vec<_> = left
            .atoms()
            .iter()
            .map(|atom| {
                right
                    .atoms()
                    .iter()
                    .position(|other| atom == other)
                    .unwrap()
            })
            .collect();
        let right_mask = |mask: usize| {
            right_indices
                .iter()
                .enumerate()
                .fold(0, |result, (left, right)| {
                    result | (((mask >> left) & 1) << right)
                })
        };
        assert!(left.atoms().len() <= 8, "bounded complete interpretations");
        for outer in 0..1 << left.atoms().len() {
            let left_frozen = reference::values(left.theory(), outer, None);
            let right_frozen = reference::values(right.theory(), right_mask(outer), None);
            assert_eq!(
                reference::holds(left.theory(), &left_frozen),
                reference::holds(right.theory(), &right_frozen),
                "original M={outer}: {source}"
            );
            for inner in 0..1 << left.atoms().len() {
                assert_eq!(
                    reference::holds(
                        left.theory(),
                        &reference::values(left.theory(), inner, Some(&left_frozen))
                    ),
                    reference::holds(
                        right.theory(),
                        &reference::values(right.theory(), right_mask(inner), Some(&right_frozen))
                    ),
                    "frozen M={outer}, J={inner}: {source}"
                );
            }
        }
    }
}

#[test]
fn arithmetic_refusals_retain_the_source_rule() {
    for (source, expected) in [
        ("d(2147483647). p(X+1):-d(X).", EvalError::Overflow),
        ("d(-2147483647-1). p(X/(-1)):-d(X).", EvalError::Overflow),
        ("d(-2147483647-1). p(-X):-d(X).", EvalError::Overflow),
        ("d(-2147483647-1). p(|X|):-d(X).", EvalError::Overflow),
        ("d(-1). p(2**X):-d(X).", EvalError::Undefined),
        ("d(a). p(X+1):-d(X).", EvalError::Undefined),
        ("d(f(1)). p(X+1):-d(X).", EvalError::Undefined),
    ] {
        let source_id = SourceId::new(29);
        let failure = admission::admit(source_id, source).unwrap_err();
        let FormulaFailure::Expansion(ExpansionFailure::Evaluation { error, location }) = failure
        else {
            panic!("expected evaluated arithmetic refusal: {failure}");
        };
        assert_eq!(error, expected, "{source}");
        assert_eq!(
            location.location().expect("parsed source").source,
            source_id
        );
        let start = usize::try_from(
            location
                .location()
                .expect("parsed source")
                .span
                .start()
                .get(),
        )
        .unwrap();
        let end =
            usize::try_from(location.location().expect("parsed source").span.end().get()).unwrap();
        assert_eq!(
            &source[start..end],
            &source[source.find("p(").unwrap()..],
            "exact source rule location: {source}"
        );
    }
}

#[test]
fn a_zero_divisor_warning_retains_the_source_rule() {
    let source = "d(0). p(1/X):-d(X).";
    let source_id = SourceId::new(29);
    let admitted = admission::admitted(source_id, source);
    // The head divides by zero at the one row: the instance is omitted, and
    // the warning is located at exactly the rule.
    assert_eq!(
        zero_divisor_statement_in(source_id, &admitted),
        &source[source.find("p(").unwrap()..],
        "exact source rule location"
    );
    let expected = reference::native(&formula("d(0)."));
    assert_eq!(reference::native(&admitted), expected);
    assert_eq!(reference::exhaustive(&admitted), expected);
}

#[test]
fn a_closed_remainder_of_the_least_integer_by_minus_one_is_zero() {
    for &(source, answer) in CLOSED_REMAINDERS {
        let admitted = formula(source);
        let expected = reference::expected(&[answer]);
        assert_eq!(reference::native(&admitted), expected, "{source}");
        assert_eq!(reference::exhaustive(&admitted), expected, "{source}");
    }
}

#[test]
fn a_closed_quotient_of_the_least_integer_by_minus_one_overflows() {
    for source in CLOSED_QUOTIENTS {
        let failure = admission::admit(SourceId::new(29), source).unwrap_err();
        assert!(
            matches!(
                failure,
                FormulaFailure::Expansion(ExpansionFailure::Evaluation {
                    error: EvalError::Overflow,
                    ..
                })
            ),
            "{source}: {failure}"
        );
    }
}

#[test]
#[ignore = "requires clingo: scalar models match clingo"]
fn scalar_models_match_clingo() {
    reference::original_sources_match_clingo_full_models(
        CASES.iter().map(|&(source, _)| source),
        formula,
    );
}

#[test]
#[ignore = "requires clingo: closed remainders match clingo"]
fn closed_remainders_match_clingo() {
    reference::original_sources_match_clingo_full_models(
        CLOSED_REMAINDERS.iter().map(|&(source, _)| source),
        formula,
    );
}
