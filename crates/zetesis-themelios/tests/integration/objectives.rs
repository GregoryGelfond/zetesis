//! Lifted objectives score verified stable models without supplying support.

use std::collections::BTreeSet;
use zetesis_reference_support::{admit, formula, resource_limits};

use zetesis_algebra::Cancellation;
use zetesis_core::{Atom, AtomCatalog, Model, ValueLimits};
use zetesis_objective::{Score, evaluate};
use zetesis_stable::{Limits as SearchLimits, StableModels};
use zetesis_test_support::repository;
use zetesis_themelios::{
    AdmissionOptions, BundleAdmissionOptions, BundleLimits, ExpansionFailure, ExpansionLimits,
    ExpansionResource, FormulaFailure, FormulaLimits, FormulaResource, SourceBundle,
    admit_bundle_formula, admit_formula,
};

fn scored(
    theory: &zetesis_ferraris::Theory,
    atoms: &AtomCatalog,
    objectives: &zetesis_objective::ObjectiveProgram,
) -> Vec<(Model, Score)> {
    let cancellation = Cancellation::default();
    let mut search = StableModels::new(theory, SearchLimits::default(), cancellation.clone())
        .expect("SAT admission");
    let result = search
        .by_ref()
        .map(|candidate| {
            let candidate = candidate.expect("complete reduct-verified model");
            let model = Model::from_positions(atoms, candidate.atoms()).unwrap();
            let score = evaluate(
                objectives,
                &model,
                zetesis_objective::Limits::default(),
                &cancellation,
            )
            .expect("complete objective score")
            .score()
            .clone();
            (model, score)
        })
        .collect();
    assert!(
        search.exhausted(),
        "optimality requires complete stable-model exhaustion"
    );
    result
}
fn scores(source: &str) -> Vec<Vec<(i32, i64)>> {
    let admitted = formula(source);
    let mut scores: Vec<_> = scored(
        admitted.theory(),
        admitted.atom_catalog(),
        admitted.objectives(),
    )
    .into_iter()
    .map(|(_, score)| score.costs().to_vec())
    .collect();
    scores.sort();
    scores
}
fn expected_model(facts: &str) -> BTreeSet<Atom> {
    zetesis_reference_support::admit(facts, &FormulaLimits::default())
        .expect("expected scalar facts")
        .atoms()
        .iter()
        .map(|atom| {
            atom.to_atom(ValueLimits::default())
                .expect("external comparison identity")
        })
        .collect()
}

#[test]
fn task_allocation_graphs_have_complete_optimal_contracts() {
    let base = repository::corpus().join("instances/task-allocation/variant-01");
    let cases = [
        (
            "01-basic.lp",
            4,
            Some(5),
            20,
            "assigned_to(a1,t1). assigned_to(a2,t2). assigned_cost(a1,t1,3). assigned_cost(a2,t2,2).",
        ),
        (
            "02-agent-reuse.lp",
            8,
            Some(6),
            29,
            "assigned_to(a1,t1). assigned_to(a1,t2). assigned_to(a1,t3). assigned_cost(a1,t1,1). assigned_cost(a1,t2,2). assigned_cost(a1,t3,3).",
        ),
        (
            "03-selective-compatibility.lp",
            4,
            Some(10),
            26,
            "assigned_to(a2,t1). assigned_to(a3,t2). assigned_to(a1,t3). assigned_cost(a2,t1,2). assigned_cost(a3,t2,3). assigned_cost(a1,t3,5).",
        ),
        ("04-no-compatible-agent-unsat.lp", 0, None, 17, ""),
        (
            "05-larger-mix.lp",
            81,
            Some(9),
            55,
            "assigned_to(a3,t1). assigned_to(a1,t2). assigned_to(a2,t3). assigned_to(a3,t4). assigned_cost(a3,t1,2). assigned_cost(a1,t2,3). assigned_cost(a2,t3,1). assigned_cost(a3,t4,3).",
        ),
    ];
    for (path, count, cost, possible, expected) in cases {
        let bundle = SourceBundle::load(base.join(path), BundleLimits::default())
            .expect("correctness include graph");
        let admitted = admit_bundle_formula(
            bundle,
            BundleAdmissionOptions::default(),
            ExpansionLimits::default(),
            FormulaLimits::default(),
        )
        .unwrap_or_else(|error| panic!("{path}: {error}"));
        assert_eq!(
            admitted.atoms().len(),
            possible,
            "{path}: relational support, not the full D product"
        );
        assert_eq!(admitted.objectives().templates().len(), 1);
        assert_eq!(admitted.objective_origins().len(), 1);
        assert_eq!(admitted.objective_declarations().len(), 1);
        for origin in admitted.objective_origins().iter().flatten() {
            assert!(
                admitted
                    .bundle()
                    .get(origin.location().expect("parsed source").source)
                    .expect("original objective source")
                    .path()
                    .ends_with("corpus/domains/task-allocation/variant-01.lp")
            );
        }
        let models = scored(
            admitted.theory(),
            admitted.atom_catalog(),
            admitted.objectives(),
        );
        assert_eq!(models.len(), count, "{path}: all stable models exhausted");
        if let Some(cost) = cost {
            let best = models
                .iter()
                .map(|(_, score)| score.costs()[0].1)
                .min()
                .expect("satisfiable");
            assert_eq!(best, cost, "{path}: complete optimum");
            let optimal: Vec<_> = models
                .iter()
                .filter(|(_, score)| score.costs() == [(0, cost)])
                .collect();
            assert_eq!(optimal.len(), 1, "{path}: complete optimal count");
            let shown: BTreeSet<_> = optimal[0]
                .0
                .atoms()
                .iter()
                .filter(|atom| admitted.metadata().output().includes(*atom))
                .map(|atom| atom.to_atom(ValueLimits::default()).unwrap())
                .collect();
            assert_eq!(
                shown,
                expected_model(expected),
                "{path}: full optimal display contract"
            );
        } else {
            assert_eq!(
                models,
                [] as [(zetesis_core::Model, zetesis_objective::Score); 0]
            );
        }
    }
}

#[test]
fn repeated_enabled_tuples_coalesce_across_source_elements_and_statements() {
    assert_eq!(scores("a. b. #minimize{3,x:a;3,x:b}."), vec![vec![(0, 3)]]);
    assert_eq!(
        scores("a. #minimize{3,x:a}. #minimize{3,x:a}."),
        vec![vec![(0, 3)]]
    );
    assert_eq!(
        scores("a. b. #minimize{3,x:a;3,y:b;4,x:b}."),
        vec![vec![(0, 10)]]
    );
    assert_eq!(scores("d(1..2). #minimize{3,x:d(X)}."), vec![vec![(0, 3)]]);
}

#[test]
fn merged_objective_templates_keep_every_original_declaration_span() {
    let admitted = formula("a. #minimize{1:a}. #minimize{1:a}.");
    assert_eq!(admitted.objectives().templates().len(), 1);
    assert_eq!(admitted.objective_declarations().len(), 2);
    let spans = &admitted.objective_origins()[0];
    assert!(
        admitted
            .objective_declarations()
            .iter()
            .all(|location| spans.contains(location))
    );
    for location in admitted.objective_declarations() {
        assert_eq!(
            admitted
                .source()
                .expect("source input")
                .slice(location.location().expect("parsed source").span)
                .expect("original declaration"),
            "#minimize{1:a}."
        );
    }
}

#[test]
fn priorities_zero_weights_cancellation_and_inactive_models_keep_fixed_slots() {
    assert_eq!(scores("{a}. :- a. #minimize{1@7,k:a}."), vec![vec![(7, 0)]]);
    assert_eq!(
        scores("a. #minimize{0@9,k:a;7@1,j:a}."),
        vec![vec![(9, 0), (1, 7)]]
    );
    assert_eq!(
        scores("a. #minimize{3@7,k:a;-3@7,j:a}."),
        vec![vec![(7, 0)]]
    );
    assert_eq!(
        scores("{a}. #minimize{-3:a}."),
        vec![vec![(0, -3)], vec![(0, 0)]]
    );
    assert_eq!(
        scores("{a}. :- not a. #minimize{1@2,k:a}."),
        vec![vec![(2, 1)]]
    );
}

#[test]
fn objective_declarations_survive_while_unreachable_priority_slots_disappear() {
    for source in [
        "#minimize{}.",
        "#minimize{3:a}.",
        "a :- a. #minimize{3@9,x:a}.",
        "d(1). #minimize{3@7,x:d(X),X!=1}.",
    ] {
        let admitted = formula(source);
        assert!(!admitted.objectives().is_present(), "{source}");
        assert_eq!(
            admitted.objective_origins(),
            [] as [Vec<zetesis_themelios::ProgramSite>; 0]
        );
        assert_eq!(admitted.objective_declarations().len(), 1);
    }
    let admitted = formula("a. #minimize{0:a;7@2:b}.");
    assert!(admitted.objectives().is_present());
    assert_eq!(admitted.objectives().priorities(), &[0]);
}

#[test]
fn objective_conditions_bind_scalars_without_adding_logical_support() {
    assert_eq!(
        scores("d(a,2;b,5). {p(X)} :- d(X,C). #minimize{C,X:p(X),d(X,C)}."),
        vec![vec![(0, 0)], vec![(0, 2)], vec![(0, 5)], vec![(0, 7)]]
    );
    let admitted = formula("a :- a. #minimize{1:a}.");
    assert_eq!(
        scored(
            admitted.theory(),
            admitted.atom_catalog(),
            admitted.objectives()
        )
        .len(),
        1
    );
    assert!(admitted.atoms().is_empty());
}

#[test]
fn original_objective_budgets_count_occurrences_before_canonicalization() {
    let limits = resource_limits::formula(FormulaResource::ObjectiveElements, 1);
    let error = admit("a. #minimize{1:a;1:a}.", &limits).expect_err("raw objective element budget");
    assert!(matches!(
        error,
        FormulaFailure::Limit {
            resource: FormulaResource::ObjectiveElements,
            ..
        }
    ));
    let limits =
        resource_limits::formula_objective(zetesis_objective::AdmissionResource::TupleWidth, 1);
    assert!(
        matches!(
            admit("#minimize{1,a,b:p}.", &limits),
            Err(FormulaFailure::Objective { .. })
        ),
        "independent objective admission runs even for unreachable conditions"
    );
}

#[test]
fn unsupported_objective_syntax_and_unsafe_variables_are_typed_refusals() {
    for source in ["#minimize{X:a}.", "d(1). #minimize{Y+1:d(X)}."] {
        assert!(
            admit(source, &FormulaLimits::default()).is_err(),
            "{source}"
        );
    }
}

#[test]
fn malformed_arithmetic_and_limits_keep_their_typed_refusals() {
    for source in ["p(1/0).", "p(2147483647+1)."] {
        let error =
            zetesis_reference_support::admit(source, &FormulaLimits::default()).unwrap_err();
        assert!(
            matches!(
                error,
                FormulaFailure::Expansion(ExpansionFailure::Evaluation { .. })
            ),
            "{source}"
        );
    }
    let error = zetesis_reference_support::admit("p(.", &FormulaLimits::default()).unwrap_err();
    assert!(matches!(
        error,
        FormulaFailure::Expansion(ExpansionFailure::Admission(
            zetesis_themelios::AdmissionFailure::Syntax(_)
        ))
    ));
    let error = admit_formula(
        "p(1..3).".into(),
        AdmissionOptions::default(),
        resource_limits::expansion(ExpansionResource::Templates, 1),
        FormulaLimits::default(),
    )
    .unwrap_err();
    assert!(matches!(
        error,
        FormulaFailure::Expansion(ExpansionFailure::Limit {
            resource: ExpansionResource::Templates,
            limit: 1,
            observed: 3,
            ..
        })
    ));
}
