//! A rule over ranges whose arithmetic equalities can produce some of its
//! variables has clingo's answer, whichever side of an equality a variable
//! stands on and whatever the variables are named. A produced variable still
//! lies in its own range and meets every other equality on it, and
//! equalities that could produce each other's variables keep their rows. A
//! remainder of the least integer by -1 overflows wherever it is met, so a
//! program with a rule that meets it is refused, as the rules below are
//! written and renamed; clingo gives that remainder the value 0. A rule with
//! a comparison false for those values is to be admitted instead (ruling
//! 0019, rule 3), which the binding plan does not yet ensure.

use std::collections::BTreeSet;

use themelios_program::term::EvalError;
use zetesis_clingo_support as oracle;
use zetesis_reference_support as reference;
use zetesis_test_support::records::Records;
use zetesis_themelios::{ExpansionFailure, FormulaFailure, FormulaLimits};

/// One rule, as written and with the sides of each of its equalities
/// exchanged, and the answer set clingo 5.8.3 gives both.
struct Case {
    written: &'static str,
    exchanged: &'static str,
    answer: &'static [&'static str],
}

/// Rules with a variable that an equality can produce and that also has a
/// range of its own, a range bounded by another variable, or a second
/// equality.
const PRODUCED: &[Case] = &[
    Case {
        written: "p(X,Y,Z) :- X=1..2, Y=1..2, Z=0..2, X+Y=Z.",
        exchanged: "p(X,Y,Z) :- X=1..2, Y=1..2, Z=0..2, Z=X+Y.",
        answer: &["p(1,1,2)"],
    },
    Case {
        written: "p(X,Y,Z) :- X=1..2, Y=1..2, Z=0..2, X*Y=Z.",
        exchanged: "p(X,Y,Z) :- X=1..2, Y=1..2, Z=0..2, Z=X*Y.",
        answer: &["p(1,1,1)", "p(1,2,2)", "p(2,1,2)"],
    },
    Case {
        written: "p(X,Y,Z) :- X=4..5, Y=1..2, Z=0..2, X/Y=Z.",
        exchanged: "p(X,Y,Z) :- X=4..5, Y=1..2, Z=0..2, Z=X/Y.",
        answer: &["p(4,2,2)", "p(5,2,2)"],
    },
    Case {
        written: "p(X,Y,Z) :- X=1..2, Y=1..2, Z=0..9, X+Y=Z, X*Y=Z.",
        exchanged: "p(X,Y,Z) :- X=1..2, Y=1..2, Z=0..9, Z=X+Y, Z=X*Y.",
        answer: &["p(2,2,4)"],
    },
    Case {
        written: "p(X,Y,Z) :- X=1..2, Y=1..2, Z=3..X+3, X+Y=Z.",
        exchanged: "p(X,Y,Z) :- X=1..2, Y=1..2, Z=3..X+3, Z=X+Y.",
        answer: &["p(1,2,3)", "p(2,1,3)", "p(2,2,4)"],
    },
    Case {
        written: "p(X,Y,Z) :- X=1..4, Y=1..X, Z=1..Y+2, X+Y=Z.",
        exchanged: "p(X,Y,Z) :- X=1..4, Y=1..X, Z=1..Y+2, Z=X+Y.",
        answer: &["p(1,1,2)", "p(2,1,3)", "p(2,2,4)"],
    },
    Case {
        written: "p(X,W,Z) :- X=1..4, W=1..X, Z=1..W, |X|=Z.",
        exchanged: "p(X,W,Z) :- X=1..4, W=1..X, Z=1..W, Z=|X|.",
        answer: &["p(1,1,1)", "p(2,2,2)", "p(3,3,3)", "p(4,4,4)"],
    },
];

/// Rules whose equalities could each produce a variable another one reads.
const PRODUCING_EACH_OTHER: &[Case] = &[
    Case {
        written: "p(X,Y,Z) :- X=0..2, Y=0..2, Z=0..2, X+Y=Z, Z+Y=X.",
        exchanged: "p(X,Y,Z) :- X=0..2, Y=0..2, Z=0..2, Z=X+Y, X=Z+Y.",
        answer: &["p(0,0,0)", "p(1,0,1)", "p(2,0,2)"],
    },
    Case {
        written: "p(X,Y,Z) :- X=0..3, Y=0..3, Z=-1..1, |X|=Z, X+Y=Z.",
        exchanged: "p(X,Y,Z) :- X=0..3, Y=0..3, Z=-1..1, Z=|X|, Z=X+Y.",
        answer: &["p(0,0,0)", "p(1,0,1)"],
    },
];

/// A remainder by the least integer, whose multiples are that integer and 0.
const LEAST_DIVISOR: Case = Case {
    written: "p(X,Y) :- X=-1..1, Y=-2147483647-1..-2147483647-1, X\\Y=0.",
    exchanged: "p(X,Y) :- X=-1..1, Y=-2147483647-1..-2147483647-1, 0=X\\Y.",
    answer: &["p(0,-2147483648)"],
};

/// A rule whose remainders divide the least integer by -1 and by -2, and the
/// same rule with Y and Z exchanged throughout, which makes the other
/// remainder the one that produces X.
const LEAST_INTEGER_BY_MINUS_ONE: [&str; 2] = [
    "p(X) :- X=-2147483647-1..-2147483647-1, Y=-1..-1, Z=-2..-2, X\\Y=0, X\\Z=0.",
    "p(X) :- X=-2147483647-1..-2147483647-1, Z=-1..-1, Y=-2..-2, X\\Z=0, X\\Y=0.",
];

fn every_case() -> impl Iterator<Item = &'static Case> {
    PRODUCED
        .iter()
        .chain(PRODUCING_EACH_OTHER)
        .chain([&LEAST_DIVISOR])
}

/// The answer sets of `source`, by the reduct check.
fn answer_sets(source: &str) -> Records {
    reference::exhaustive(&reference::formula(source))
}

/// The family of the one answer set `atoms`, without costs.
fn single(atoms: &[&str]) -> Records {
    BTreeSet::from([(atoms.iter().map(|atom| (*atom).to_owned()).collect(), None)])
}

/// `source` with its variables renamed consistently: X, Y, Z and W become C,
/// B, A and D, which reverses their alphabetical order.
fn renamed(source: &str) -> String {
    source
        .chars()
        .map(|character| match character {
            'X' => 'C',
            'Y' => 'B',
            'Z' => 'A',
            'W' => 'D',
            other => other,
        })
        .collect()
}

/// Asserts that each case's program, as written, has its one answer set.
fn assert_answers(cases: &[Case]) {
    for case in cases {
        assert_eq!(
            answer_sets(case.written),
            single(case.answer),
            "{}",
            case.written
        );
    }
}

#[test]
fn a_produced_variable_meets_every_constraint_on_it() {
    assert_answers(PRODUCED);
}

#[test]
fn equalities_that_produce_each_other_keep_their_rows() {
    assert_answers(PRODUCING_EACH_OTHER);
}

#[test]
fn a_remainder_by_the_least_integer_keeps_its_multiples() {
    assert_answers(&[LEAST_DIVISOR]);
}

#[test]
fn a_remainder_of_the_least_integer_by_minus_one_refuses_the_program() {
    for written in LEAST_INTEGER_BY_MINUS_ONE {
        for source in [written.to_owned(), renamed(written)] {
            let Err(failure) = reference::admit(&source, &FormulaLimits::default()) else {
                panic!("{source}: admitted");
            };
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
}

#[test]
fn exchanging_the_sides_of_an_equality_keeps_the_answer() {
    for case in every_case() {
        assert_eq!(
            answer_sets(case.exchanged),
            answer_sets(case.written),
            "{}",
            case.exchanged
        );
    }
}

#[test]
fn renaming_the_variables_keeps_the_answer() {
    for case in every_case() {
        for source in [case.written, case.exchanged] {
            assert_eq!(
                answer_sets(&renamed(source)),
                answer_sets(source),
                "{source}"
            );
        }
    }
}

#[test]
#[ignore = "requires clingo: rules over ranges with arithmetic equalities match clingo"]
fn rules_over_ranges_with_arithmetic_equalities_match_clingo() {
    for case in every_case() {
        for written in [case.written, case.exchanged] {
            for source in [written.to_owned(), renamed(written)] {
                assert_eq!(answer_sets(&source), oracle::records(&source), "{source}");
            }
        }
    }
}
