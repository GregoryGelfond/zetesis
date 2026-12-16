//! The reading path's page against the proof library it orders.

use std::collections::BTreeSet;
use zetesis_maintenance::proofs::{
    self, Limits,
    reading::{self, Chapter, Fault},
};

use crate::support::repository;

/// A page of two chapters over three modules that cites one theorem.
const PAGE: &str = "\
# Reading order

See [the index](../theorems.json) and [Core](../Zetesis/Core.lean) first.

## Chapters

### 1. Sets

[Core](../Zetesis/Core.lean) defines sets.

### 2. The definition

- [Ferraris](../Zetesis/Ferraris.lean), [Choices](../Zetesis/Examples/Choices.lean)

## Forms

`Zetesis.Ferraris.stable_iff_minimal_reduct` restates `Ferraris.Stable`.

```lean
#check Zetesis.Ferraris.not_cited
[Hidden](../Zetesis/Hidden.lean)
```
";

fn names(names: &[&str]) -> BTreeSet<String> {
    names.iter().copied().map(str::to_owned).collect()
}
/// The faults of `page` over the three modules and the one theorem of [`PAGE`].
fn faults(page: &str) -> Vec<Fault> {
    reading::path(page).unwrap().faults(
        &names(&[
            "Zetesis/Core.lean",
            "Zetesis/Examples/Choices.lean",
            "Zetesis/Ferraris.lean",
        ]),
        &names(&["Zetesis.Ferraris.stable_iff_minimal_reduct"]),
    )
}

/// [`PAGE`] with `link` where chapter 1 links `Core`.
fn page_with_core_linked_as(link: &str) -> String {
    PAGE.replace(
        "[Core](../Zetesis/Core.lean) defines",
        &format!("{link} defines"),
    )
}
/// The faults of [`PAGE`] when `link` stands where chapter 1 links `Core`.
fn faults_with_core_linked_as(link: &str) -> Vec<Fault> {
    faults(&page_with_core_linked_as(link))
}
/// The refusal of [`PAGE`] when `link` stands where chapter 1 links `Core`.
fn refusal_with_core_linked_as(link: &str) -> String {
    reading::path(&page_with_core_linked_as(link))
        .unwrap_err()
        .to_string()
}
/// Require that `link`, where chapter 1 links `Core`, places no module: the
/// one fault is that `Core` is in no chapter.
#[track_caller]
fn assert_places_no_module(link: &str) {
    assert_eq!(
        faults_with_core_linked_as(link),
        [unplaced("Zetesis/Core.lean")]
    );
}
fn unplaced(module: &str) -> Fault {
    Fault::Unplaced(module.into())
}

#[test]
fn a_chapter_holds_the_modules_linked_under_its_heading() {
    assert_eq!(
        reading::path(PAGE).unwrap().chapters,
        [
            Chapter {
                title: "1. Sets".into(),
                modules: vec!["Zetesis/Core.lean".into()],
            },
            Chapter {
                title: "2. The definition".into(),
                modules: vec![
                    "Zetesis/Ferraris.lean".into(),
                    "Zetesis/Examples/Choices.lean".into(),
                ],
            },
        ]
    );
}
#[test]
fn a_qualified_name_in_code_is_a_cited_theorem() {
    assert_eq!(
        reading::path(PAGE).unwrap().theorems,
        names(&["Zetesis.Ferraris.stable_iff_minimal_reduct"])
    );
}
#[test]
fn a_module_in_no_chapter_is_a_fault() {
    let page = PAGE.replace(", [Choices](../Zetesis/Examples/Choices.lean)", "");
    assert_eq!(faults(&page), [unplaced("Zetesis/Examples/Choices.lean")]);
}
#[test]
fn a_heading_without_a_number_opens_no_chapter() {
    let page = PAGE.replace("### 2. The definition", "### Not placed");
    assert_eq!(
        faults(&page),
        [
            unplaced("Zetesis/Examples/Choices.lean"),
            unplaced("Zetesis/Ferraris.lean"),
        ]
    );
}
#[test]
fn a_link_without_its_opening_bracket_places_no_module() {
    assert_places_no_module("Core](../Zetesis/Core.lean)");
}
#[test]
fn a_link_without_a_text_places_no_module() {
    assert_places_no_module("[](../Zetesis/Core.lean)");
}
#[test]
fn a_link_inside_inline_code_places_no_module() {
    assert_places_no_module("`[Core](../Zetesis/Core.lean)`");
}
#[test]
fn a_link_after_inline_code_places_its_module() {
    assert_eq!(
        faults_with_core_linked_as("`Core` is [Core](../Zetesis/Core.lean), which"),
        []
    );
}
#[test]
fn a_link_inside_double_backtick_code_places_no_module() {
    assert_places_no_module("``[Core](../Zetesis/Core.lean)``");
}
#[test]
fn a_backtick_run_of_another_length_does_not_close_a_span() {
    // The shorter run is code; the span closes at the run of its length.
    for span in ["``a ` b``", "```a `` b```"] {
        assert_eq!(
            faults_with_core_linked_as(&format!("{span} is [Core](../Zetesis/Core.lean), which")),
            [],
            "{span}"
        );
    }
}
#[test]
fn a_backtick_run_left_open_in_a_chapter_is_refused() {
    // The pair may close on a later line of the paragraph, around the link.
    assert_eq!(
        refusal_with_core_linked_as("``[Core](../Zetesis/Core.lean)`"),
        "line 9: inline code that the line alone does not delimit"
    );
}
#[test]
fn a_backslash_before_a_backtick_in_a_chapter_is_refused() {
    // Escaped, the first backtick leaves a single one, which the single
    // backtick after the link closes: the link is code.
    assert_eq!(
        refusal_with_core_linked_as(r"\`` x `` [Core](../Zetesis/Core.lean) ` `"),
        "line 9: inline code that the line alone does not delimit"
    );
}
#[test]
fn a_module_in_two_chapters_is_a_fault() {
    let page = PAGE.replace("- [Ferraris]", "- [Core](../Zetesis/Core.lean), [Ferraris]");
    assert_eq!(faults(&page), [Fault::Repeated("Zetesis/Core.lean".into())]);
}
#[test]
fn a_placed_module_the_library_lacks_is_a_fault() {
    let page = PAGE.replace("- [Ferraris]", "- [Gone](../Zetesis/Gone.lean), [Ferraris]");
    assert_eq!(faults(&page), [Fault::NoModule("Zetesis/Gone.lean".into())]);
}
#[test]
fn a_cited_theorem_the_index_lacks_is_a_fault() {
    let page = PAGE.replace("stable_iff_minimal_reduct", "stable_iff_least");
    assert_eq!(
        faults(&page),
        [Fault::NoTheorem("Zetesis.Ferraris.stable_iff_least".into())]
    );
}
#[test]
fn the_guide_orders_every_module_and_cites_only_theorems() {
    let proofs_dir = repository().join("proofs");
    let page = std::fs::read_to_string(proofs_dir.join(reading::PAGE)).unwrap();
    let inventory = proofs::inventory(&proofs_dir, Limits::default()).unwrap();
    let path = reading::path(&page).unwrap();
    // A page read as empty would cite nothing and so cite no unknown theorem.
    assert!(path.theorems.len() >= 10);
    assert_eq!(
        path.faults(
            inventory.modules(),
            &inventory
                .declarations()
                .iter()
                .map(|declaration| declaration.name().to_owned())
                .collect(),
        ),
        []
    );
}
