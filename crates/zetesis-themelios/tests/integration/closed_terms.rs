//! The value of a closed term, evaluated as admission evaluates one but for
//! a remainder of the least integer by -1, which has no value here.

use themelios_base::source::{Source, SourceId};
use themelios_program::raise::raise_term;
use themelios_program::term::{EvalError, Term};
use themelios_syntax::dialect::Dialect;
use themelios_syntax::lexer::Lexer;
use themelios_syntax::parse::{NestingLimit, parse_term};
use zetesis_core::{Sign, Value, ValueLimits, ValueNode};
use zetesis_themelios::{ClosedTermError, closed_value};

fn term(text: &str) -> Term {
    let source = Source::new(SourceId::new(0), text.to_owned()).unwrap();
    let parse = parse_term(&Lexer::new(&source, Dialect::Clingo), NestingLimit::DEFAULT);
    assert!(!parse.has_errors(), "{text} parses");
    raise_term(&parse).0.unwrap()
}

fn structured(nodes: Vec<ValueNode>) -> Value {
    Value::from_nodes(nodes, ValueLimits::default()).unwrap()
}

fn function(name: &str, sign: Sign, arity: usize) -> ValueNode {
    ValueNode::Function {
        name: name.into(),
        sign,
        arity,
    }
}

#[test]
fn arithmetic_in_a_closed_term_is_evaluated() {
    assert_eq!(
        closed_value(&term("f(1+1)")).unwrap(),
        structured(vec![function("f", Sign::Positive, 1), ValueNode::Number(2)])
    );
}

#[test]
fn a_negated_function_takes_the_opposite_sign() {
    assert_eq!(
        closed_value(&term("-g(a)")).unwrap(),
        structured(vec![
            function("g", Sign::Negative, 1),
            ValueNode::Symbol("a".into())
        ])
    );
}

#[test]
fn a_negated_function_nested_in_a_term_takes_the_opposite_sign() {
    assert_eq!(
        closed_value(&term("f(-g(a))")).unwrap(),
        structured(vec![
            function("f", Sign::Positive, 1),
            function("g", Sign::Negative, 1),
            ValueNode::Symbol("a".into())
        ])
    );
}

#[test]
fn a_negated_constant_is_a_negative_constant() {
    assert_eq!(
        closed_value(&term("-a")).unwrap(),
        structured(vec![function("a", Sign::Negative, 0)])
    );
}

#[test]
fn a_negated_sum_is_a_negative_number() {
    assert_eq!(closed_value(&term("-(2+3)")).unwrap(), Value::Number(-5));
}

#[test]
fn an_interval_is_refused() {
    assert!(matches!(
        closed_value(&term("1..3")),
        Err(ClosedTermError::Evaluation(_))
    ));
}

#[test]
fn a_variable_is_refused() {
    assert!(matches!(
        closed_value(&term("f(X)")),
        Err(ClosedTermError::Evaluation(_))
    ));
}

#[test]
fn an_external_call_is_refused() {
    assert!(matches!(
        closed_value(&term("@g(1)")),
        Err(ClosedTermError::Evaluation(_))
    ));
}

#[test]
fn a_sign_applies_to_a_function_after_its_arguments_are_evaluated() {
    // elenctic 1.1.0 reads `p(-f(1+1))` as `p(-f(2))`.
    assert_eq!(
        closed_value(&term("-f(1+1)")).unwrap(),
        structured(vec![function("f", Sign::Negative, 1), ValueNode::Number(2)])
    );
}

#[test]
fn a_remainder_of_the_least_integer_by_minus_one_has_no_closed_value() {
    // A program gives this remainder 0. A contract claim reads it as
    // elenctic 1.1.0 does, with no value.
    assert!(matches!(
        closed_value(&term("(-2147483647-1)\\(-1)")),
        Err(ClosedTermError::Evaluation(EvalError::Overflow))
    ));
}

#[test]
fn a_term_without_a_closed_value_says_so() {
    let error = closed_value(&term("X + 1")).unwrap_err();
    assert!(
        error.to_string().starts_with("term has no closed value: "),
        "{error}"
    );
}
