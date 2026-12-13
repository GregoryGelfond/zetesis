//! Contracts read from a program's leading comments.

use super::*;

fn read(text: &str) -> Result<Contract, Error> {
    contract("p.lp", text)
}

fn refused(text: &str) -> bool {
    matches!(read(text), Err(Error::Contract(_)))
}

#[test]
fn the_header_states_the_contract() {
    let contract =
        read("% Title.\n% @expect sat\n% @count 2\n%\n% Prose.\n\np :- not q.\n").unwrap();
    assert_eq!(contract.satisfiability(), Satisfiability::Sat);
    assert_eq!(contract.family(), Family::All);
    assert_eq!(contract.shown_set_count(), Some(2));
}

#[test]
fn a_count_annotation_sets_no_model_count() {
    // elenctic's `@count` counts distinct shown sets, not answer sets.
    let contract = read("% @expect sat\n% @count 1\n{ hidden }.\nshown.\n").unwrap();
    assert_eq!(contract.model_count(), None);
}

#[test]
fn an_answer_set_tag_is_a_witness_of_the_ordinary_family() {
    let contract = read("% @expect sat\n% @answer-set { q, p }\np. q.\n").unwrap();
    assert_eq!(contract.family(), Family::All);
    assert_eq!(contract.witnesses(), [vec!["p".to_owned(), "q".to_owned()]]);
}

#[test]
fn an_optimal_contract_carries_its_cost() {
    let contract = read("% @expect sat\n% @cost { 5 }\n% @optimal { p }\np.\n").unwrap();
    assert_eq!(contract.family(), Family::Optimal);
    assert_eq!(contract.cost(), Some(&[5][..]));
}

#[test]
fn the_retired_model_tag_is_refused() {
    assert!(refused("% @expect sat\n% @model { p }\np.\n"));
}

#[test]
fn an_annotation_after_the_header_is_refused() {
    assert!(refused("% @expect sat\np.\n% @count 1\n"));
}

#[test]
fn a_block_comment_in_the_header_is_refused() {
    assert!(refused("%* note *%\n% @expect sat\np.\n"));
}

#[test]
fn a_refusal_names_the_file() {
    let error = read("% @expect maybe\n").unwrap_err();
    assert!(error.to_string().contains("p.lp"));
}

#[test]
fn an_included_file_may_hold_no_annotation() {
    assert!(none("d.lp", "% Domain.\np :- q.\n").is_ok());
    assert!(matches!(
        none("d.lp", "% @expect sat\n"),
        Err(Error::Contract(_))
    ));
}

#[test]
fn conflicting_family_annotations_are_refused() {
    assert!(translate(&["% @expect sat", "% @count 1", "% @cost { 2 }"]).is_err());
}

#[test]
fn unknown_annotation_tags_are_refused() {
    assert!(translate(&["% @expect sat", "% @mystery { p }"]).is_err());
}

#[test]
fn invalid_contracts_remain_explicit_refusals() {
    for text in [
        "not a comment",
        "% @expect",
        "% @expect unknown",
        "% @count many",
        "% @cost { many }",
        "% @cost 2",
        "% @answer-set { p( }",
        "% @cautious all {p}",
    ] {
        let error = translate(&["% @expect sat", text]).unwrap_err();
        assert!(matches!(&error, Error::Contract(_)));
        assert!(std::error::Error::source(&error).is_none());
    }
}

#[test]
fn absent_expectation_is_not_inferred() {
    assert!(translate(&["% @note no status"]).is_err());
}

#[test]
fn conflicting_satisfiability_annotations_are_refused() {
    assert!(translate(&["% @expect sat", "% @expect unsat"]).is_err());
}

#[test]
fn conflicting_count_annotations_are_refused() {
    assert!(translate(&["% @expect sat", "% @count 1", "% @count 2"]).is_err());
}

#[test]
fn conflicting_cost_annotations_are_refused() {
    assert!(translate(&["% @expect sat", "% @cost { 1 }", "% @cost { 2 }"]).is_err());
}

#[test]
fn witnesses_cannot_mix_selected_families() {
    assert!(translate(&["% @expect sat", "% @answer-set { p }", "% @optimal { p }"]).is_err());
}

#[test]
fn required_symbols_cannot_reclassify_ordinary_models() {
    assert!(
        translate(&[
            "% @expect sat",
            "% @answer-set { p }",
            "% @cautious optimal { p }"
        ])
        .is_err()
    );
}

#[test]
fn an_unscoped_cautious_claim_requires_its_symbols_of_every_answer() {
    let contract = translate(&["% @expect sat", "% @count 1", "% @cautious { q, p }"]).unwrap();
    assert_eq!(contract.family(), Family::All);
    assert_eq!(contract.required_symbols(), ["p", "q"]);
}

#[test]
fn an_unscoped_cautious_claim_cannot_join_an_optimal_one() {
    assert!(translate(&["% @expect sat", "% @cost { 1 }", "% @cautious { p }"]).is_err());
}

#[test]
fn satisfiable_annotations_cannot_require_no_models() {
    assert!(translate(&["% @expect sat", "% @count 0"]).is_err());
}

#[test]
fn an_included_file_with_an_unspaced_tag_is_refused() {
    // elenctic reads `%@count 2` as a tag, so an included file may not hold it.
    assert!(super::none("part.lp", "p.\n%@count 2\n").is_err());
}
