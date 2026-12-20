use super::*;
use std::collections::BTreeSet;
use zetesis_reference_support as reference;
use zetesis_reference_support::{prepare, prepared};

#[test]
fn normal_arithmetic_preserves_eager_and_hybrid_families() {
    let source = include_str!("../../fixtures/column-totality/normal-selection.lp");
    let eager = prepared(source).ground().unwrap();
    let hybrid = hybrid(source);
    assert_eq!(
        hybrid.streamed_templates(),
        1,
        "the original remainder constraint is streamed"
    );
    let expected: BTreeSet<BTreeSet<String>> = [
        &[][..],
        &["p(9,3)"][..],
        &["p(5,2)", "kept(5,2)"][..],
        &["p(9,3)", "p(5,2)", "kept(5,2)"][..],
    ]
    .into_iter()
    .map(|atoms| atoms.iter().map(|atom| (*atom).to_owned()).collect())
    .collect();
    let eager = reference::exhaustive(&eager)
        .into_iter()
        .map(|(atoms, cost)| {
            assert!(cost.is_none());
            atoms
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(expected, eager);
    assert_eq!(expected, full_family(&hybrid));
}

#[test]
fn false_bodies_do_not_evaluate_generated_heads() {
    let source = include_str!("../../fixtures/column-totality/false-generated-head.lp");
    let expected = BTreeSet::from([BTreeSet::from(["d(0)".to_owned(), "e(1)".to_owned()])]);
    let eager = prepared(source).ground().unwrap();
    let hybrid = hybrid(source);
    let eager = reference::exhaustive(&eager)
        .into_iter()
        .map(|(atoms, cost)| {
            assert!(cost.is_none());
            atoms
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(expected, eager);
    assert_eq!(expected, full_family(&hybrid));
}

#[test]
fn normal_siblings_warn_once_for_their_statement() {
    // The pool's alternative X/X divides by zero at the one row and is
    // omitted; its alternative X/Y is defined and false there. Both routes
    // keep one warning, located at the rule as written, pool included.
    let source = include_str!("../../fixtures/column-totality/normal-sibling-warning.lp");
    let rule = "p(X):-d(X),e(Y),X/(Y;X)=1.";
    let eager = prepared(source).ground().unwrap();
    let hybrid = hybrid(source);
    assert_eq!(zero_divisor_statement(&eager), rule);
    assert_eq!(zero_divisor_statement(&hybrid), rule);
    assert_eq!(
        full_family(&hybrid),
        BTreeSet::from([BTreeSet::from(["d(0)".to_owned(), "e(1)".to_owned()])])
    );
}

#[test]
fn independent_fatal_arithmetic_keeps_its_source_site() {
    use zetesis_themelios::observation::EvaluationError;
    for (source, expected) in [
        (
            "d(0).e(1).p(X):-d(X),e(Y),Y/X=1,(2147483647+Y)*Y=0.",
            EvaluationError::Overflow,
        ),
        (
            "d(a).e(1).p(X):-d(X),e(Y),X*Y=0.",
            EvaluationError::Undefined,
        ),
    ] {
        for hybrid in [false, true] {
            let prepared = prepared(source);
            let result = if hybrid {
                prepared.ground_hybrid().map(|_| ())
            } else {
                prepared.ground().map(|_| ())
            };
            let error = result.unwrap_err();
            assert!(
                matches!(&error, FormulaFailure::Expansion(ExpansionFailure::Evaluation { error, .. }) if *error == expected)
            );
            let diagnostics = error.diagnostics();
            assert_ne!(
                diagnostics,
                [] as [themelios_base::diagnostic::Diagnostic; 0]
            );
            for diagnostic in diagnostics {
                let span = diagnostic.primary().location.span;
                let start = usize::try_from(span.start().get()).unwrap();
                let end = usize::try_from(span.end().get()).unwrap();
                assert_eq!(
                    source.get(start..end),
                    source.get(source.find("p(X)").unwrap()..)
                );
            }
        }
    }
}

#[test]
fn total_body_evidence_does_not_supply_a_head_binding() {
    let source = "d(1).e(1).p(Z):-d(X),e(Y),X/Y=1.";
    let result = prepare(source).and_then(zetesis_themelios::PreparedFormula::ground);
    assert!(matches!(result, Err(FormulaFailure::UnsafeVariable { .. })));
}
