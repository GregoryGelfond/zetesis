//! Numeric extrema are checked against full failing-subset implications.

use std::time::Instant;

use crate::support::aggregate_theories::{COMPARISONS, EXTREMA, copy, prefix, push, raw, snapshot};
use crate::support::worlds::{eval, interpretation};
use proptest::prelude::*;
use zetesis_algebra::{Cancellation, Stop};
use zetesis_ferraris::{
    AdmissionLimits, AggregateComparison as Comparison, AggregateElement as Element,
    AggregateErrorKind as Error, AggregateExtremum as Extremum, AggregateLimits, AggregateProfile,
    ExtremumBound as Bound, Interpretation, Limits, Node, Theory, append_extremum, models,
    models_reduct,
};

// Recursive evaluation is only the small independent test interpreter. It
// materializes neither the production topological mask nor its witness formula.

// The reference folds selected values directly. Its sentinel representation is
// outside both finite input and guard ranges; no threshold rewrite is shared.
fn value(extremum: Extremum, values: impl Iterator<Item = i32>) -> i128 {
    match extremum {
        Extremum::Min => values.map(i128::from).min().unwrap_or(i128::MAX),
        Extremum::Max => values.map(i128::from).max().unwrap_or(i128::MIN),
    }
}

fn holds(comparison: Comparison, value: i128, bound: Bound) -> bool {
    let bound = match bound {
        Bound::NegativeInfinity => i128::MIN,
        Bound::Number(number) => i128::from(number),
        Bound::PositiveInfinity => i128::MAX,
    };
    match comparison {
        Comparison::Eq => value == bound,
        Comparison::Ne => value != bound,
        Comparison::Lt => value < bound,
        Comparison::Le => value <= bound,
        Comparison::Gt => value > bound,
        Comparison::Ge => value >= bound,
    }
}

fn reference(
    elements: &[Element],
    extremum: Extremum,
    comparison: Comparison,
    bound: Bound,
) -> (zetesis_ferraris::FormulaNodes, usize) {
    let mut nodes = prefix();
    let mut root = 1;
    for subset in 0usize..(1 << elements.len()) {
        let selected = elements
            .iter()
            .enumerate()
            .filter(|(index, _)| subset & (1 << index) != 0)
            .map(|(_, element)| element.weight);
        if holds(comparison, value(extremum, selected), bound) {
            continue;
        }
        let mut antecedent = 1;
        let mut consequent = 0;
        for (index, element) in elements.iter().enumerate() {
            if subset & (1 << index) == 0 {
                consequent = push(
                    &mut nodes,
                    zetesis_ferraris::NodeView::Or(&[consequent, element.condition]),
                );
            } else {
                antecedent = push(
                    &mut nodes,
                    zetesis_ferraris::NodeView::And(&[antecedent, element.condition]),
                );
            }
        }
        let implication = push(
            &mut nodes,
            zetesis_ferraris::NodeView::Implies(antecedent, consequent),
        );
        root = push(
            &mut nodes,
            zetesis_ferraris::NodeView::And(&[root, implication]),
        );
    }
    (nodes, root)
}

fn verify(elements: &[Element], extremum: Extremum, comparison: Comparison, bound: Bound) {
    let input = prefix();
    let mut nodes = copy(&input);
    let built = append_extremum(
        &mut nodes,
        elements,
        extremum,
        comparison,
        bound,
        AggregateLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    let theory = Theory::new(
        2,
        nodes.into_parts(),
        vec![built.root()],
        AdmissionLimits::default(),
    )
    .unwrap();
    let (reference, root) = reference(elements, extremum, comparison, bound);
    for outer in 0..4 {
        let selected = elements
            .iter()
            .filter(|element| eval(input.view(), element.condition, outer, None))
            .map(|element| element.weight);
        let classical = holds(comparison, value(extremum, selected), bound);
        let candidate = interpretation(&theory, outer);
        assert_eq!(eval(reference.view(), root, outer, None), classical);
        assert_eq!(
            models(
                &theory,
                &candidate,
                Limits::default(),
                &Cancellation::default()
            )
            .unwrap(),
            classical,
            "classical: {elements:?}, {extremum:?}, {comparison:?}, {bound:?}, M={outer}"
        );
        // Include interpretations outside M as well as actual subset queries.
        for inner in 0..4 {
            let selected = elements
                .iter()
                .filter(|element| eval(input.view(), element.condition, inner, Some(outer)))
                .map(|element| element.weight);
            let expected = classical && holds(comparison, value(extremum, selected), bound);
            assert_eq!(eval(reference.view(), root, inner, Some(outer)), expected);
            assert_eq!(
                models_reduct(
                    &theory,
                    &candidate,
                    &interpretation(&theory, inner),
                    Limits::default(),
                    &Cancellation::default()
                )
                .unwrap(),
                expected,
                "reduct: {elements:?}, {extremum:?}, {comparison:?}, {bound:?}, M={outer}, J={inner}"
            );
        }
    }
}

#[test]
fn exhaustive_small_extrema_match_full_subset_implications_and_primitive_reducts() {
    for left in -2..=2 {
        for right in -2..=2 {
            for second_condition in [2, 3, 4, 5, 9, 10] {
                let elements = [
                    Element {
                        weight: left,
                        condition: 2,
                    },
                    Element {
                        weight: right,
                        condition: second_condition,
                    },
                ];
                for extremum in EXTREMA {
                    for comparison in COMPARISONS {
                        for bound in [
                            Bound::NegativeInfinity,
                            Bound::Number(-2),
                            Bound::Number(-1),
                            Bound::Number(0),
                            Bound::Number(1),
                            Bound::Number(2),
                            Bound::PositiveInfinity,
                        ] {
                            verify(&elements, extremum, comparison, bound);
                        }
                    }
                }
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(192))]

    #[test]
    fn generated_composite_conditions_preserve_frozen_extrema(
        entries in prop::collection::vec((-3i32..=3, 0usize..11), 0..=5),
        extremum in 0usize..2,
        comparison in 0usize..6,
        bound in prop_oneof![
            Just(Bound::NegativeInfinity),
            (-5i64..=5).prop_map(Bound::Number),
            Just(Bound::PositiveInfinity),
        ],
    ) {
        let elements: Vec<_> = entries.into_iter()
            .map(|(weight, condition)| Element { weight, condition }).collect();
        verify(&elements, EXTREMA[extremum], COMPARISONS[comparison], bound);
    }
}

#[test]
fn empty_tied_and_extreme_values_keep_infinities_distinct_from_finite_limits() {
    for extremum in EXTREMA {
        for comparison in COMPARISONS {
            for bound in [
                Bound::NegativeInfinity,
                Bound::Number(i64::MIN),
                Bound::Number(i64::from(i32::MIN)),
                Bound::Number(0),
                Bound::Number(i64::from(i32::MAX)),
                Bound::Number(i64::MAX),
                Bound::PositiveInfinity,
            ] {
                verify(&[], extremum, comparison, bound);
                for weight in [i32::MIN, 0, i32::MAX] {
                    verify(
                        &[
                            Element {
                                weight,
                                condition: 4,
                            },
                            Element {
                                weight,
                                condition: 3,
                            },
                            Element {
                                weight,
                                condition: 0,
                            },
                        ],
                        extremum,
                        comparison,
                        bound,
                    );
                }
            }
        }
    }
}

#[test]
fn linear_extrema_need_neither_subset_carriers_nor_threshold_rows() {
    for extremum in EXTREMA {
        let mut nodes = raw((0..4_096).map(Node::atom).collect());
        let elements: Vec<_> = (0..4_096)
            .map(|condition| Element {
                weight: if condition % 2 == 0 {
                    i32::MIN
                } else {
                    i32::MAX
                },
                condition,
            })
            .collect();
        let built = append_extremum(
            &mut nodes,
            &elements,
            extremum,
            Comparison::Ne,
            0,
            AggregateLimits {
                max_states: 0,
                max_subsets: 0,
                ..AggregateLimits::default()
            },
            &Cancellation::default(),
        )
        .unwrap();
        assert_eq!(built.profile(), AggregateProfile::Extremum);
        assert_eq!(built.statistics().states, 0);
        assert_eq!(built.statistics().subsets, 0);
        assert!(built.appended_nodes() <= 2 * elements.len() + 4);
        let theory = Theory::new(
            4_096,
            nodes.into_parts(),
            vec![built.root()],
            AdmissionLimits::default(),
        )
        .unwrap();
        let empty = Interpretation::new(&theory, []).unwrap();
        assert!(models(&theory, &empty, Limits::default(), &Cancellation::default()).unwrap());
    }
}

fn limited(elements: &[Element], limits: AggregateLimits) -> Error {
    let original = prefix();
    let mut nodes = copy(&original);
    let error = append_extremum(
        &mut nodes,
        elements,
        Extremum::Min,
        Comparison::Eq,
        1,
        limits,
        &Cancellation::default(),
    )
    .unwrap_err();
    assert_eq!(snapshot(&nodes), snapshot(&original));
    error.kind()
}

#[test]
fn inclusive_limits_and_failed_append_restore_every_prefix_node() {
    let elements = [
        Element {
            weight: 0,
            condition: 2,
        },
        Element {
            weight: 1,
            condition: 3,
        },
    ];
    let mut nodes = prefix();
    let built = append_extremum(
        &mut nodes,
        &elements,
        Extremum::Min,
        Comparison::Eq,
        1,
        AggregateLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    let exact = AggregateLimits {
        max_elements: elements.len(),
        max_nodes: nodes.view().len(),
        max_operands: nodes.parts().occurrences(),
        max_work: built.statistics().work,
        max_states: 0,
        max_subsets: 0,
    };
    let mut repeated = prefix();
    assert_eq!(
        append_extremum(
            &mut repeated,
            &elements,
            Extremum::Min,
            Comparison::Eq,
            1,
            exact,
            &Cancellation::default(),
        )
        .unwrap(),
        built
    );
    assert_eq!(snapshot(&repeated), snapshot(&nodes));
    assert_eq!(
        limited(
            &elements,
            AggregateLimits {
                max_elements: exact.max_elements - 1,
                ..exact
            }
        ),
        Error::ElementLimit
    );
    assert_eq!(
        limited(
            &elements,
            AggregateLimits {
                max_nodes: exact.max_nodes - 1,
                ..exact
            }
        ),
        Error::NodeLimit
    );
    assert_eq!(
        limited(
            &elements,
            AggregateLimits {
                max_work: exact.max_work - 1,
                ..exact
            }
        ),
        Error::WorkLimit
    );
}

#[test]
fn bad_conditions_and_topology_are_typed_failures_with_rollback() {
    assert_eq!(
        limited(
            &[Element {
                weight: 1,
                condition: usize::MAX
            }],
            AggregateLimits::default()
        ),
        Error::InvalidCondition { element: 0 }
    );
    let mut nodes = raw(vec![Node::implies(0, 0)]);
    let original = copy(&nodes);
    let error = append_extremum(
        &mut nodes,
        &[],
        Extremum::Max,
        Comparison::Eq,
        Bound::NegativeInfinity,
        AggregateLimits::default(),
        &Cancellation::default(),
    )
    .unwrap_err();
    assert_eq!(error.kind(), Error::InvalidPrefix { node: 0 });
    assert_eq!(snapshot(&nodes), snapshot(&original));
}

#[test]
fn cancelled_and_expired_empty_extrema_are_refusals_before_work() {
    let cancelled = Cancellation::default();
    cancelled.cancel();
    for (cancellation, expected) in [
        (cancelled, Stop::Cancelled),
        (
            Cancellation::with_deadline(Instant::now()).unwrap(),
            Stop::Deadline,
        ),
    ] {
        let mut nodes = zetesis_ferraris::FormulaNodes::default();
        let error = append_extremum(
            &mut nodes,
            &[],
            Extremum::Min,
            Comparison::Eq,
            Bound::PositiveInfinity,
            AggregateLimits {
                max_work: 0,
                ..AggregateLimits::default()
            },
            &cancellation,
        )
        .unwrap_err();
        assert_eq!(error.kind(), Error::Control(expected));
        assert_eq!(error.statistics().work, 0);
        assert!(nodes.view().is_empty());
        assert_eq!(nodes.parts().operands(), [] as [usize; 0]);
    }
}

#[test]
fn native_witness_rows_preserve_frozen_truth() {
    let elements = [2, 3, 4, 5].map(|condition| Element {
        weight: 1,
        condition,
    });
    let mut nodes = prefix();
    let build = append_extremum(
        &mut nodes,
        &elements,
        Extremum::Max,
        Comparison::Ge,
        1,
        AggregateLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    assert_eq!(
        nodes.view().node(build.root()).unwrap(),
        zetesis_ferraris::NodeView::Or(&[2, 3, 4, 5])
    );
    for kind in EXTREMA {
        for comparison in COMPARISONS {
            for bound in [0, 1, 2] {
                verify(&elements, kind, comparison, Bound::Number(bound));
            }
        }
    }
}

#[test]
fn native_witness_rows_obey_operand_admission() {
    let elements = [2, 3, 4, 5].map(|condition| Element {
        weight: 1,
        condition,
    });
    let compile = |nodes: &mut zetesis_ferraris::FormulaNodes, max_operands| {
        append_extremum(
            nodes,
            &elements,
            Extremum::Max,
            Comparison::Ge,
            1,
            AggregateLimits {
                max_operands,
                max_states: 0,
                ..AggregateLimits::default()
            },
            &Cancellation::default(),
        )
    };
    let mut full = prefix();
    let expected = compile(&mut full, usize::MAX).unwrap();
    let count = full.parts().occurrences();
    let mut exact = prefix();
    assert_eq!(compile(&mut exact, count).unwrap(), expected);
    assert_eq!(snapshot(&exact), snapshot(&full));
    let mut short = prefix();
    let before = snapshot(&short);
    let error = compile(&mut short, count - 1).unwrap_err();
    assert_eq!(error.kind(), Error::OperandLimit);
    assert_eq!(snapshot(&short), before);
}

#[test]
fn native_witness_work_refusals_restore_both_buffers() {
    let elements = [2, 3, 4, 5].map(|condition| Element {
        weight: 1,
        condition,
    });
    let compile = |nodes: &mut zetesis_ferraris::FormulaNodes, max_work| {
        append_extremum(
            nodes,
            &elements,
            Extremum::Max,
            Comparison::Ne,
            0,
            AggregateLimits {
                max_work,
                ..AggregateLimits::default()
            },
            &Cancellation::default(),
        )
    };
    let mut full = prefix();
    let work = compile(&mut full, u64::MAX).unwrap().statistics().work;
    assert_ne!(full.parts().operands(), [] as [usize; 0]);
    let mut reached_native_row = false;
    for max_work in 0..work {
        let mut nodes = prefix();
        let before = snapshot(&nodes);
        let error = compile(&mut nodes, max_work).unwrap_err();
        assert_eq!(error.kind(), Error::WorkLimit);
        assert_eq!(error.statistics().work, max_work);
        reached_native_row |= error.statistics().operands >= 6;
        assert_eq!(snapshot(&nodes), before);
    }
    assert!(reached_native_row);
}
