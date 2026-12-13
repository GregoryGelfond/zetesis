//! A complete family with its displays: sorted multisets of shown values,
//! counted per answer set, and never a family the search did not cover.

use std::num::NonZeroUsize;

use zetesis_algebra::Cancellation;
use zetesis_core::retention::{ModelRetention, RetentionError};
use zetesis_reference_support::formula;
use zetesis_solve::shown_family::{ShownError, ShownFamily, ShownLimits};
use zetesis_solve::{AnswerSelection, Backend, PreparedInput, SolveConfig};

fn config() -> SolveConfig {
    SolveConfig {
        backend: Backend::Cpu,
        models: 0,
        workers: NonZeroUsize::MIN,
        ..Default::default()
    }
}

fn collect(
    source: &str,
    selection: AnswerSelection,
    limits: ShownLimits,
) -> Result<ShownFamily, ShownError> {
    collect_into(source, selection, limits, &mut ModelRetention::default())
}

/// Collect `source`'s family, charging what it retains to `retention`.
fn collect_into(
    source: &str,
    selection: AnswerSelection,
    limits: ShownLimits,
    retention: &mut ModelRetention,
) -> Result<ShownFamily, ShownError> {
    let owner = formula(source);
    ShownFamily::collect(
        PreparedInput::formula(&owner),
        owner.metadata(),
        selection,
        config(),
        limits,
        retention,
        &Cancellation::default(),
    )
}

/// Each display as its values' text, with its count of answer sets.
fn displays(family: &ShownFamily) -> Vec<(Vec<String>, u64)> {
    family
        .displays()
        .iter()
        .map(|(display, count)| (display.iter().map(ToString::to_string).collect(), *count))
        .collect()
}

fn text(display: &[&str]) -> Vec<String> {
    display.iter().map(|value| (*value).to_owned()).collect()
}

#[test]
fn every_answer_set_is_collected_with_its_full_interpretation() {
    let family = collect(
        "{a; b}. c :- a.",
        AnswerSelection::All,
        ShownLimits::default(),
    )
    .unwrap();
    assert_eq!(family.answer_sets().len(), 4);
    assert_eq!(family.selection(), AnswerSelection::All);
}

#[test]
fn answer_sets_with_equal_displays_are_counted_together() {
    // Two answer sets show nothing: {} and {h}.
    let family = collect(
        "{a; h}. #show a/0.",
        AnswerSelection::All,
        ShownLimits::default(),
    )
    .unwrap();
    assert_eq!(displays(&family), [(text(&[]), 2), (text(&["a"]), 2)]);
}

#[test]
fn a_value_shown_twice_is_kept_twice() {
    let family = collect(
        "a. #show a/0. #show a.",
        AnswerSelection::All,
        ShownLimits::default(),
    )
    .unwrap();
    assert_eq!(displays(&family), [(text(&["a", "a"]), 1)]);
}

#[test]
fn a_classically_negated_atom_is_shown_negative() {
    let family = collect(
        "-q. #show -q/0.",
        AnswerSelection::All,
        ShownLimits::default(),
    )
    .unwrap();
    assert_eq!(displays(&family), [(text(&["-q"]), 1)]);
}

#[test]
fn an_inconsistent_program_has_the_empty_family() {
    let family = collect("a. :- a.", AnswerSelection::All, ShownLimits::default()).unwrap();
    assert!(family.answer_sets().is_empty());
    assert!(family.displays().is_empty());
}

#[test]
fn the_optimal_family_holds_every_tie_and_no_other() {
    let family = collect(
        "1 {a; b; c} 1. #minimize { 1 : a; 1 : b; 2 : c }.",
        AnswerSelection::Optimal,
        ShownLimits::default(),
    )
    .unwrap();
    assert_eq!(family.selection(), AnswerSelection::Optimal);
    assert_eq!(displays(&family), [(text(&["a"]), 1), (text(&["b"]), 1)]);
    assert_eq!(family.cost(), Some(&[1][..]));
}

#[test]
fn optimal_selection_without_an_objective_is_every_answer_set() {
    let family = collect("{a}.", AnswerSelection::Optimal, ShownLimits::default()).unwrap();
    assert_eq!(family.selection(), AnswerSelection::All);
    assert_eq!(family.answer_sets().len(), 2);
    assert_eq!(family.cost(), None);
}

#[test]
fn the_all_family_of_an_optimizing_program_has_no_cost() {
    let family = collect(
        "{a}. #minimize { 1 : a }.",
        AnswerSelection::All,
        ShownLimits::default(),
    )
    .unwrap();
    assert_eq!(family.answer_sets().len(), 2);
    assert_eq!(family.cost(), None);
}

#[test]
fn the_display_budget_is_inclusive() {
    // Displays "a\n" and "\n": three bytes in all.
    let exact = ShownLimits {
        display_bytes: 3,
        ..ShownLimits::default()
    };
    assert!(collect("{a}.", AnswerSelection::All, exact).is_ok());
    let short = ShownLimits {
        display_bytes: 2,
        ..ShownLimits::default()
    };
    assert!(matches!(
        collect("{a}.", AnswerSelection::All, short),
        Err(ShownError::DisplayBytes)
    ));
}

#[test]
fn a_display_is_charged_its_spaces_and_its_newline() {
    // "a b\n" is four bytes.
    let short = ShownLimits {
        display_bytes: 3,
        ..ShownLimits::default()
    };
    assert!(matches!(
        collect("a. b.", AnswerSelection::All, short),
        Err(ShownError::DisplayBytes)
    ));
}

#[test]
fn the_byte_budget_bounds_the_retained_interpretations() {
    let short = ShownLimits {
        retained_bytes: 1,
        ..ShownLimits::default()
    };
    assert!(matches!(
        collect("a. b. #show.", AnswerSelection::All, short),
        Err(ShownError::Retained(RetentionError::Bytes { .. }))
    ));
}

#[test]
fn a_shared_ledger_charges_each_family_s_catalog() {
    // Two families of distinct programs hold distinct catalogs; one ledger
    // charges both, each with its whole catalog, hidden atoms included.
    let mut alone = [ModelRetention::default(), ModelRetention::default()];
    let mut shared = ModelRetention::default();
    let sources = ["a. h1. h2. #show a/0.", "{b}. h3. #show b/0."];
    let mut families = Vec::new();
    for (source, ledger) in sources.iter().zip(&mut alone) {
        collect_into(source, AnswerSelection::All, ShownLimits::default(), ledger).unwrap();
        families.push(
            collect_into(
                source,
                AnswerSelection::All,
                ShownLimits::default(),
                &mut shared,
            )
            .unwrap(),
        );
    }
    assert_eq!(shared.payload().catalogs, 2);
    assert_eq!(
        shared.payload().bytes,
        alone[0].payload().bytes + alone[1].payload().bytes
    );
}

#[test]
fn a_model_limit_leaves_the_family_incomplete() {
    let owner = formula("{a; b}.");
    let limited = SolveConfig {
        models: 1,
        ..config()
    };
    let result = ShownFamily::collect(
        PreparedInput::formula(&owner),
        owner.metadata(),
        AnswerSelection::All,
        limited,
        ShownLimits::default(),
        &mut ModelRetention::default(),
        &Cancellation::default(),
    );
    assert!(matches!(result, Err(ShownError::Incomplete(_))));
}

#[test]
fn cancellation_leaves_the_family_incomplete() {
    let owner = formula("{a; b}.");
    let cancellation = Cancellation::default();
    cancellation.cancel();
    let result = ShownFamily::collect(
        PreparedInput::formula(&owner),
        owner.metadata(),
        AnswerSelection::All,
        config(),
        ShownLimits::default(),
        &mut ModelRetention::default(),
        &cancellation,
    );
    assert!(matches!(result, Err(ShownError::Incomplete(_))));
}

/// Each shown set as its values' text.
fn shown_sets(family: &ShownFamily) -> Vec<Vec<String>> {
    family
        .shown_sets()
        .iter()
        .map(|set| set.iter().map(ToString::to_string).collect())
        .collect()
}

#[test]
fn a_shown_set_keeps_only_classical_literals() {
    // Four answer sets with four displays; the shown number is no literal,
    // so two shown sets remain, as elenctic counts them.
    let family = collect(
        "{a;b}. #show a/0. #show 1 : b.",
        AnswerSelection::All,
        ShownLimits::default(),
    )
    .unwrap();
    assert_eq!(family.displays().len(), 4);
    assert_eq!(shown_sets(&family), vec![text(&[]), text(&["a"])]);
}

#[test]
fn consequences_are_the_intersection_and_union_of_shown_sets() {
    let family = collect("a. {b}.", AnswerSelection::All, ShownLimits::default()).unwrap();
    let names = |set: Option<std::collections::BTreeSet<zetesis_core::Value>>| {
        set.map(|set| set.iter().map(ToString::to_string).collect::<Vec<_>>())
    };
    assert_eq!(names(family.cautious()), Some(text(&["a"])));
    assert_eq!(names(family.brave()), Some(text(&["a", "b"])));
}

#[test]
fn a_family_without_answer_sets_has_no_consequences() {
    let family = collect("a. :- a.", AnswerSelection::All, ShownLimits::default()).unwrap();
    assert_eq!(family.cautious(), None);
    assert_eq!(family.brave(), None);
}

#[test]
fn a_witness_is_shown_exactly_or_not_at_all() {
    let family = collect("a. {b}.", AnswerSelection::All, ShownLimits::default()).unwrap();
    let set = |names: &[&str]| {
        names
            .iter()
            .map(|name| zetesis_core::Value::Symbol((*name).into()))
            .collect()
    };
    assert!(family.shows(&set(&["a"])));
    assert!(family.shows(&set(&["a", "b"])));
    assert!(!family.shows(&set(&["b"])));
}

#[test]
fn a_byte_budget_of_exactly_the_payload_admits_the_family() {
    // The payload is measured with the ledger itself, apart from `collect`:
    // each answer set's interpretation, with no other payload.
    let source = "{a}. h. #show a/0.";
    let family = collect(source, AnswerSelection::All, ShownLimits::default()).unwrap();
    let mut measured = ModelRetention::default();
    for model in family.answer_sets() {
        measured.admit(model, 0, usize::MAX).unwrap().commit();
    }
    let exact = ShownLimits {
        retained_bytes: measured.payload().bytes,
        ..ShownLimits::default()
    };
    assert!(collect(source, AnswerSelection::All, exact).is_ok());
}

#[test]
fn each_collection_error_names_its_cause() {
    let message = |source: &str, limits: ShownLimits| {
        collect(source, AnswerSelection::All, limits)
            .unwrap_err()
            .to_string()
    };
    let display = ShownLimits {
        display_bytes: 0,
        ..ShownLimits::default()
    };
    assert_eq!(message("a.", display), "display byte budget exceeded");
    let retained = ShownLimits {
        retained_bytes: 0,
        ..ShownLimits::default()
    };
    assert!(message("a.", retained).starts_with("retained interpretations: "));
    let value = ShownLimits {
        values: zetesis_core::ValueLimits {
            max_nodes: 1,
            ..zetesis_core::ValueLimits::default()
        },
        ..ShownLimits::default()
    };
    assert!(message("p(f(1)).", value).starts_with("shown value not built: "));
    let view = ShownLimits {
        observations: zetesis_themelios::observation::Limits {
            max_output_bytes: 1,
            ..zetesis_themelios::observation::Limits::default()
        },
        ..ShownLimits::default()
    };
    assert!(message("p(1). #show q(X) : p(X).", view).starts_with("display not evaluated: "));
    let owner = formula("{a; b}.");
    let limited = SolveConfig {
        models: 1,
        ..config()
    };
    let incomplete = ShownFamily::collect(
        PreparedInput::formula(&owner),
        owner.metadata(),
        AnswerSelection::All,
        limited,
        ShownLimits::default(),
        &mut ModelRetention::default(),
        &Cancellation::default(),
    );
    assert!(
        incomplete
            .unwrap_err()
            .to_string()
            .starts_with("search not complete")
    );
}
