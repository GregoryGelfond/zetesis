//! Each claim judged against the complete family it reads, as elenctic 1.1.0
//! judges it: counts of distinct shown sets, witnesses shown exactly,
//! consequences entailed, costs as clingo reports them, and queries over the
//! full answer sets.

use std::num::NonZeroUsize;

use zetesis_algebra::Cancellation;
use zetesis_corpus::check::{CheckError, Judgement, judge};
use zetesis_corpus::contract::{Range, Reading, read};
use zetesis_reference_support::formula;
use zetesis_solve::shown_family::{ShownFamily, ShownLimits};
use zetesis_solve::{AnswerSelection, Backend, PreparedInput, SolveConfig};

/// The family `program` has over `range`.
fn family(program: &str, range: Range) -> ShownFamily {
    let owner = formula(program);
    let selection = match range {
        Range::All => AnswerSelection::All,
        Range::Optimal => AnswerSelection::Optimal,
    };
    ShownFamily::collect(
        PreparedInput::formula(&owner),
        owner.metadata(),
        selection,
        SolveConfig {
            backend: Backend::Cpu,
            models: 0,
            workers: NonZeroUsize::MIN,
            ..Default::default()
        },
        ShownLimits::default(),
        &mut zetesis_core::retention::ModelRetention::default(),
        &Cancellation::default(),
    )
    .unwrap()
}

/// The judgement of the claim `tag` states about `program`, read after the
/// `@expect` a contract needs: `unsat` for `@count 0`, which `sat` contradicts.
fn judged(program: &str, tag: &str) -> Result<Judgement, CheckError> {
    let expect = if tag == "@count 0" { "unsat" } else { "sat" };
    let text = format!("% @expect {expect}\n% {tag}\n");
    let contract = read(&text).unwrap().unwrap();
    let reading = contract.claims()[1].reading();
    let family = family(program, reading.range());
    judge(reading, &family, &Cancellation::default())
}

fn holds(program: &str, tag: &str) -> bool {
    judged(program, tag).unwrap() == Judgement::Holds
}

#[test]
fn expect_sat_holds_of_a_consistent_program() {
    assert!(holds("{a}.", "@expect sat assuming { a }"));
}

#[test]
fn expect_unsat_fails_of_a_consistent_program() {
    assert!(!holds("{a}.", "@expect unsat assuming { a }"));
}

#[test]
fn a_count_is_of_distinct_shown_sets() {
    // The answer sets show `a` and `a a`: one shown set.
    let program = "{x}. a. #show a/0. #show a : x.";
    assert!(holds(program, "@count 1"));
    assert!(!holds(program, "@count 2"));
}

#[test]
fn a_failed_count_states_what_was_found() {
    assert_eq!(
        judged("{a}.", "@count 3").unwrap(),
        Judgement::Fails {
            expected: "3".into(),
            found: "2".into(),
        }
    );
}

#[test]
fn a_witness_must_be_shown_exactly() {
    let program = "{a}. b.";
    assert!(holds(program, "@answer-set { a, b }"));
    assert!(!holds(program, "@answer-set { a }"));
}

#[test]
fn a_cautious_claim_is_entailed_by_every_answer_set() {
    let program = "a. {b}.";
    assert!(holds(program, "@cautious { a }"));
    assert!(!holds(program, "@cautious { a, b }"));
}

#[test]
fn a_brave_claim_is_entailed_by_their_union() {
    // `b` and `c` are never shown together, yet each in some answer set.
    let program = "1 {b; c} 1.";
    assert!(holds(program, "@brave { b, c }"));
    assert!(!holds(program, "@brave { d }"));
}

#[test]
fn a_cost_is_the_optimum_at_descending_priorities() {
    let program = "1 {a; b} 1. #minimize { 1@2 : a; 2@2 : b; 3@1 : a }.";
    assert!(holds(program, "@cost { 1 3 }"));
    assert!(!holds(program, "@cost { 2 0 }"));
}

#[test]
fn a_maximized_level_is_negated() {
    assert!(holds(
        "1 {a; b} 1. #maximize { 5 : a; 2 : b }.",
        "@cost { -5 }"
    ));
}

#[test]
fn an_optimal_witness_reads_only_the_optima() {
    let program = "1 {a; b} 1. #minimize { 1 : a; 2 : b }.";
    assert!(holds(program, "@optimal { a }"));
    assert!(!holds(program, "@optimal { b }"));
    assert!(holds(program, "@answer-set { b }"));
}

#[test]
fn an_optimal_claim_without_an_objective_is_refused() {
    assert!(matches!(
        judged("{a}.", "@count optimal 2"),
        Err(CheckError::NoObjective)
    ));
}

#[test]
fn a_query_reads_hidden_atoms() {
    let program = "{a}. b. #show a/0.";
    assert!(holds(program, "@query yes { b }"));
    assert!(holds(program, "@query unknown { a }"));
    assert!(!holds(program, "@query no { b }"));
}

#[test]
fn bindings_are_those_with_the_answer_claimed() {
    let program = "p(1). {p(2)}.";
    assert!(holds(program, "@query yes { p(X) } = { 1 }"));
    assert!(holds(program, "@query unknown { p(X) } = { 2 }"));
    assert!(!holds(program, "@query yes { p(X) } = { 1, 2 }"));
}

#[test]
fn a_claim_about_an_inconsistent_family_fails() {
    // Under `@expect unsat` only `@count 0` is a claim; an assumption can
    // still leave a cautious claim nothing to read.
    assert!(!holds("a. :- a.", "@cautious { a }"));
    assert!(holds("a. :- a.", "@count 0"));
}

#[test]
fn a_clingcon_claim_is_refused() {
    let reading = Reading::Assigns {
        assignment: [(zetesis_core::Value::Symbol("x".into()), 1)].into(),
        range: Range::All,
    };
    let family = family("a.", Range::All);
    assert!(matches!(
        judge(&reading, &family, &Cancellation::default()),
        Err(CheckError::Clingcon)
    ));
}

#[test]
fn a_shown_number_is_no_part_of_a_witness() {
    // elenctic keeps the classical literals of what an answer set shows:
    // `#show 1.` adds a number, which no witness names.
    assert!(holds("p. #show p/0. #show 1.", "@answer-set { p }"));
}

#[test]
fn a_shown_number_does_not_distinguish_shown_sets() {
    // Four displays, `{ a, 1 }`, `{ a }`, `{ 1 }` and `{ }`, but two sets of
    // literals; elenctic 1.1.0 counts 2.
    assert!(holds("{a;b}. #show a/0. #show 1 : b.", "@count 2"));
}

#[test]
fn a_negated_function_pattern_binds_only_negated_instances() {
    // elenctic 1.1.0 passes the first claim on this program.
    let program = "p(-f(1)). p(f(2)).";
    assert!(holds(program, "@query yes { p(-f(X)) } = { 1 }"));
    assert!(!holds(program, "@query yes { p(-f(X)) } = { 1, 2 }"));
}

#[test]
fn a_tuple_pattern_binds_its_variable_where_the_rest_matches() {
    // elenctic 1.1.0 passes the first claim on this program.
    let program = "q((a,b)). q((c,d)).";
    assert!(holds(program, "@query yes { q((X, b)) } = { a }"));
    assert!(!holds(program, "@query yes { q((X, b)) } = { a, c }"));
}

#[test]
fn bitwise_operators_in_a_claim_are_clingo_s() {
    // elenctic 1.1.0 passes this witness: 5&3 = 1, 5?3 = 7, 5^3 = 6.
    let program = "p(1). q(7). r(6).";
    assert!(holds(program, "@answer-set { p(5&3), q(5?3), r(5^3) }"));
}
