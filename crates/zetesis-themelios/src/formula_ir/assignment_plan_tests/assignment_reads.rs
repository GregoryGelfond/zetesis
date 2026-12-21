//! Which outer slots a rule's assignment summaries read, and what the scans
//! that decide it charge. Each case names the slots by the source variables
//! of a parsed rule, so a reader can check the expected sets by hand.
use super::*;

/// `work` applied to a fresh compiler and the one rule of `text`, parsed and
/// raised without diagnostics.
fn with_rule<R>(text: &str, work: impl FnOnce(&mut Compiler<'_>, &Rule) -> R) -> R {
    let source = Source::new(SourceId::new(113), text.into()).expect("a short test source");
    let parsed =
        themelios_syntax::parse::parse(&source, themelios_syntax::dialect::Dialect::Clingo);
    assert!(parsed.diagnostics().is_empty(), "{text}");
    let raised = themelios_program::raise::raise(&parsed);
    assert!(raised.diagnostics().is_empty(), "{text}");
    let Statement::Rule(rule) = raised
        .program()
        .statements()
        .next()
        .expect("one statement")
        .get()
    else {
        unreachable!("{text} is one rule")
    };
    with_compiler(ExpansionLimits::default(), |compiler| work(compiler, rule))
}

/// The continuation inputs of the compiled rule `text`.
fn continuation_inputs(text: &str) -> Vec<usize> {
    with_rule(text, |compiler, rule| {
        compiler
            .rule(rule, Vec::new(), None)
            .expect("the rule compiles")
            .bindings
            .expect("a binding aggregate plans the rule")
            .continuation_inputs
            .expect("a normal head summarizes its continuation")
    })
}

/// Whether the compiled rule `text` marks an aggregate value consumer.
fn consumers(text: &str) -> bool {
    with_rule(text, |compiler, rule| {
        compiler
            .rule(rule, Vec::new(), None)
            .expect("the rule compiles")
            .bindings
            .expect("a binding aggregate plans the rule")
            .consumers
    })
}

// In the rules below the outer slots are X = 0, Y = 1 and Z = 2, whatever
// the order in which the body writes them; the aggregate target N follows.
// The first test fixes that reading through the head, which every
// continuation reads.

#[test]
fn outer_slots_follow_the_order_of_their_names() {
    for (head, slot) in [("X", 0), ("Y", 1), ("Z", 2)] {
        let text = format!("h({head}) :- N=#count{{}}, s(Z), s(X), s(Y).");
        assert_eq!(continuation_inputs(&text), [slot], "{text}");
    }
}

#[test]
fn a_body_without_reads_has_no_continuation_inputs() {
    assert_eq!(
        continuation_inputs("h :- N=#count{}, s(Z), s(X), s(Y)."),
        [] as [usize; 0]
    );
}

#[test]
fn a_negated_anonymous_pattern_reads_only_its_outer_slots() {
    // The witness slot of `f(_)` is private to the literal: neither the
    // unread outer Y and Z nor the target N is an input.
    assert_eq!(
        continuation_inputs("h :- N=#count{}, s(Z), s(X), not r(f(_),X), s(Y)."),
        [0]
    );
}

#[test]
fn a_tuple_comparison_reads_its_slots() {
    // Only an equality or disequality with a syntactic tuple keeps the
    // tuple apart; an ordering compares two complete values.
    assert_eq!(
        continuation_inputs("h :- N=#count{}, s(Z), s(X), (1,X) != (1,2), s(Y)."),
        [0]
    );
}

#[test]
fn a_chained_comparison_reads_its_slots() {
    assert_eq!(
        continuation_inputs("h :- N=#count{}, s(Z), s(X), 1 < X < 4, s(Y)."),
        [0]
    );
}

#[test]
fn a_conditional_reads_the_outer_slots_of_its_condition() {
    // Its consequent t(Y) reads only the local Y; X is read by u(Y,X).
    assert_eq!(
        continuation_inputs("h :- N=#count{}, s(Z), s(X), t(Y) : u(Y,X)."),
        [0]
    );
}

#[test]
fn every_pooled_consequent_alternative_is_read() {
    // The pool makes one guard alternative per value: X < 1 and X < Z.
    // Only the second reads Z (slot 1 here, with no Y in the rule).
    assert_eq!(
        continuation_inputs("h :- N=#count{}, s(Z), s(X), X < (1;Z) : t."),
        [0, 1]
    );
}

#[test]
fn a_range_test_reads_its_bound_target() {
    // X is bound by s(X), so the interval is a membership test of X.
    assert_eq!(
        continuation_inputs("h :- N=#count{}, s(Z), s(X), X = 1..2, s(Y)."),
        [0]
    );
}

#[test]
fn a_negated_anonymous_pattern_consumes_a_target_it_names() {
    assert!(consumers("h :- N=#count{}, s(X), not r(f(_),N)."));
}

#[test]
fn an_anonymous_witness_slot_is_not_a_later_outer_slot() {
    // N is allocated after the literal, at the index of its witness slot.
    assert!(!consumers("h :- N=#count{}, s(X), not r(f(_),X)."));
}

/// The term work charged by the assignment-target scan of the rule `text`,
/// after the preceding steps of rule compilation.
fn assignment_target_work(text: &str) -> usize {
    with_rule(text, |compiler, rule| {
        let mut variables = Variables::default();
        let mut body = Vec::new();
        compiler
            .body_literals(rule.body().get(), &mut variables, &mut body)
            .expect("the body compiles");
        compiler
            .head_globals(rule.head().get(), &mut variables)
            .expect("the head declares its names");
        let guards = compiler
            .body_guards(rule.body().get(), &mut variables, &mut body)
            .expect("the guards compile");
        let before = compiler.budget.usage().term_work;
        compiler
            .assignment_targets(rule.body().get(), &guards, &mut variables)
            .expect("the default budget suffices");
        compiler.budget.usage().term_work - before
    })
}

#[test]
fn the_target_scan_charges_each_subterm_it_reads() {
    // X and Y in the tuple, X in q(X) and Y in r(Y): four subterms, none N.
    assert_eq!(
        assignment_target_work("h(N) :- N=#count{X,Y: q(X), r(Y)}."),
        4
    );
    // f(X) and X in the tuple, then X in q(X).
    assert_eq!(assignment_target_work("h(N) :- N=#count{f(X): q(X)}."), 3);
}

#[test]
fn the_target_scan_stops_at_the_first_read() {
    // The first subterm is N itself: one unit, charged before the read.
    // Nothing else binds N, so the equality is scanned; that it is then a
    // test without a binder is refused later, outside this scan.
    assert_eq!(assignment_target_work("h(N) :- N=#count{N,X: q(X)}."), 1);
}

#[test]
fn family_inputs_charge_two_scans_of_every_slot() {
    with_compiler(ExpansionLimits::default(), |compiler| {
        // As in rule compilation, the frame holds the assignment target,
        // slot 1, and the inherited slot 0 that the key reads.
        let LiteralIr::Aggregate(mut aggregate) = aggregate(1) else {
            unreachable!()
        };
        aggregate.elements.push(AggregateElementIr {
            family: crate::formula_ir::LocalFamily(0),
            key: AggregateKey::Tuple(vec![CoreTerm::Variable(0)]),
            condition: Vec::new(),
            variables: 2,
            required: true,
        });
        let before = compiler.budget.usage();
        let inputs = compiler
            .assignment_family_inputs(&aggregate, 2)
            .expect("the default budget suffices");
        let after = compiler.budget.usage();
        assert_eq!(inputs, [0]);
        // Each scan charges each of the two slots one unit, one for the
        // element and one for its one key term: twelve units in all.
        assert_eq!(after.term_work - before.term_work, 12);
        // The one input reserves one usize.
        assert_eq!(
            after.scalar_bytes - before.scalar_bytes,
            std::mem::size_of::<usize>()
        );
    });
}

#[test]
fn continuation_inputs_charge_each_scanned_literal() {
    with_compiler(ExpansionLimits::default(), |compiler| {
        let witness = atom(
            compiler,
            "d",
            &[CoreTerm::Variable(0), CoreTerm::Variable(1)],
        );
        let head = HeadIr::Normal(Some(atom(
            compiler,
            "q",
            &[CoreTerm::Variable(0), CoreTerm::Variable(2)],
        )));
        let body = [
            LiteralIr::Atom(DefaultNegation::None, witness),
            aggregate(2),
        ];
        let plan = compiler
            .assignment_plan(&body, 3, 3, &[])
            .expect("the body plans")
            .expect("a binding aggregate plans the body");
        let before = compiler.budget.usage().term_work;
        let inputs = compiler.continuation_inputs(&body, &head, 3, &plan);
        assert_eq!(
            inputs
                .expect("the default budget suffices")
                .expect("a normal head is summarized"),
            [0]
        );
        // Per scan, each slot charges the plan's one step. Slot 0 is found
        // in the two head terms (2). Slot 1 reads the head (2), then one
        // unit per body literal, and the aggregate's read of it costs one
        // unit for the literal and one for its guard (4). Slot 2 is produced.
        // Two scans: 2 * (3 + 7 + 1).
        assert_eq!(compiler.budget.usage().term_work - before, 22);
    });
}

#[test]
fn a_positive_atom_may_not_read_a_proposal_value() {
    // Rule compilation never builds this body: a positive atom binds the
    // slots it reads, so none of them holds a proposal value. The consumer
    // check still refuses the read rather than counting it as consumed.
    with_compiler(ExpansionLimits::default(), |compiler| {
        let body = [LiteralIr::Atom(
            DefaultNegation::None,
            atom(compiler, "p", &[CoreTerm::Variable(0)]),
        )];
        let failure = compiler
            .assignment_context(&body, &[], &[true])
            .expect_err("the read is refused");
        assert!(
            matches!(
                failure,
                FormulaFailure::Expansion(ExpansionFailure::Admission(
                    crate::AdmissionFailure::Profile {
                        feature: crate::ProfileFeature::AggregateAssignment,
                        ..
                    }
                ))
            ),
            "{failure}"
        );
    });
}
