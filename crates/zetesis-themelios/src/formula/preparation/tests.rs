//! The deferred owner moves real source identity and accepted accounting.
use super::PreparedFormula;
use crate::formula_support::{Computation, Counters, Support};
use crate::grounding_observer::Work;
use crate::test_support::prepared;
use crate::{
    AdmissionOptions, ExpansionFailure, ExpansionLimits, ExpansionResource, FormulaFailure,
    FormulaLimits, FormulaResource, PreparedFormulaBundle, prepare_formula,
};
use zetesis_core::{Value, ValueNodeRef, catalog::TermKey};

const SOURCE: &str = "p(1). q(X) :- p(X). :- q(2).";
const RETAINED: &str = "identity admitted before materialization";

fn prepared_with_identity() -> (PreparedFormula, TermKey) {
    let mut prepared = prepared(SOURCE);
    let preparation = &mut prepared.preparation;
    let mut counters =
        Counters::resume(std::mem::take(&mut preparation.accounting), Work::default());
    let location = preparation.location;
    let key = {
        let (relations, mut append) = preparation
            .catalog
            .split(&preparation.limits, &mut counters, location)
            .unwrap();
        let support =
            Support::indexed(&relations, &preparation.limits, &counters, location).unwrap();
        let mut computation = Computation::new(&mut append, &support);
        let value = Value::String(RETAINED.into());
        let key = computation
            .import(
                (&value).into(),
                &preparation.limits,
                &mut counters,
                location,
            )
            .unwrap();
        counters
            .generated(&key, &computation, &preparation.limits, location)
            .unwrap();
        key
    };
    preparation.accounting = counters.into_accounting();
    assert!(preparation.accounting.work > 0);
    (prepared, key)
}

#[test]
fn moved_preparation_preserves_source_identity_through_both_public_doors() {
    fn requires_send<T: Send>() {}
    requires_send::<PreparedFormula>();
    requires_send::<PreparedFormulaBundle>();
    for hybrid in [false, true] {
        let (prepared, key) = prepared_with_identity();
        // The owner, its generated history and the original scoped key cross the
        // boundary together; the final reader must accept that original key.
        std::thread::spawn(move || {
            let original = std::ptr::from_ref(prepared.original_program());
            let catalog = if hybrid {
                let result = prepared.ground_hybrid().unwrap();
                assert_eq!(result.source().unwrap().text(), SOURCE);
                assert_eq!(std::ptr::from_ref(result.original_program()), original);
                result.atom_catalog().clone()
            } else {
                let result = prepared.ground().unwrap();
                assert_eq!(result.source().expect("source input").text(), SOURCE);
                assert_eq!(std::ptr::from_ref(result.original_program()), original);
                result.atom_catalog().clone()
            };
            assert_eq!(
                catalog.read().term(&key).unwrap().descriptor(),
                ValueNodeRef::String(RETAINED)
            );
            assert!(
                catalog
                    .atoms()
                    .iter()
                    .any(|atom| atom.predicate().name() == "p")
            );
            assert!(
                catalog
                    .atoms()
                    .iter()
                    .any(|atom| atom.predicate().name() == "q")
            );
        })
        .join()
        .unwrap();
    }
}

#[test]
fn grounding_cannot_reset_work_accepted_before_the_handoff() {
    for hybrid in [false, true] {
        let (mut prepared, _key) = prepared_with_identity();
        // Seal this private fixture's allowance exactly at its real admission
        // receipt. Both public materialization doors must refuse their next tick.
        let accepted = prepared.preparation.accounting.work;
        prepared.preparation.limits.max_work = accepted;
        let error = if hybrid {
            prepared.ground_hybrid().unwrap_err()
        } else {
            prepared.ground().unwrap_err()
        };
        assert!(matches!(error, FormulaFailure::Limit {
            resource: FormulaResource::Work, limit, observed, ..
        } if limit == u128::from(accepted) && observed == u128::from(accepted) + 1));
    }
}

#[test]
fn grounding_retains_an_independent_scalar_budget_charge() {
    let source = "p(f(\"x\")). q(X) :- p(f(X)).";
    for hybrid in [false, true] {
        let prepare = |expansion| {
            prepare_formula(
                source.into(),
                AdmissionOptions::default(),
                expansion,
                FormulaLimits::default(),
            )
            .unwrap()
        };
        let finish = |prepared: PreparedFormula| {
            if hybrid {
                prepared
                    .ground_hybrid()
                    .map(|result| *result.expansion_usage())
            } else {
                prepared.ground().map(|result| *result.expansion_usage())
            }
        };
        let prepared = prepare(ExpansionLimits::default());
        let accepted = prepared.preparation.budget.usage().scalar_bytes;
        let baseline = finish(prepared).unwrap();
        assert!(accepted > 0);
        assert!(baseline.scalar_bytes > accepted);

        // This accepted byte is independent of the materialization path that
        // supplies the baseline. Resetting both paths cannot erase the delta.
        let charge = |prepared: &mut PreparedFormula| {
            let preparation = &mut prepared.preparation;
            assert_eq!(preparation.budget.usage().scalar_bytes, accepted);
            preparation
                .budget
                .charge(ExpansionResource::ScalarBytes, 1, preparation.location)
                .unwrap();
            assert_eq!(preparation.budget.usage().scalar_bytes, accepted + 1);
        };
        let mut prepared = prepare(ExpansionLimits::default());
        charge(&mut prepared);
        let mut expected = baseline;
        expected.scalar_bytes += 1;
        assert_eq!(finish(prepared).unwrap(), expected);

        // The same retained byte also crosses the exact successful ceiling.
        let mut prepared = prepare(ExpansionLimits {
            max_scalar_bytes: baseline.scalar_bytes,
            ..ExpansionLimits::default()
        });
        charge(&mut prepared);
        assert!(matches!(
            finish(prepared),
            Err(FormulaFailure::Expansion(ExpansionFailure::Limit {
                resource: ExpansionResource::ScalarBytes, limit, observed, ..
            })) if limit == baseline.scalar_bytes as u128
                && observed == baseline.scalar_bytes as u128 + 1
        ));
    }
}

#[test]
fn prepared_einstein_retains_a_terminal_flat_definition() {
    let prepared = prepared(include_str!(
        "../../../../../corpus/standalone/einstein-riddle/variant-01.lp"
    ));
    assert_eq!(
        prepared.analysis_basis(),
        crate::AnalysisBasis::NormalizedProgram
    );
    let analysis = zetesis_domain::terminal::analyze(
        prepared.analyzed_program(),
        crate::DomainLimits::default(),
    );
    assert_eq!(
        analysis.status(),
        zetesis_domain::terminal::Status::Complete
    );
    assert!(analysis.belongs_to(prepared.analyzed_program()));
    assert_eq!(analysis.definitions().len(), 1);
    let themelios_program::program::Statement::Rule(source_rule) = analysis.definitions()[0].get()
    else {
        panic!("a terminal definition is a rule");
    };
    let themelios_program::program::Head::Literal(literal) = source_rule.head().get() else {
        panic!("a terminal definition has one ordinary head");
    };
    let themelios_program::program::LiteralInner::Atom(atom) = &literal.inner else {
        panic!("a terminal head is an atom");
    };
    assert_eq!(atom.get().name.as_str(), "solution");
    assert_eq!(source_rule.body().get().elements().count(), 5);
    // This establishes the prepared fixture's profile, not the future complete
    // source-to-IR correspondence or answer-reconstruction equivalence.
    let preparation = &prepared.preparation;
    let mut counters = Counters::default();
    let components = preparation
        .catalog
        .component_view(&preparation.limits, &mut counters, preparation.location)
        .unwrap()
        .unwrap();
    let rules: Vec<_> = preparation
        .program
        .rules_without_facts()
        .iter()
        .filter(|rule| {
            let crate::formula_ir::HeadIr::Normal(Some(head)) = rule.head else {
                return false;
            };
            head.get(
                components,
                &preparation.limits,
                &mut counters,
                rule.location,
            )
            .unwrap()
            .predicate()
            .name()
                == "solution"
        })
        .collect();
    assert_eq!(rules.len(), 1);
    let rule = rules[0];
    assert_eq!(rule.variables, 6);
    assert_eq!(rule.body_variables, rule.variables);
    assert!(rule.bindings.is_none());
    assert_eq!(rule.body.len(), 5);
    assert!(rule.body.iter().all(|literal| matches!(
        literal,
        crate::formula_ir::LiteralIr::Atom(themelios_program::program::DefaultNegation::None, _)
    )));
}

#[test]
fn exact_source_admission_keeps_accepted_work_and_cancellation() {
    let (mut prepared, _key) = prepared_with_identity();
    let accepted = prepared.preparation.accounting.work;
    prepared.preparation.limits.max_work = accepted;
    let error = prepared.try_source().unwrap_err();
    assert!(matches!(error, FormulaFailure::Limit {
        resource: FormulaResource::Work, observed, limit, ..
    } if observed == u128::from(accepted) + 1 && limit == u128::from(accepted)));

    let (mut prepared, _key) = prepared_with_identity();
    let cancellation = zetesis_algebra::Cancellation::default();
    prepared
        .preparation
        .budget
        .set_cancellation(Some(cancellation.clone()));
    cancellation.cancel();
    assert_eq!(
        prepared.try_source().unwrap_err().interruption(),
        Some(zetesis_algebra::Stop::Cancelled)
    );
}

#[test]
fn a_work_ceiling_is_a_resource_limit_and_a_cancellation_is_not() {
    let (mut prepared, _key) = prepared_with_identity();
    prepared.preparation.limits.max_work = prepared.preparation.accounting.work;
    assert!(prepared.try_source().unwrap_err().is_resource_limit());

    let (mut prepared, _key) = prepared_with_identity();
    let cancellation = zetesis_algebra::Cancellation::default();
    prepared
        .preparation
        .budget
        .set_cancellation(Some(cancellation.clone()));
    cancellation.cancel();
    assert!(!prepared.try_source().unwrap_err().is_resource_limit());
}

#[test]
fn declined_source_class_retains_its_charges_for_the_original_ground_door() {
    let mut prepared = prepared("{a}.");
    let accepted = prepared.preparation.accounting.work;
    let source = std::ptr::from_ref(prepared.original_program());
    let crate::SourceAdmission::NotApplicable(declined) = prepared.try_source().unwrap() else {
        panic!()
    };
    prepared = declined;
    assert_eq!(std::ptr::from_ref(prepared.original_program()), source);
    assert!(prepared.preparation.accounting.work > accepted);
    prepared.preparation.limits.max_work = prepared.preparation.accounting.work;
    assert!(matches!(
        prepared.ground().unwrap_err(),
        FormulaFailure::Limit {
            resource: FormulaResource::Work,
            ..
        }
    ));
}

#[test]
fn exact_source_receipt_bounds_its_complete_preparation() {
    let make = || prepared(SOURCE);
    let crate::SourceAdmission::Admitted(owner) = make().try_source().unwrap() else {
        panic!()
    };
    let total = owner.statistics().work;
    assert!(total > make().preparation.accounting.work);
    let mut exact = make();
    exact.preparation.limits.max_work = total;
    let crate::SourceAdmission::Admitted(repeated) = exact.try_source().unwrap() else {
        panic!()
    };
    assert_eq!(repeated.statistics().work, total);
    let mut short = make();
    short.preparation.limits.max_work = total - 1;
    assert!(
        matches!(short.try_source().unwrap_err(), FormulaFailure::Limit {
        resource: FormulaResource::Work, limit, ..
    } if limit == u128::from(total - 1))
    );
}

#[test]
fn exact_source_selection_and_plan_keep_named_storage_limits() {
    for resource in [FormulaResource::Atoms, FormulaResource::SupportBytes] {
        let mut prepared = prepared("a.");
        match resource {
            FormulaResource::Atoms => prepared.preparation.limits.theory.max_atoms = 0,
            FormulaResource::SupportBytes => prepared.preparation.limits.max_support_bytes = 0,
            _ => unreachable!(),
        }
        assert!(
            matches!(prepared.try_source().unwrap_err(), FormulaFailure::Limit {
            resource: actual, ..
        } if actual == resource)
        );
    }
}

#[test]
fn acyclic_order_cannot_cross_an_independently_prepared_source_owner() {
    let make = || prepared(SOURCE);
    let mut first = make();
    let order = crate::formula_source::classify(&mut first.preparation)
        .unwrap()
        .unwrap();
    let second = make();
    assert!(matches!(
        crate::formula_source::evaluate(second.preparation, order, None),
        Err(FormulaFailure::SupportRelation {
            error: zetesis_core::relation::Failure::Owner,
            ..
        })
    ));
}

#[test]
fn stopped_key_analysis_charges_exact_preparation_work() {
    let source = "letter(a;b;c). digit(0..9). carry_value(0;1). idx(1). \
        1 { assign(L,D) : digit(D) } 1 :- letter(L). \
        1 { carry(I,V) : carry_value(V) } 1 :- idx(I). \
        :- assign(a,X), assign(b,Y), X != Y + 1.";
    let under = |max_key_work| {
        prepare_formula(
            source.into(),
            AdmissionOptions::default(),
            ExpansionLimits::default(),
            FormulaLimits {
                max_key_work,
                ..Default::default()
            },
        )
        .unwrap()
    };
    let (unstarted, stopped) = (under(0), under(3));
    for (prepared, limit) in [(&unstarted, 0), (&stopped, 3)] {
        assert_eq!(prepared.preparation.program.keyed_constraints, 0);
        assert!(matches!(prepared.preparation.program.key_analysis,
            crate::KeyAnalysis::Stopped(stop) if stop.limit == limit));
    }
    assert_eq!(
        stopped.preparation.budget.usage().term_work,
        unstarted.preparation.budget.usage().term_work + 3,
    );
    assert_eq!(stopped.analyzed_program(), unstarted.analyzed_program());
}
