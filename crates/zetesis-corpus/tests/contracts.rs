//! Reading a program's contract as elenctic 1.1.0 reads it ("Contract
//! syntax" and "Preconditions" of its reference).

use std::collections::BTreeSet;

use zetesis_core::{Atom, Predicate, Sign, Value, ValueLimits, ValueNode};
use zetesis_corpus::contract::{
    Assignment, Assumption, Contract, Mode, Range, Reading, Solver, read,
};
use zetesis_solve::QueryAnswer;
use zetesis_solve::query::{Literal, Part, Pattern, PatternNode};

fn contract(text: &str) -> Contract {
    read(text).unwrap().unwrap()
}
fn readings(text: &str) -> Vec<Reading> {
    contract(text)
        .claims()
        .iter()
        .map(|claim| claim.reading().clone())
        .collect()
}
fn refused(text: &str) -> bool {
    read(text).is_err()
}
fn function(name: &str, sign: Sign, arguments: Vec<ValueNode>) -> Value {
    let mut nodes = vec![ValueNode::Function {
        name: name.into(),
        sign,
        arity: arguments.len(),
    }];
    nodes.extend(arguments);
    Value::from_nodes(nodes, ValueLimits::default()).unwrap()
}
fn display(values: Vec<Value>) -> BTreeSet<Value> {
    values.into_iter().collect()
}
fn atom(name: &str, values: Vec<Value>) -> Atom {
    Atom::new(Predicate::new(name, values.len()).unwrap(), values).unwrap()
}

const SAT: &str = "% @expect sat\n";

#[test]
fn a_program_without_tags_has_no_contract() {
    assert!(read("p. q :- p.\n").unwrap().is_none());
}

#[test]
fn an_expect_claim_reads_satisfiability() {
    assert_eq!(
        readings("% @expect unsat\n:- not p.\n"),
        [Reading::Expect { satisfiable: false }]
    );
}

#[test]
fn a_tag_may_follow_any_space_after_the_percent_sign() {
    assert_eq!(readings("%@expect sat\n   %   @count 2\n").len(), 2);
}

#[test]
fn a_claim_after_the_program_text_is_read() {
    let text = "{ p }.\n% @expect sat\n% @count 2\n";
    assert_eq!(
        readings(text)[1],
        Reading::Count {
            count: 2,
            range: Range::All
        }
    );
}

#[test]
fn a_brace_group_continues_over_comment_lines() {
    let text = format!("{SAT}% @answer-set {{ p,\n%   q }}\n");
    assert_eq!(
        readings(&text)[1],
        Reading::Witness {
            display: display(vec![Value::Symbol("p".into()), Value::Symbol("q".into())]),
            range: Range::All,
            assignment: Assignment::new(),
        }
    );
}

#[test]
fn a_brace_inside_a_string_does_not_open_a_group() {
    let text = format!("{SAT}% @answer-set {{ p(\"{{\") }}\n");
    assert_eq!(
        readings(&text)[1],
        Reading::Witness {
            display: display(vec![function(
                "p",
                Sign::Positive,
                vec![ValueNode::String("{".into())]
            )]),
            range: Range::All,
            assignment: Assignment::new(),
        }
    );
}

#[test]
fn a_note_is_no_claim() {
    assert_eq!(
        readings(&format!("{SAT}% @note anything at all\n")).len(),
        1
    );
}

#[test]
fn an_unknown_tag_is_refused() {
    assert!(refused(&format!("{SAT}% @model {{ p }}\n")));
}

#[test]
fn count_optimal_reads_the_optimal_range() {
    assert_eq!(
        readings(&format!("{SAT}% @count optimal 3\n"))[1],
        Reading::Count {
            count: 3,
            range: Range::Optimal
        }
    );
}

#[test]
fn a_cost_reads_one_integer_per_level() {
    assert_eq!(
        readings(&format!("{SAT}% @cost {{ 3 -1 }}\n"))[1],
        Reading::Cost(vec![3, -1])
    );
}

#[test]
fn a_witness_evaluates_its_terms_and_signs() {
    assert_eq!(
        readings(&format!("{SAT}% @answer-set {{ p(1+1), -q }}\n"))[1],
        Reading::Witness {
            display: display(vec![
                function("p", Sign::Positive, vec![ValueNode::Number(2)]),
                function("q", Sign::Negative, vec![]),
            ]),
            range: Range::All,
            assignment: Assignment::new(),
        }
    );
}

#[test]
fn optimal_is_a_witness_over_the_optimal_range() {
    assert_eq!(
        readings(&format!("{SAT}% @optimal {{ p }}\n"))[1],
        Reading::Witness {
            display: display(vec![Value::Symbol("p".into())]),
            range: Range::Optimal,
            assignment: Assignment::new(),
        }
    );
}

#[test]
fn a_cautious_claim_reads_its_literals_and_range() {
    assert_eq!(
        readings(&format!("{SAT}% @cautious optimal {{ p }}\n"))[1],
        Reading::Consequences {
            mode: Mode::Cautious,
            display: display(vec![Value::Symbol("p".into())]),
            range: Range::Optimal
        }
    );
}

#[test]
fn a_brave_claim_reads_its_literals() {
    assert_eq!(
        readings(&format!("{SAT}% @brave {{ p }}\n"))[1],
        Reading::Consequences {
            mode: Mode::Brave,
            display: display(vec![Value::Symbol("p".into())]),
            range: Range::All
        }
    );
}

#[test]
fn a_ground_query_reads_its_answer_and_literals() {
    let Reading::Query {
        answer,
        literals,
        range,
    } = &readings(&format!("{SAT}% @query no {{ p(1), not q }}.\n"))[1]
    else {
        panic!("a ground query");
    };
    let expected: BTreeSet<_> = [
        Literal::holds(atom("p", vec![Value::Number(1)])),
        Literal::not(atom("q", vec![])),
    ]
    .into_iter()
    .map(|literal| format!("{literal:?}"))
    .collect();
    let found: BTreeSet<_> = literals
        .iter()
        .map(|literal| format!("{literal:?}"))
        .collect();
    assert_eq!(
        (*answer, found, *range),
        (QueryAnswer::No, expected, Range::All)
    );
}

#[test]
fn a_binding_query_numbers_variables_by_first_occurrence() {
    let Reading::Bindings {
        parts, bindings, ..
    } = &readings(&format!("{SAT}% @query yes {{ s(Y, X) }} = {{ (1, 2) }}\n"))[1]
    else {
        panic!("a binding query");
    };
    let pattern = Pattern::new(
        Predicate::new("s", 2).unwrap(),
        vec![
            vec![PatternNode::Variable(0)],
            vec![PatternNode::Variable(1)],
        ],
    )
    .unwrap();
    assert_eq!(
        (parts.as_slice(), bindings),
        (
            &[Part::holds(pattern)][..],
            &BTreeSet::from([vec![Value::Number(1), Value::Number(2)]])
        )
    );
}

#[test]
fn a_binding_query_of_one_variable_lists_bare_terms() {
    let Reading::Bindings { bindings, .. } =
        &readings(&format!("{SAT}% @query yes {{ p(X) }} = {{ 1, 2 }}\n"))[1]
    else {
        panic!("a binding query");
    };
    assert_eq!(
        bindings,
        &BTreeSet::from([vec![Value::Number(1)], vec![Value::Number(2)]])
    );
}

#[test]
fn an_assuming_group_sets_the_claim_scenario() {
    let contract = contract(&format!("{SAT}% @count 1 assuming {{ p, not q }}\n"));
    let expected = vec![
        Assumption::new(atom("p", vec![]), true),
        Assumption::new(atom("q", vec![]), false),
    ];
    let mut found = contract.claims()[1].scenario().to_vec();
    found.sort_by_key(|assumption| format!("{assumption:?}"));
    let mut expected = expected;
    expected.sort_by_key(|assumption| format!("{assumption:?}"));
    assert_eq!(found, expected);
}

#[test]
fn a_where_group_is_a_clingcon_claim() {
    assert_eq!(
        readings(&format!(
            "{SAT}% @elenctic solver clingcon\n% @answer-set {{ p }} where {{ x = 1 }}\n"
        ))[1],
        Reading::Witness {
            display: display(vec![Value::Symbol("p".into())]),
            range: Range::All,
            assignment: x_is_one(),
        }
    );
}

fn x_is_one() -> Assignment {
    [(Value::Symbol("x".into()), 1)].into()
}

#[test]
fn an_assign_claim_is_a_clingcon_claim() {
    // The declaration may follow the claim.
    assert_eq!(
        readings(&format!(
            "{SAT}% @assign {{ x = 1 }}\n% @elenctic solver clingcon\n"
        ))[1],
        Reading::Assigns {
            assignment: x_is_one(),
            range: Range::All,
        }
    );
}

#[test]
fn an_assign_claim_under_clingo_is_refused() {
    // clingo has no assignment to read (elenctic's preconditions).
    assert!(refused(&format!("{SAT}% @assign {{ x = 1 }}\n")));
}

#[test]
fn a_where_group_under_clingo_is_refused() {
    assert!(refused(&format!(
        "{SAT}% @answer-set {{ p }} where {{ x = 1 }}\n"
    )));
}

#[test]
fn a_solver_directive_names_the_solver() {
    let text = format!("{SAT}% @elenctic solver clingcon\n");
    assert_eq!(contract(&text).solver(), Solver::Clingcon);
}

#[test]
fn the_default_solver_is_clingo() {
    assert_eq!(contract(SAT).solver(), Solver::Clingo);
}

#[test]
fn a_contract_without_expect_is_refused() {
    assert!(refused("% @count 1\n"));
}

#[test]
fn an_expect_under_assumptions_alone_satisfies_the_requirement() {
    // elenctic 1.1.0 requires some `@expect` tag, of any scenario.
    assert_eq!(
        readings("% @expect unsat assuming { p }\n% @count 1 assuming { not p }\n").len(),
        2
    );
}

#[test]
fn a_second_expect_is_refused() {
    assert!(refused("% @expect sat\n% @expect sat\n"));
}

#[test]
fn an_expect_under_assumptions_is_a_claim_of_its_own() {
    assert_eq!(
        readings("% @expect sat\n% @expect unsat assuming { p }\n").len(),
        2
    );
}

#[test]
fn an_answer_set_claim_under_expect_unsat_is_refused() {
    assert!(refused("% @expect unsat\n% @count 1\n"));
}

#[test]
fn count_zero_under_expect_unsat_is_admitted() {
    assert_eq!(readings("% @expect unsat\n% @count 0\n").len(), 2);
}

#[test]
fn count_zero_under_expect_sat_is_refused() {
    assert!(refused(&format!("{SAT}% @count 0\n")));
}

#[test]
fn a_second_count_of_one_range_is_refused() {
    assert!(refused(&format!("{SAT}% @count 1\n% @count 1\n")));
}

#[test]
fn count_optimal_above_count_is_refused() {
    assert!(refused(&format!("{SAT}% @count 1\n% @count optimal 2\n")));
}

#[test]
fn an_unclosed_brace_is_refused() {
    assert!(refused(&format!("{SAT}% @answer-set {{ p\n")));
}

#[test]
fn a_witness_with_not_is_refused() {
    assert!(refused(&format!("{SAT}% @answer-set {{ not p }}\n")));
}

#[test]
fn an_empty_witness_is_refused() {
    assert!(refused(&format!("{SAT}% @answer-set {{ }}\n")));
}

#[test]
fn a_query_with_a_semicolon_is_refused() {
    assert!(refused(&format!("{SAT}% @query yes {{ p; q }}\n")));
}

#[test]
fn a_query_with_variables_and_no_bindings_is_refused() {
    assert!(refused(&format!("{SAT}% @query yes {{ p(X) }}\n")));
}

#[test]
fn a_binding_query_without_variables_is_refused() {
    assert!(refused(&format!(
        "{SAT}% @query yes {{ p(1) }} = {{ 1 }}\n"
    )));
}

#[test]
fn an_anonymous_variable_in_a_query_is_refused() {
    assert!(refused(&format!(
        "{SAT}% @query yes {{ p(X, _) }} = {{ 1 }}\n"
    )));
}

#[test]
fn a_variable_only_under_not_is_refused() {
    assert!(refused(&format!(
        "{SAT}% @query yes {{ p(X), not q(Y) }} = {{ (1, 2) }}\n"
    )));
}

#[test]
fn a_binding_of_the_wrong_width_is_refused() {
    assert!(refused(&format!(
        "{SAT}% @query yes {{ s(X, Y) }} = {{ 1 }}\n"
    )));
}

#[test]
fn an_interval_in_a_witness_is_refused() {
    assert!(refused(&format!("{SAT}% @answer-set {{ p(1..2) }}\n")));
}

/// Every program file under `corpus/`, recursively.
fn corpus_programs(directory: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            corpus_programs(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "lp") {
            found.push(path);
        }
    }
}

#[test]
fn every_contract_in_the_corpus_reads() {
    // Ruling 0018 confirms each corpus contract with elenctic 1.1.0, so each
    // must read here too.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus");
    let mut programs = Vec::new();
    corpus_programs(&root, &mut programs);
    let refused: Vec<String> = programs
        .iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(path).unwrap();
            read(&text)
                .err()
                .map(|error| format!("{}: {error}", path.display()))
        })
        .collect();
    assert!(programs.len() > 100, "the corpus is found");
    assert_eq!(refused, Vec::<String>::new());
}

/// Whether `tag` is refused in a clingcon contract.
fn clingcon_refuses(tag: &str) -> bool {
    refused(&format!(
        "% @elenctic solver clingcon\n% @expect sat\n% {tag}\n"
    ))
}

#[test]
fn a_well_formed_assignment_is_read_under_clingcon() {
    assert!(!clingcon_refuses("@assign { x = 1, y = -2 }"));
    assert!(!clingcon_refuses("@answer-set { p } where { x = 1 }"));
}

#[test]
fn an_assignment_that_is_no_term_equals_integer_list_is_refused() {
    // elenctic 1.1.0 reports each as a syntax fault, not an unsupported claim.
    for tag in [
        "@assign broken",
        "@assign { }",
        "@assign { x }",
        "@assign { x = a }",
        "@assign { x = 1, x = 2 }",
        "@answer-set { p } where { x }",
    ] {
        assert!(clingcon_refuses(tag), "{tag}");
    }
}

#[test]
fn a_comment_inside_a_literal_group_is_read_as_a_comment() {
    // elenctic 1.1.0 passes this contract for the program `p.`.
    assert_eq!(
        readings("% @expect sat\n% @cautious { p % a comment }\n").len(),
        2
    );
}

#[test]
fn a_semicolon_inside_a_query_comment_separates_nothing() {
    assert_eq!(
        readings("% @expect sat\n% @query yes { p % a; b }\n").len(),
        2
    );
}

#[test]
fn a_where_clause_without_a_witness_is_refused() {
    // elenctic 1.1.0 refuses it: the literal group is missing.
    assert!(clingcon_refuses("@answer-set where { x = 1 }"));
}

#[test]
fn a_group_holding_a_second_statement_is_refused() {
    // `:- a. :- a` is two equal constraints; themelios merges them when it
    // raises the program, so the count must be read from the syntax.
    assert!(refused("% @expect sat\n% @answer-set { a. :- a }\n"));
}

/// The value `p(TERM)` is read as in `@cautious { p(TERM) }`.
fn cautious_value(term: &str) -> Option<BTreeSet<Value>> {
    match read(&format!("{SAT}% @cautious {{ p({term}) }}\n")) {
        Ok(Some(contract)) => match contract.claims()[1].reading() {
            Reading::Consequences { display, .. } => Some(display.clone()),
            _ => None,
        },
        _ => None,
    }
}

fn p_of(number: i32) -> BTreeSet<Value> {
    display(vec![function(
        "p",
        Sign::Positive,
        vec![ValueNode::Number(number)],
    )])
}

#[test]
fn contract_arithmetic_wraps_at_32_bits_as_elenctic_s() {
    // elenctic 1.1.0 passes each of these for the program `p(V).`.
    assert_eq!(cautious_value("2147483647+1"), Some(p_of(i32::MIN)));
    assert_eq!(cautious_value("-2147483647-2"), Some(p_of(i32::MAX)));
    assert_eq!(cautious_value("2147483647*2"), Some(p_of(-2)));
    assert_eq!(cautious_value("2**31"), Some(p_of(i32::MIN)));
    assert_eq!(cautious_value("-(-2147483647-1)"), Some(p_of(i32::MIN)));
    assert_eq!(cautious_value("|-2147483647-1|"), Some(p_of(i32::MIN)));
}

#[test]
fn a_negative_exponent_gives_zero_as_clingo_s() {
    assert_eq!(cautious_value("2**(-1)"), Some(p_of(0)));
    assert_eq!(cautious_value("1**(-1)"), Some(p_of(0)));
}

#[test]
fn a_contract_quotient_with_no_value_is_refused() {
    // elenctic 1.1.0: "arithmetic over a variable or undefined has no value".
    assert_eq!(cautious_value("(-2147483647-1)/(-1)"), None);
    assert_eq!(cautious_value("(-2147483647-1)\\(-1)"), None);
    assert_eq!(cautious_value("1/0"), None);
}

#[test]
fn a_bitwise_not_in_a_contract_term_complements_it() {
    // elenctic upholds `@cautious { p(~1) }` over `p(-2)`.
    assert_eq!(cautious_value("~1"), Some(p_of(-2)));
}

#[test]
fn an_escaped_quote_does_not_end_a_string_in_a_group() {
    // The `}` after `\"` is inside the string: the group holds one atom.
    let text = format!("{SAT}% @answer-set {{ p(\"a\\\"}}\") }}\n");
    assert_eq!(contract(&text).claims().len(), 2);
}

#[test]
fn a_closing_brace_inside_a_string_does_not_close_a_group() {
    let text = format!("{SAT}% @answer-set {{ p(\"a}}\") }}\n");
    assert_eq!(contract(&text).claims().len(), 2);
}

#[test]
fn a_group_continues_over_several_comment_lines() {
    let text = format!("{SAT}% @answer-set {{\n%   a,\n%   b }}\na. b.\n");
    let Reading::Witness { display, .. } = &readings(&text)[1] else {
        panic!("a witness");
    };
    assert_eq!(display.len(), 2);
}

#[test]
fn an_optimal_count_may_equal_the_count() {
    let text = format!("{SAT}% @count 2\n% @count optimal 2\n");
    assert_eq!(contract(&text).claims().len(), 3);
}

#[test]
fn a_cost_level_with_a_plus_sign_is_refused() {
    assert!(refused(&format!("{SAT}% @cost {{ +5 }}\n")));
}

#[test]
fn a_count_that_is_no_digit_word_is_refused() {
    assert!(refused(&format!("{SAT}% @count {{1}}\n")));
    assert!(refused(&format!("{SAT}% @count x\n")));
}

#[test]
fn a_query_word_may_touch_its_group() {
    assert_eq!(
        contract(&format!("{SAT}% @query yes{{ a }}\n"))
            .claims()
            .len(),
        2
    );
}

#[test]
fn a_query_head_of_another_shape_is_refused() {
    // Each is an error in elenctic 1.1.0.
    for head in [
        "yes a",
        "yes { a } extra",
        "{ yes } { a }",
        "yes { a(X) } = x",
        "yes { a(X) } x { X = 1 }",
        "yes a(X) = { X = 1 }",
    ] {
        assert!(refused(&format!("{SAT}% @query {head}\n")), "{head}");
    }
}

#[test]
fn a_pool_in_a_query_is_refused() {
    assert!(refused(&format!("{SAT}% @query yes {{ p((1;2)) }}\n")));
}

#[test]
fn an_error_without_a_line_shows_only_its_message() {
    let error = read("% @count 1\na.\n").unwrap_err();
    assert_eq!(error.to_string(), "missing `@expect`");
}

#[test]
fn an_error_on_a_line_is_shown_with_it() {
    let error = read("% @expect sat\n% @count x\n").unwrap_err();
    assert!(error.to_string().starts_with("line 2: "), "{error}");
}

#[test]
fn the_model_tag_is_refused_with_its_spelling() {
    let error = read("% @expect sat\n% @model { a }\n").unwrap_err();
    assert!(error.to_string().contains("`@answer-set`"), "{error}");
}

#[test]
fn arithmetic_over_a_query_variable_is_refused() {
    // elenctic 1.1.0: "arithmetic over a variable or undefined has no value".
    assert!(refused("% @expect sat\n% @query yes { p(X+1) } = { 1 }\n"));
}
