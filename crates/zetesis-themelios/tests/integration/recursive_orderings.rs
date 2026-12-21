//! An ordering comparison in a self-recursive rule compares complete values in
//! ASP term order, also where support completion joins the rule's body a
//! relation at a time.
use std::cell::Cell;

use crate::support::finite_bindings as reference;
use reference::{Models, expected, native};
use zetesis_reference_support::{canonical, formula, prepare};
use zetesis_themelios::{
    GroundingObserver, GroundingOutcome, GroundingPhase, GroundingWork, ProgramSite,
    SourceAdmission,
};

/// Each source with its complete models, as clingo 5.8.3 gives them. Storage
/// order and term order disagree on every pair the recursive rule compares. In
/// term order a constant precedes a string, the empty tuple a constant, a tuple
/// a function, a negative constant a function, a function with fewer arguments
/// one with more and a positive function a negative one; arguments compare in
/// the same order. `found` reads the atom that term order excludes.
fn cases() -> [(&'static str, Models); 3] {
    [
        (
            "edge(a,b).edge(b,\"s\").\
             reach(X,Y):-edge(X,Y).reach(X,Z):-reach(X,Y),edge(Y,Z),X<Z.",
            expected(&[&[
                "edge(a,b)",
                "edge(b,\"s\")",
                "reach(a,\"s\")",
                "reach(a,b)",
                "reach(b,\"s\")",
            ]]),
        ),
        (
            "edge(\"s\",b).edge(b,a).\
             reach(X,Y):-edge(X,Y).reach(X,Z):-reach(X,Y),edge(Y,Z),X<Z.\
             found:-reach(\"s\",a).",
            expected(&[&["edge(\"s\",b)", "edge(b,a)", "reach(\"s\",b)", "reach(b,a)"]]),
        ),
        (
            // The count waits for every `pair` row, so support completion
            // schedules its producers by component and the recursive rule
            // joins over the complete relation.
            "pair((1,2),f(1,2)).pair(f(1,2),g(1)).pair(g(1),-f(1)).\
             pair(f(b),f(\"a\")).pair((),a).pair(-z,f(1)).\
             n(N):-N=#count{X:pair(X,_)}.\
             r(X,Y):-pair(X,Y).r(Y,X):-r(X,Y),pair(X,Y),X<Y.\
             found:-r(g(1),f(1,2)).",
            expected(&[&[
                "n(6)",
                "pair(-z,f(1))",
                "pair((),a)",
                "pair((1,2),f(1,2))",
                "pair(f(1,2),g(1))",
                "pair(f(b),f(\"a\"))",
                "pair(g(1),-f(1))",
                "r(-f(1),g(1))",
                "r(-z,f(1))",
                "r((),a)",
                "r((1,2),f(1,2))",
                "r(a,())",
                "r(f(\"a\"),f(b))",
                "r(f(1,2),(1,2))",
                "r(f(1,2),g(1))",
                "r(f(1),-z)",
                "r(f(b),f(\"a\"))",
                "r(g(1),-f(1))",
            ]]),
        ),
    ]
}

/// The comparison rows on which completed support completion fell back from an
/// integer comparison to the general evaluator.
#[derive(Default)]
struct SupportFallbacks(Cell<Option<u64>>);

impl GroundingObserver for SupportFallbacks {
    fn enter(&self) {}
    fn exit(&self) {}
    fn details_enabled(&self) -> bool {
        true
    }
    fn phase_exit(
        &self,
        phase: GroundingPhase,
        _: Option<ProgramSite>,
        outcome: GroundingOutcome,
        work: GroundingWork,
    ) {
        if phase == GroundingPhase::SupportCompletion && outcome == GroundingOutcome::Completed {
            let fallbacks = work
                .integer_comparison_declines
                .expect("detailed observation");
            self.0.set(Some(self.0.get().unwrap_or(0) + fallbacks));
        }
    }
}

/// The unique answer set exact source evaluation selects, or none.
fn source_models(source: &str, observer: Option<&dyn GroundingObserver>) -> Models {
    let prepared = prepare(source).unwrap_or_else(|error| panic!("{source}: {error}"));
    let admitted = prepared
        .try_source_with_observer(observer)
        .unwrap_or_else(|error| panic!("{source}: {error}"));
    let SourceAdmission::Admitted(admitted) = admitted else {
        panic!("{source}: a positive stratified source enters exact source evaluation");
    };
    let atoms = admitted.atom_catalog().atoms();
    admitted
        .selected_positions()
        .into_iter()
        .map(|positions| {
            positions
                .iter()
                .map(|&position| canonical(atoms.at(position).expect("catalog position")))
                .collect()
        })
        .collect()
}

#[test]
fn source_evaluation_orders_recursive_comparisons_by_term_order() {
    for (source, models) in cases() {
        assert_eq!(source_models(source, None), models, "{source}");
    }
}

#[test]
fn formula_grounding_orders_recursive_comparisons_by_term_order() {
    for (source, models) in cases() {
        assert_eq!(native(&formula(source)), models, "{source}");
    }
}

#[test]
fn support_completion_joins_recursive_orderings_by_columns() {
    // The row-at-a-time Join cursor decides a comparison of nonnumeric values
    // with the general evaluator once its integer form declines; the columnar
    // join compares the joined columns.
    for (source, _) in cases() {
        let observer = SupportFallbacks::default();
        source_models(source, Some(&observer));
        assert_eq!(observer.0.get(), Some(0), "{source}");
    }
}

#[test]
#[ignore = "requires clingo: recursive orderings match clingo full models"]
fn recursive_orderings_match_clingo() {
    reference::original_sources_match_clingo_full_models(
        cases().iter().map(|(source, _)| *source),
        formula,
    );
}
