//! A complete family with its displays: sorted multisets of shown values,
//! counted per answer set, and never a family the search did not cover.

use std::num::NonZeroUsize;

use zetesis_algebra::Cancellation;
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
    let owner = formula(source);
    ShownFamily::collect(
        PreparedInput::formula(&owner),
        owner.metadata(),
        selection,
        config(),
        limits,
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
fn the_atom_budget_bounds_the_retained_interpretations() {
    let short = ShownLimits {
        atoms: 1,
        ..ShownLimits::default()
    };
    assert!(matches!(
        collect("a. b. #show.", AnswerSelection::All, short),
        Err(ShownError::Atoms)
    ));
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
        &cancellation,
    );
    assert!(matches!(result, Err(ShownError::Incomplete(_))));
}
