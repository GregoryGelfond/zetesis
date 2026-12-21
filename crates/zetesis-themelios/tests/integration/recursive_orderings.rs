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

/// The work of the completed support completion phases.
#[derive(Default)]
struct SupportWork(Cell<Option<GroundingWork>>);

impl GroundingObserver for SupportWork {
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
            self.0
                .set(Some(self.0.get().unwrap_or_default().checked_sum(work)));
        }
    }
}

/// The unique answer set exact source evaluation selects, or none, and the
/// work of its support completion.
fn source_models(source: &str) -> (Models, GroundingWork) {
    let observer = SupportWork::default();
    let prepared = prepare(source).unwrap_or_else(|error| panic!("{source}: {error}"));
    let admitted = prepared
        .try_source_with_observer(Some(&observer))
        .unwrap_or_else(|error| panic!("{source}: {error}"));
    let SourceAdmission::Admitted(admitted) = admitted else {
        panic!("{source}: a positive stratified source enters exact source evaluation");
    };
    let atoms = admitted.atom_catalog().atoms();
    let models = admitted
        .selected_positions()
        .into_iter()
        .map(|positions| {
            positions
                .iter()
                .map(|&position| canonical(atoms.at(position).expect("catalog position")))
                .collect()
        })
        .collect();
    let work = observer.0.get().expect("completed support completion");
    (models, work)
}

#[test]
fn source_evaluation_orders_recursive_comparisons_by_term_order() {
    for (source, models) in cases() {
        assert_eq!(source_models(source).0, models, "{source}");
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
        let (_, work) = source_models(source);
        assert_eq!(work.integer_comparison_declines, Some(0), "{source}");
    }
}

#[test]
fn columnar_orderings_charge_each_comparison_step() {
    // The two sources differ only in the argument where the compared functions
    // first differ; the count serves as in the third case. To reach the last
    // argument, term order passes seven equal ones, charging at least one unit
    // of work for each, as the Join cursor does.
    let rules = "n(N):-N=#count{X:pair(X,_)}.r(X,Y):-pair(X,Y).r(Y,X):-r(X,Y),pair(X,Y),X<Y.";
    let production = |facts: &str| {
        let source = [facts, rules].concat();
        let (_, work) = source_models(&source);
        assert_eq!(work.integer_comparison_declines, Some(0), "{source}");
        work.support_production_work.expect("production work")
    };
    let first = production("pair(f(1,0,0,0,0,0,0,0),f(2,0,0,0,0,0,0,0)).");
    let last = production("pair(f(0,0,0,0,0,0,0,1),f(0,0,0,0,0,0,0,2)).");
    assert!(last >= first + 7, "{last} < {first} + 7");
}

#[test]
#[ignore = "requires clingo: recursive orderings match clingo full models"]
fn recursive_orderings_match_clingo() {
    reference::original_sources_match_clingo_full_models(
        cases().iter().map(|(source, _)| *source),
        formula,
    );
}
