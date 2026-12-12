//! Questions put to a complete family of answer sets: elenctic's three-valued
//! ground queries and their bindings (elenctic 1.1.0, "Semantics").

use zetesis_core::{Atom, Model, Predicate, Sign, Value, ValueLimits, ValueNode};
use zetesis_solve::QueryAnswer;
use zetesis_solve::query::{Literal, Part, Pattern, PatternNode, QueryError, answer, bindings};

fn atom(sign: Sign, name: &str, values: Vec<Value>) -> Atom {
    Atom::new(
        Predicate::with_sign(name, values.len(), sign).unwrap(),
        values,
    )
    .unwrap()
}
fn p(value: i32) -> Atom {
    atom(Sign::Positive, "p", vec![Value::Number(value)])
}
fn not_p(value: i32) -> Atom {
    atom(Sign::Negative, "p", vec![Value::Number(value)])
}
fn q(value: i32) -> Atom {
    atom(Sign::Positive, "q", vec![Value::Number(value)])
}
fn model(atoms: Vec<Atom>) -> Model {
    Model::new(atoms).unwrap()
}
fn holds(atom: Atom) -> Literal {
    Literal::holds(atom)
}
fn variable(name: &str, arity: usize, id: usize) -> Pattern {
    let arguments = (0..arity)
        .map(|_| vec![PatternNode::Variable(id)])
        .collect();
    Pattern::new(Predicate::new(name, arity).unwrap(), arguments).unwrap()
}
fn one(name: &str) -> Pattern {
    variable(name, 1, 0)
}
fn numbers(values: &[i32]) -> Vec<Vec<Value>> {
    values
        .iter()
        .map(|&value| vec![Value::Number(value)])
        .collect()
}
fn ask(family: &[Model], query: &[Literal]) -> Option<QueryAnswer> {
    answer(family, query).unwrap()
}

#[test]
fn a_literal_true_in_every_answer_set_is_yes() {
    let family = [model(vec![p(1)]), model(vec![p(1), q(2)])];
    assert_eq!(ask(&family, &[holds(p(1))]), Some(QueryAnswer::Yes));
}

#[test]
fn a_literal_whose_contrary_holds_everywhere_is_no() {
    let family = [model(vec![not_p(1)]), model(vec![not_p(1), q(2)])];
    assert_eq!(ask(&family, &[holds(p(1))]), Some(QueryAnswer::No));
}

#[test]
fn a_literal_neither_present_nor_contradicted_is_unknown() {
    let family = [model(vec![q(2)])];
    assert_eq!(ask(&family, &[holds(p(1))]), Some(QueryAnswer::Unknown));
}

#[test]
fn answer_sets_that_disagree_on_a_literal_give_unknown() {
    let family = [model(vec![p(1)]), model(vec![not_p(1)])];
    assert_eq!(ask(&family, &[holds(p(1))]), Some(QueryAnswer::Unknown));
}

#[test]
fn not_before_an_underived_literal_is_yes() {
    // `p(1)` alone would be unknown here; `not p(1)` is true without it.
    let family = [model(vec![q(2)])];
    assert_eq!(ask(&family, &[Literal::not(p(1))]), Some(QueryAnswer::Yes));
}

#[test]
fn not_before_a_literal_that_holds_is_no() {
    let family = [model(vec![p(1)])];
    assert_eq!(ask(&family, &[Literal::not(p(1))]), Some(QueryAnswer::No));
}

#[test]
fn a_conjunction_with_a_false_part_is_no() {
    let family = [model(vec![p(1), not_p(2)])];
    let query = [holds(p(1)), holds(p(2))];
    assert_eq!(ask(&family, &query), Some(QueryAnswer::No));
}

#[test]
fn a_conjunction_with_an_unknown_part_and_no_false_one_is_unknown() {
    let family = [model(vec![p(1)])];
    let query = [holds(p(1)), holds(p(2))];
    assert_eq!(ask(&family, &query), Some(QueryAnswer::Unknown));
}

#[test]
fn an_empty_family_gives_no_answer() {
    assert_eq!(ask(&[], &[holds(p(1))]), None);
}

#[test]
fn a_pattern_binds_each_value_true_everywhere_as_yes() {
    let family = [model(vec![p(1), p(2)]), model(vec![p(1), p(2), q(3)])];
    let found = bindings(&family, &[Part::holds(one("p"))], ValueLimits::default())
        .unwrap()
        .unwrap();
    assert_eq!(found.yes(), numbers(&[1, 2]).as_slice());
}

#[test]
fn an_instance_whose_contrary_holds_everywhere_binds_as_no() {
    let family = [model(vec![p(1), not_p(3)])];
    let found = bindings(&family, &[Part::holds(one("p"))], ValueLimits::default())
        .unwrap()
        .unwrap();
    assert_eq!(found.no(), numbers(&[3]).as_slice());
}

#[test]
fn an_instance_true_in_some_answer_sets_only_binds_as_unknown() {
    let family = [model(vec![p(1)]), model(vec![p(2)])];
    let found = bindings(&family, &[Part::holds(one("p"))], ValueLimits::default())
        .unwrap()
        .unwrap();
    assert_eq!(found.unknown(), numbers(&[1, 2]).as_slice());
}

#[test]
fn two_parts_join_on_their_shared_variable() {
    // `X = 1` is no candidate: no answer set entertains `q(1)`.
    let family = [model(vec![p(1), p(2), q(2)])];
    let parts = [Part::holds(one("p")), Part::holds(one("q"))];
    let found = bindings(&family, &parts, ValueLimits::default())
        .unwrap()
        .unwrap();
    assert_eq!(
        (found.yes(), found.no(), found.unknown()),
        (numbers(&[2]).as_slice(), &[][..], &[][..])
    );
}

#[test]
fn a_part_under_not_answers_candidates_without_adding_any() {
    let family = [model(vec![p(1), p(2), q(2)])];
    let parts = [Part::holds(one("p")), Part::not(one("q"))];
    let found = bindings(&family, &parts, ValueLimits::default())
        .unwrap()
        .unwrap();
    assert_eq!(
        (found.yes(), found.no()),
        (numbers(&[1]).as_slice(), numbers(&[2]).as_slice())
    );
}

#[test]
fn a_variable_nested_in_a_function_binds_the_matching_subterm() {
    let f = |first: ValueNode, second: ValueNode| {
        Value::from_nodes(
            vec![
                ValueNode::Function {
                    name: "f".into(),
                    sign: Sign::Positive,
                    arity: 2,
                },
                first,
                second,
            ],
            ValueLimits::default(),
        )
        .unwrap()
    };
    let r = |value| atom(Sign::Positive, "r", vec![value]);
    let family = [model(vec![
        r(f(ValueNode::Number(1), ValueNode::Symbol("a".into()))),
        r(f(ValueNode::Number(2), ValueNode::Symbol("b".into()))),
    ])];
    // `r(f(X, a))` binds `X = 1` only: `f(2, b)` differs at `a`.
    let pattern = Pattern::new(
        Predicate::new("r", 1).unwrap(),
        vec![vec![
            PatternNode::Value(ValueNode::Function {
                name: "f".into(),
                sign: Sign::Positive,
                arity: 2,
            }),
            PatternNode::Variable(0),
            PatternNode::Value(ValueNode::Symbol("a".into())),
        ]],
    )
    .unwrap();
    let found = bindings(&family, &[Part::holds(pattern)], ValueLimits::default())
        .unwrap()
        .unwrap();
    assert_eq!(found.yes(), numbers(&[1]).as_slice());
}

#[test]
fn a_repeated_variable_binds_only_equal_arguments() {
    let s = |left, right| {
        atom(
            Sign::Positive,
            "s",
            vec![Value::Number(left), Value::Number(right)],
        )
    };
    let family = [model(vec![s(1, 1), s(1, 2)])];
    let found = bindings(
        &family,
        &[Part::holds(variable("s", 2, 0))],
        ValueLimits::default(),
    )
    .unwrap()
    .unwrap();
    assert_eq!(found.yes(), numbers(&[1]).as_slice());
}

#[test]
fn bindings_of_two_variables_are_tuples_in_variable_order() {
    let s = |left, right| {
        atom(
            Sign::Positive,
            "s",
            vec![Value::Number(left), Value::Number(right)],
        )
    };
    let family = [model(vec![s(1, 2)])];
    let pattern = Pattern::new(
        Predicate::new("s", 2).unwrap(),
        vec![
            vec![PatternNode::Variable(1)],
            vec![PatternNode::Variable(0)],
        ],
    )
    .unwrap();
    let found = bindings(&family, &[Part::holds(pattern)], ValueLimits::default())
        .unwrap()
        .unwrap();
    assert_eq!(found.yes(), &[vec![Value::Number(2), Value::Number(1)]][..]);
}

#[test]
fn a_variable_only_under_not_is_refused() {
    let family = [model(vec![p(1)])];
    let parts = [
        Part::holds(variable("p", 1, 0)),
        Part::not(variable("q", 1, 1)),
    ];
    assert!(matches!(
        bindings(&family, &parts, ValueLimits::default()),
        Err(QueryError::Unbound { variable: 1 })
    ));
}

#[test]
fn a_pattern_with_the_wrong_number_of_arguments_is_refused() {
    let refused = Pattern::new(
        Predicate::new("p", 2).unwrap(),
        vec![vec![PatternNode::Variable(0)]],
    );
    assert!(matches!(refused, Err(QueryError::Shape)));
}

#[test]
fn an_argument_that_is_not_one_term_is_refused() {
    let refused = Pattern::new(
        Predicate::new("p", 1).unwrap(),
        vec![vec![PatternNode::Variable(0), PatternNode::Variable(1)]],
    );
    assert!(matches!(refused, Err(QueryError::Shape)));
}

#[test]
fn a_pattern_that_no_atom_matches_binds_nothing() {
    let family = [model(vec![q(1)])];
    let found = bindings(&family, &[Part::holds(one("p"))], ValueLimits::default())
        .unwrap()
        .unwrap();
    assert!(found.yes().is_empty() && found.no().is_empty() && found.unknown().is_empty());
}

#[test]
fn a_positive_constant_atom_is_shown_as_a_constant() {
    let shown = zetesis_solve::query::shown_value(
        &atom(Sign::Positive, "q", vec![]),
        ValueLimits::default(),
    )
    .unwrap();
    assert_eq!(shown, Value::Symbol("q".into()));
}

#[test]
fn a_classically_negated_atom_is_shown_as_a_negative_constructor() {
    let shown = zetesis_solve::query::shown_value(&not_p(1), ValueLimits::default()).unwrap();
    let expected = Value::from_nodes(
        vec![
            ValueNode::Function {
                name: "p".into(),
                sign: Sign::Negative,
                arity: 1,
            },
            ValueNode::Number(1),
        ],
        ValueLimits::default(),
    )
    .unwrap();
    assert_eq!(shown, expected);
}
