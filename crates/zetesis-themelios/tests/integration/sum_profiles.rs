//! Positive sums and ignored tuple contributions retain original reduct semantics.
use crate::support::source_cases;
use zetesis_reference_support::{admit, exhaustive, resource_limits};

use zetesis_themelios::{FormulaLimits, FormulaResource};

fn cases() -> Vec<source_cases::Case> {
    source_cases::cases(include_str!("../fixtures/sum-profiles.jsonl"))
}

#[test]
fn sum_profiles_preserve_complete_models_and_every_objective_cost() {
    let cases = cases();
    assert_eq!(cases.len(), 274);
    assert_eq!(
        cases.iter().map(|case| case.records.len()).sum::<usize>(),
        1_018
    );
    for case in cases {
        let input = admit(&case.source, &FormulaLimits::default())
            .unwrap_or_else(|error| panic!("{}: {error}\n{}", case.name, case.source));
        assert_eq!(
            exhaustive(&input),
            case.records,
            "{}: {}",
            case.name,
            case.source
        );
    }
}

#[test]
fn ignored_weights_do_not_relax_scope_or_resource_checks() {
    for source in [
        "n(N) :- N = #sum+ { -2,X }.",
        "n(N) :- N = #sum { foo,X }.",
        "n(N) :- N = #sum+ { 2,X : p(Y) }.",
    ] {
        assert_ne!(
            admit(source, &FormulaLimits::default())
                .unwrap_err()
                .diagnostics(),
            [] as [themelios_base::diagnostic::Diagnostic; 0]
        );
    }
    for function in ["sum", "sum+"] {
        let source = format!("n(N) :- N = #{function} {{ foo,k; -2,j; 3,l }}.");
        for limits in [
            resource_limits::formula(FormulaResource::AssignmentValues, 0),
            resource_limits::formula(FormulaResource::AggregateCacheRows, 0),
            resource_limits::formula(FormulaResource::AggregateCacheRoots, 0),
            resource_limits::formula(FormulaResource::Work, 0),
        ] {
            assert_ne!(
                admit(&source, &limits).unwrap_err().diagnostics(),
                [] as [themelios_base::diagnostic::Diagnostic; 0]
            );
        }
    }
}

#[test]
#[ignore = "requires clingo: recorded sum profiles match fresh clingo; 274 bounded complete source comparisons"]
fn recorded_sum_profiles_match_fresh_clingo() {
    source_cases::clingo_matches_every_case(&cases());
}
